//! Source-order translation of dev/src/lower/discard_lowering.cpp.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, BuiltinTraitExpr, CallExpr, CastExpr, ConditionalExpr, DeleteExpr,
    Expr, ExprKind, FunctionalCastExpr, LiteralExpr, MemberExpr, SelectionExpr, StatementExpr,
    SubscriptExpr, ThrowExpr, TypeTraitExpr, UnaryExpr,
};
use super::conversions_h::IsVoid;
use super::entity_records_h::EntityKind;
use super::expression_facts_h::{
    ValueCategory, kBitField, kDynamicType, kFolded, kImmediateValue, kIntrinsic, kOperatorCall,
    kRewrittenComparison, kRuntimeSize, kStaticConstant, kUserConverted, kUserLiteral,
};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, DebugScope, FunctionLowering, Place};
use super::gnu_builtins_h::GnuTrait;
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::semantic_types_h::{Type as SemanticType, TypeKind, kAtomic, kVolatile};
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    fn read_when_discarded(&self, expr: Node<'u, Expr>) -> Result<bool, EmissionFailure> {
        let expr = WithoutParentheses(expr);
        crate::compat::cpp_try!(self.check_stack(expr.location));
        if expr
            .get()
            .facts
            .get()
            .is_some_and(|facts| facts.flags() & kOperatorCall != 0)
        {
            return Ok(false);
        }
        match expr.kind {
            ExprKind::Id | ExprKind::Subscript | ExprKind::Member => Ok(true),
            ExprKind::Unary => Ok(expr.cast::<UnaryExpr>().op == TokenKind::OP_STAR),
            ExprKind::Conditional => {
                let conditional = expr.cast::<ConditionalExpr>();
                Ok(crate::compat::cpp_try!(
                    self.read_when_discarded(conditional.get().then_expr.get().must())
                ) && crate::compat::cpp_try!(
                    self.read_when_discarded(conditional.get().else_expr.get().must())
                ))
            }
            ExprKind::Binary => {
                let binary = expr.cast::<BinaryExpr>();
                if binary.op == TokenKind::OP_DOTSTAR || binary.op == TokenKind::OP_ARROWSTAR {
                    return Ok(true);
                }
                Ok(binary.op == TokenKind::OP_COMMA
                    && crate::compat::cpp_try!(
                        self.read_when_discarded(binary.get().right.get().must())
                    ))
            }
            _ => Ok(false),
        }
    }

    fn read_volatile_leaf(&self, expr: Node<'u, Expr>) -> Result<(), EmissionFailure> {
        let mut place = crate::compat::cpp_try!(self.glvalue(expr));
        let ty = expr.get().facts.get().must().r#type.get().must();
        if place.is_atomic && self.lowering_.analyzer().c_source() {
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            if Self::uses_atomic_buffer(storage) {
                crate::compat::cpp_try!(self.read_c_atomic_value(
                    ty,
                    storage,
                    &place,
                    expr.location
                ));
            } else {
                crate::compat::cpp_try!(self.load(storage, &place));
            }
            return Ok(());
        }
        place.is_volatile = true;
        if ty.kind == TypeKind::Class && self.lowering_.analyzer().c_source() {
            let source = crate::compat::cpp_try!(self.address_of(&place));
            crate::compat::cpp_try!(self.copy_volatile_record(
                ty,
                source,
                Value::none(),
                true,
                false,
                expr.location,
            ));
        } else {
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            crate::compat::cpp_try!(self.load(storage, &place));
        }
        Ok(())
    }

    fn emit_read_discarded(&self, expr: Node<'u, Expr>) -> Result<(), EmissionFailure> {
        let expr = WithoutParentheses(expr);
        crate::compat::cpp_try!(self.check_stack(expr.location));
        if expr.kind == ExprKind::Conditional {
            let conditional = expr.cast::<ConditionalExpr>();
            let then_block = crate::compat::cpp_try!(self.new_block(BlockKind::DiscardCondThen));
            let else_block = crate::compat::cpp_try!(self.new_block(BlockKind::DiscardCondElse));
            let end = crate::compat::cpp_try!(self.new_block(BlockKind::DiscardCondEnd));
            crate::compat::cpp_try!(self.begin_guard_scope());
            let test =
                crate::compat::cpp_try!(self.truth(conditional.get().condition.get().must()));
            crate::compat::cpp_try!(self.branch(&test, then_block, else_block));
            crate::compat::cpp_try!(self.place(then_block));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            crate::compat::cpp_try!(
                self.emit_read_discarded(conditional.get().then_expr.get().must())
            );
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
            crate::compat::cpp_try!(self.jump(end));
            crate::compat::cpp_try!(self.place(else_block));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            crate::compat::cpp_try!(
                self.emit_read_discarded(conditional.get().else_expr.get().must())
            );
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
            crate::compat::cpp_try!(self.jump(end));
            crate::compat::cpp_try!(self.place(end));
            self.guard_scopes_
                .set(self.guard_scopes_.get().wrapping_sub(1));
            return Ok(());
        }
        if expr.kind == ExprKind::Binary && expr.cast::<BinaryExpr>().op == TokenKind::OP_COMMA {
            let comma = expr.cast::<BinaryExpr>();
            crate::compat::cpp_try!(self.discard(comma.get().left.get().must()));
            crate::compat::cpp_try!(self.emit_read_discarded(comma.get().right.get().must()));
            return Ok(());
        }
        if expr
            .get()
            .facts
            .get()
            .is_some_and(|facts| facts.flags() & kBitField != 0)
        {
            crate::compat::cpp_try!(self.bit_field_value(expr));
            return Ok(());
        }
        self.read_volatile_leaf(expr)
    }

    #[inline(never)]
    pub fn discard(&self, expr: Node<'u, Expr>) -> Result<(), EmissionFailure> {
        let expr = WithoutParentheses(expr);
        if expr.kind == ExprKind::Selection {
            return self.discard(expr.cast::<SelectionExpr>().get().selected.node().must());
        }
        crate::compat::cpp_try!(self.check_stack(expr.location));
        let _debug = crate::compat::cpp_try!(DebugScope::new(self, expr.location));
        let facts = expr.get().facts.get();
        if facts.is_some_and(|facts| {
            facts.flags() & kImmediateValue != 0
                && facts
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .is_none()
        }) {
            crate::compat::cpp_try!(self.immediate_result(expr));
            return Ok(());
        }
        if expr.kind == ExprKind::Binary
            && let Some(facts) = facts
            && facts.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                == kRewrittenComparison
        {
            return self.discard(facts.replacement().must());
        }
        if facts.is_some_and(|facts| {
            facts.flags() & kOperatorCall != 0
                && expr.kind != ExprKind::Call
                && (facts.category() != ValueCategory::PRValue
                    || facts.r#type.get().must().unqualified_type().kind != TypeKind::Class)
        }) {
            crate::compat::cpp_try!(self.operator_call(expr, Value::none()));
            return Ok(());
        }
        if facts.is_some_and(|facts| {
            facts.non_odr_value() && facts.r#type.get().must().cv & kVolatile == 0
        }) {
            match expr.kind {
                ExprKind::Id => return Ok(()),
                ExprKind::Member => return self.member_object(expr.cast::<MemberExpr>()),
                ExprKind::Subscript => {
                    let subscript = expr.cast::<SubscriptExpr>();
                    crate::compat::cpp_try!(self.discard(subscript.get().base.get().must()));
                    return self.discard(subscript.get().index.get().must());
                }
                ExprKind::Binary if expr.cast::<BinaryExpr>().op == TokenKind::OP_DOTSTAR => {
                    let binary = expr.cast::<BinaryExpr>();
                    crate::compat::cpp_try!(self.discard(binary.get().left.get().must()));
                    return self.discard(binary.get().right.get().must());
                }
                _ => {}
            }
        }
        let bitfield_glvalue = facts.is_some_and(|facts| {
            facts.flags() & kBitField != 0 && facts.category() != ValueCategory::PRValue
        });
        if facts.is_some_and(|facts| facts.flags() & kBitField != 0)
            && (expr.kind == ExprKind::Assign || expr.kind == ExprKind::Unary)
        {
            crate::compat::cpp_try!(self.bit_field_value(expr));
            return Ok(());
        }
        if facts.is_some_and(|facts| facts.flags() & (kFolded | kStaticConstant) != 0)
            && expr.kind == ExprKind::Member
        {
            crate::compat::cpp_try!(self.member_object(expr.cast::<MemberExpr>()));
            return Ok(());
        }
        if facts.is_some() && expr.kind == ExprKind::Postfix {
            let operand = WithoutParentheses(expr.cast::<UnaryExpr>().get().operand.get().must())
                .get()
                .facts
                .get();
            if operand.is_some_and(|facts| facts.flags() & kBitField != 0) {
                crate::compat::cpp_try!(self.bit_field_increment(expr.cast::<UnaryExpr>(), false));
                return Ok(());
            }
        }
        if facts.is_some_and(|facts| {
            facts.r#type.get().is_some_and(|ty| {
                facts.category() == ValueCategory::LValue
                    && (ty.cv & kVolatile != 0
                        || (ty.cv & kAtomic != 0 && self.lowering_.analyzer().c_source()))
                    && ty.kind != TypeKind::Array
                    && !IsVoid(ty)
            })
        }) && crate::compat::cpp_try!(self.read_when_discarded(expr))
        {
            crate::compat::cpp_try!(self.emit_read_discarded(expr));
            return Ok(());
        }
        let operator_prvalue = facts.is_some_and(|facts| facts.flags() & kOperatorCall != 0)
            && expr.kind != ExprKind::Call;
        match expr.kind {
            ExprKind::Coroutine => {
                let resume = crate::compat::cpp_try!(self.lower_coroutine_await(expr));
                return self.discard(resume);
            }
            ExprKind::Throw => {
                crate::compat::cpp_try!(self.throw_expression(expr.cast::<ThrowExpr>()));
                return Ok(());
            }
            ExprKind::FunctionalCast => {
                let functional = expr.cast::<FunctionalCastExpr>();
                if !functional.compound_type.is_null() {
                    if !functional.compound_has(FunctionalCastExpr::Constexpr) {
                        crate::compat::cpp_try!(self.compound_literal(functional));
                    }
                    return Ok(());
                }
                if facts.is_some_and(|facts| IsVoid(facts.r#type.get().must()))
                    && functional.arguments.len() == 1
                {
                    crate::compat::cpp_try!(
                        self.discard_to_void(functional.get().arguments.get(0).must().get().must())
                    );
                    return Ok(());
                }
                if !functional.braced.is_null()
                    && facts.is_some_and(|facts| facts.r#type.get().must().kind == TypeKind::Array)
                {
                    crate::compat::cpp_try!(self.array_temporary_cast(
                        functional,
                        false,
                        SlotKind::Discardarr,
                    ));
                    return Ok(());
                }
            }
            ExprKind::Assign | ExprKind::Subscript | ExprKind::Member => {
                if expr.kind == ExprKind::Member && bitfield_glvalue {
                    return self.member_object(expr.cast::<MemberExpr>());
                }
                if !operator_prvalue {
                    crate::compat::cpp_try!(self.glvalue(expr));
                    return Ok(());
                }
            }
            ExprKind::TypeTrait | ExprKind::BuiltinTrait => {
                if expr.kind == ExprKind::TypeTrait
                    && expr.cast::<TypeTraitExpr>().keyword == TokenKind::KW_TYPEID
                {
                    if facts.is_some_and(|facts| facts.flags() & kDynamicType != 0) {
                        crate::compat::cpp_try!(self.glvalue(expr));
                    }
                    return Ok(());
                }
                if expr.kind == ExprKind::BuiltinTrait {
                    let node = expr.cast::<BuiltinTraitExpr>();
                    let kind = node.r#trait;
                    if kind == GnuTrait::VaArg
                        || kind == GnuTrait::ConvertVector
                        || kind == GnuTrait::BitCast
                    {
                        crate::compat::cpp_try!(self.operand(expr, ConversionContext::Operand));
                    } else if kind == GnuTrait::RealPart || kind == GnuTrait::ImagPart {
                        crate::compat::cpp_try!(self.discard(node.get().operand.get().must()));
                    } else if kind == GnuTrait::Offsetof
                        && let Some(facts) = facts
                        && facts.flags() & kFolded == 0
                    {
                        let mut term = facts.offsetof_plan().must().terms.get();
                        while let Some(current) = term {
                            crate::compat::cpp_try!(self.discard(current.index.get().must()));
                            term = current.next.get();
                        }
                    }
                }
                return Ok(());
            }
            ExprKind::Sizeof => {
                let facts = facts.must();
                if facts.flags() & kRuntimeSize != 0 {
                    crate::compat::cpp_try!(self.size_query(expr));
                }
                return Ok(());
            }
            ExprKind::SizeofPack => return Ok(()),
            ExprKind::Unary => {
                let op = expr.cast::<UnaryExpr>().op;
                if (op == TokenKind::OP_INC || op == TokenKind::OP_DEC || op == TokenKind::OP_STAR)
                    && !operator_prvalue
                {
                    crate::compat::cpp_try!(self.glvalue(expr));
                    return Ok(());
                }
            }
            ExprKind::Binary => {
                let binary = expr.cast::<BinaryExpr>();
                if binary.op == TokenKind::OP_COMMA && !operator_prvalue {
                    let base = self.spine_.len();
                    let mut node = binary;
                    loop {
                        crate::compat::cpp_try!(self.spine_.push(node));
                        let left = WithoutParentheses(node.get().left.get().must());
                        if left.kind != ExprKind::Binary
                            || left.cast::<BinaryExpr>().op != TokenKind::OP_COMMA
                        {
                            break;
                        }
                        node = left.cast();
                    }
                    let end = self.spine_.len();
                    let leftmost = self.spine_.last().must().get().left.get().must();
                    crate::compat::cpp_try!(self.discard(leftmost));
                    for i in (base..end).rev() {
                        let right = self.spine_.at(i).get().right.get().must();
                        crate::compat::cpp_try!(self.discard(right));
                    }
                    // Deliberately truncate only on normal completion, as C++.
                    self.spine_.truncate(base);
                    return Ok(());
                }
            }
            ExprKind::Conditional => {
                let facts = facts.must();
                if IsVoid(facts.r#type.get().must()) || bitfield_glvalue || facts.non_odr_value() {
                    crate::compat::cpp_try!(
                        self.conditional_discard(expr.cast::<ConditionalExpr>())
                    );
                    return Ok(());
                }
            }
            ExprKind::Call => {
                let facts = facts.must();
                if facts.flags() & kIntrinsic != 0 {
                    crate::compat::cpp_try!(self.intrinsic(expr.cast::<CallExpr>()));
                    return Ok(());
                }
                if !expr
                    .cast::<CallExpr>()
                    .get()
                    .callee
                    .get()
                    .must()
                    .facts
                    .is_null()
                    && (facts.category() != ValueCategory::PRValue
                        || facts.r#type.get().must().unqualified_type().kind != TypeKind::Class)
                {
                    crate::compat::cpp_try!(self.call(expr.cast::<CallExpr>(), Value::none()));
                    return Ok(());
                }
            }
            ExprKind::Cast => {
                let facts = facts.must();
                if IsVoid(facts.r#type.get().must()) {
                    crate::compat::cpp_try!(
                        self.discard_to_void(expr.cast::<CastExpr>().get().operand.get().must())
                    );
                    return Ok(());
                }
            }
            ExprKind::Literal => {
                let facts = facts.must();
                if facts.flags() & kUserLiteral != 0 && facts.flags() & kFolded == 0 {
                    if facts.category() == ValueCategory::PRValue
                        && facts.r#type.get().must().unqualified_type().kind != TypeKind::Class
                    {
                        crate::compat::cpp_try!(
                            self.literal(expr.cast::<LiteralExpr>(), Value::none())
                        );
                        return Ok(());
                    }
                } else {
                    return Ok(());
                }
            }
            ExprKind::Id | ExprKind::KeywordLiteral => return Ok(()),
            ExprKind::Delete => {
                crate::compat::cpp_try!(self.deletion(expr.cast::<DeleteExpr>()));
                return Ok(());
            }
            ExprKind::Statement => {
                let facts = facts.must();
                if facts.r#type.get().must().unqualified_type().kind != TypeKind::Class {
                    crate::compat::cpp_try!(
                        self.statement_expression(expr.cast::<StatementExpr>(), Value::none())
                    );
                    return Ok(());
                }
            }
            _ => {}
        }
        let facts = facts.must();
        if facts.category() != ValueCategory::PRValue {
            crate::compat::cpp_try!(self.glvalue(expr));
            return Ok(());
        }
        let ty = facts.r#type.get().must();
        if ty.unqualified_type().kind == TypeKind::Class {
            let destroyed = Self::destroyed_temporary(ty);
            if destroyed
                && (self.cleanups_.is_empty() || !Self::CallResult(expr, facts))
                && !self.tracked_.get().active
            {
                crate::compat::cpp_try!(self.temporary_region(false, false));
            }
            let mut discarded: Place = crate::compat::zeroed::zeroed();
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            discarded.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Discard, storage)
            ));
            let object = crate::compat::cpp_try!(self.address_of(&discarded));
            crate::compat::cpp_try!(self.open_deferred_region());
            crate::compat::cpp_try!(self.materialize(expr, object, expr.location));
            if destroyed {
                crate::compat::cpp_try!(self.temporary_alive(object, ty, 0));
            } else {
                crate::compat::cpp_try!(self.temporary_done(false));
            }
            return Ok(());
        }
        if !IsVoid(ty) {
            crate::compat::cpp_try!(self.rvalue(expr));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn discard_to_void(&self, expr: Node<'u, Expr>) -> Result<(), EmissionFailure> {
        let expr = WithoutParentheses(expr);
        let facts = expr.get().facts.get();
        if facts.is_some_and(|facts| {
            facts.non_odr_value() && facts.r#type.get().must().cv & kVolatile == 0
        }) {
            return self.discard(expr);
        }
        if expr.kind == ExprKind::Call {
            return self.discard(expr);
        }
        if let Some(facts) = facts
            && let Some(ty) = facts.r#type.get()
            && (ty.cv & kVolatile != 0
                || (ty.cv & kAtomic != 0 && self.lowering_.analyzer().c_source()))
            && ty.kind != TypeKind::Array
            && (ty.unqualified_type().kind != TypeKind::Class
                || self.lowering_.analyzer().c_source())
        {
            return self.discard(expr);
        }
        let writes = expr.kind == ExprKind::Assign
            || (expr.kind == ExprKind::Unary
                && (expr.cast::<UnaryExpr>().op == TokenKind::OP_INC
                    || expr.cast::<UnaryExpr>().op == TokenKind::OP_DEC));
        if expr.kind != ExprKind::Id
            && !writes
            && let Some(facts) = facts
            && let Some(ty) = facts.r#type.get()
            && facts.category() != ValueCategory::PRValue
            && ty.unqualified_type().kind != TypeKind::Class
            && ty.kind != TypeKind::Array
            && ty.kind != TypeKind::Function
            && !IsVoid(ty)
        {
            crate::compat::cpp_try!(self.rvalue(expr));
            return Ok(());
        }
        if expr.kind == ExprKind::Id
            && let Some(facts) = facts
            && !facts.r#type.is_null()
            && facts.category() == ValueCategory::LValue
            && facts.entity.get().is_some_and(|e| {
                e.kind() == EntityKind::Variable || e.kind() == EntityKind::Parameter
            })
            && facts.flags() & (kStaticConstant | kBitField) == 0
        {
            let ty = facts.r#type.get().must();
            if ty.unqualified_type().kind == TypeKind::Class || ty.kind == TypeKind::Array {
                crate::compat::cpp_try!(self.address(expr));
            } else {
                crate::compat::cpp_try!(self.load_glvalue(expr));
            }
            return Ok(());
        }
        self.discard(expr)
    }

    pub(super) fn imaged_discard_slots(
        expr: Node<'u, Expr>,
        depth: u32,
        emit_slot: &impl Fn(&'u SemanticType) -> Result<(), EmissionFailure>,
    ) -> Result<(), EmissionFailure> {
        let expr = WithoutParentheses(expr);
        if depth > 64 {
            return Ok(());
        }
        if expr.kind == ExprKind::BracedInit {
            let list = expr.cast::<BracedInitList>();
            for i in 0..list.elements.len() {
                crate::compat::cpp_try!(Self::imaged_discard_slots(
                    list.get().elements.as_slice()[i as usize].get().must(),
                    depth.wrapping_add(1),
                    emit_slot
                ));
            }
            return Ok(());
        }
        if expr.kind != ExprKind::Binary || expr.cast::<BinaryExpr>().op != TokenKind::OP_COMMA {
            return Ok(());
        }
        let comma = expr.cast::<BinaryExpr>();
        let left = WithoutParentheses(comma.get().left.get().must());
        if let Some(facts) = left.get().facts.get()
            && let Some(ty) = facts.r#type.get()
            && facts.category() == ValueCategory::PRValue
            && ty.unqualified_type().kind == TypeKind::Class
        {
            crate::compat::cpp_try!(emit_slot(ty));
        } else {
            crate::compat::cpp_try!(Self::imaged_discard_slots(
                left,
                depth.wrapping_add(1),
                emit_slot
            ));
        }
        Self::imaged_discard_slots(
            comma.get().right.get().must(),
            depth.wrapping_add(1),
            emit_slot,
        )
    }
}
