//! Translation of dev/src/sema/c_static_initialization.cpp.
#![forbid(unsafe_code)]

use crate::analyzer_h::{Analyzer, AnalyzerFailure, CLegacyInitializer, DeclaratorUse, Message};
use crate::ast_expressions_h::{
    BinaryExpr, BracedInitList, CastExpr, ConditionalExpr, Expr, ExprKind, FunctionalCastExpr,
    MemberExpr, ParenExpr, SelectionExpr, SizeofExpr, SubscriptExpr, UnaryExpr,
};
use crate::ast_types_h::{Initializer, InitializerKind};
use crate::c_initializer_h::{CInitializerOf, c_initializer_operand};
use crate::compat::CppDefault;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node};
use crate::constant_interpreter_h::ConstantInterpreter;
use crate::constant_values_h::{ConstValue, ConstValueDraft};
use crate::conversions_h::{IsComplex, IsIntegralOrUnscopedEnum, IsVoid};
use crate::declaration_records_h::RuntimeTypeEvaluation;
use crate::entity_records_h::{C_REGISTER_STORAGE, DataMember};
use crate::expression_facts_h::{
    ExprFacts, ValueCategory, kCommuted, kFolded, kRuntimeSizeOperand, kRuntimeTypeEvaluation,
};
use crate::function_records_h::{BuiltinFunction, FunctionEntity};
use crate::pointer_map_h::PointerMap;
use crate::semantic_graph_h::Scope;
use crate::semantic_types_h::{Type, TypeKind, kConst};
use crate::small_list_h::SmallList;
use crate::source_language_h::CEdition;
use crate::token_kind_h::TokenKind;
use std::{mem::MaybeUninit, ptr};

impl<'a> Analyzer<'a> {
    pub(crate) fn checked_c_static_value(&self, expr: Node<'a, Expr>) -> Option<&'a ConstValue> {
        let expr = c_initializer_operand(expr);
        let index = self.c_static_value_index_.find(expr.as_ptr().cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.c_static_values_.at(index as usize))
        }
    }

    fn record_c_static_value(
        &self,
        expr: Node<'a, Expr>,
        value: &'a ConstValue,
    ) -> Result<(), AnalyzerFailure> {
        self.c_static_value_index_
            .set(expr.as_ptr().cast(), self.c_static_values_.len() as u32)?;
        self.c_static_values_.push(value)?;
        Ok(())
    }

    #[inline(never)]
    pub(crate) fn check_c_static_initializer(
        &self,
        expr: Node<'a, Expr>,
        constexpr_type: Option<&'a Type>,
        member: Option<&'a DataMember>,
        unchecked_designators: bool,
    ) -> Result<(), AnalyzerFailure> {
        if !self.semantic() {
            return Ok(());
        }
        let operand = c_initializer_operand(expr);
        if let Some(list) = operand.downcast::<BracedInitList>() {
            if unchecked_designators || CInitializerOf(Some(operand)).is_none() {
                for element in list.get().elements.as_slice() {
                    self.check_c_static_initializer(
                        element.get().must(),
                        constexpr_type,
                        member,
                        unchecked_designators,
                    )?;
                }
            }
            return Ok(());
        }
        let facts = operand.get().facts.get();
        let location = operand.location;
        if let Some(constexpr_type) = constexpr_type {
            let mut interpreter = ConstantInterpreter::new(self)?;
            let mut checked = None;
            if !interpreter.check_c_constexpr_initializer(
                operand,
                constexpr_type,
                member,
                &mut checked,
            )? {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a C constexpr initializer requires an exactly representable constant",
                    ),
                ));
            }
            if let Some(checked) = checked {
                self.record_c_static_value(operand, checked)?;
            }
            return Ok(());
        }
        let Some(facts) = facts else {
            return Ok(());
        };
        let Some(ty) = facts.r#type.get() else {
            return Ok(());
        };
        if operand.kind == ExprKind::Literal || facts.flags() & kFolded != 0 {
            return Ok(());
        }
        if let Some(cast) = operand.downcast::<CastExpr>()
            && CInitializerOf(Some(operand)).is_some()
        {
            self.check_c_static_initializer(cast.get().operand.get().must(), None, None, false)?;
            return Ok(());
        }
        if let Some(literal) = operand.downcast::<FunctionalCastExpr>() {
            let record = ty.unqualified_type().class_entity();
            if (literal.compound_static.get()
                || literal.compound_has(FunctionalCastExpr::Constexpr))
                && (ty.kind == TypeKind::Array || record.is_some())
            {
                return Ok(());
            }
            if self.c_static_initializer_.get()
                && record.is_some()
                && !literal.compound_type.is_null()
                && !literal.compound_has(FunctionalCastExpr::ThreadLocal)
                && !literal.compound_static_copy.get()
            {
                let message = c"a block-scope compound literal initializing static storage is a GNU C extension";
                if !literal.base_.quiet_c_extensions
                    && let Some(positions) = self.positions_.get()
                    && !positions.allow_gnu_c_extension(location, message)?
                {
                    return Err(self.error(location, Message::new(message)));
                }
                self.check_c_static_initializer(
                    literal.get().braced.get().must().upcast(),
                    None,
                    None,
                    true,
                )?;
                literal.compound_static_copy.set(true);
                return Ok(());
            }
            if literal.compound_static_copy.get() {
                return Ok(());
            }
        }
        if self.checked_c_static_value(operand).is_some() {
            return Ok(());
        }
        let mut interpreter = ConstantInterpreter::new(self)?;
        let automatic = self.c_legacy_initializer_.get() == CLegacyInitializer::AutomaticAggregate;
        let message = if automatic {
            c"a nonconstant automatic aggregate initializer requires C99"
        } else {
            c"a forbidden operator in a C90 constant initializer"
        };
        if self.c_legacy_initializer_.get() != CLegacyInitializer::None
            && !interpreter.c_static_initializer_operands(operand, true)?
        {
            self.require_c_extension(location, CEdition::C99, message)?;
            if automatic {
                return Ok(());
            }
        }
        let checked = interpreter.evaluate_c_initializer(operand)?;
        if automatic {
            if checked.is_none() {
                self.require_c_extension(location, CEdition::C99, message)?;
            }
            return Ok(());
        }
        let Some(checked) = checked else {
            return Err(self.error(
                location,
                Message::new(c"a C static initializer requires a constant expression"),
            ));
        };
        self.record_c_static_value(operand, checked)
    }

    #[inline(never)]
    pub(super) fn c_compound_constant(
        &self,
        expr: Node<'a, FunctionalCastExpr>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let list = expr.get().braced.get().must();
        if let Some(stored) = self.checked_c_static_value(list.upcast()) {
            return Ok(Some(stored));
        }
        let mut interpreter = ConstantInterpreter::new(self)?;
        let stored = interpreter.evaluate_c_compound_initializer(list)?;
        if let Some(stored) = stored {
            self.record_c_static_value(list.upcast(), stored)?;
        }
        Ok(stored)
    }

    #[inline(never)]
    pub(crate) fn c_compound_literal(
        &self,
        expr: Node<'a, FunctionalCastExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ExprFacts>>, AnalyzerFailure> {
        let mut runtime_type: Option<ArenaNode<'a, RuntimeTypeEvaluation>> = None;
        let Some(mut ty) = self.type_id_for_use(
            expr.get().compound_type.get().must().get(),
            scope,
            false,
            Some(&mut runtime_type),
            DeclaratorUse::TypeId,
        )?
        else {
            return Ok(None);
        };
        if self.failed() {
            return Ok(None);
        }
        let location = expr.base_.location;
        let list = expr.get().braced.get().must();
        if ty.runtime_array() {
            return Err(self.error(
                location,
                Message::new(c"a C compound literal cannot have variable length array type"),
            ));
        }
        if IsVoid(ty) || ty.kind == TypeKind::Function {
            return Err(self.error(
                location,
                Message::new(c"C compound literal requires an object type"),
            ));
        }
        if ty.kind == TypeKind::Array && !ty.has_array_bound() && list.elements.is_empty() {
            let mut view = DraftVal::<'a, Initializer>::zeroed();
            view.set(|i| &i.kind, InitializerKind::Braced);
            view.set_child(|i| &i.expression, Some(list.upcast()));
            ty = self.complete_array_from_initializer(ty, Some(&*view), true)?;
        }
        let file_scope = ptr::eq(scope.as_ptr(), self.graph_.global.ptr());
        let thread = expr.compound_has(FunctionalCastExpr::ThreadLocal);
        let constant = expr.compound_has(FunctionalCastExpr::Constexpr);
        let explicit_static = expr.compound_has(FunctionalCastExpr::Static);
        if expr.compound_has(FunctionalCastExpr::Register)
            && (file_scope || explicit_static || thread)
        {
            return Err(self.error(
                location,
                Message::new(c"invalid register storage class for a compound literal"),
            ));
        }
        if thread && (constant || (!file_scope && !explicit_static)) {
            return Err(self.error(
                location,
                Message::new(c"invalid thread storage class for a compound literal"),
            ));
        }
        if constant {
            self.check_c_constexpr_type(ty, location)?;
            ty = self.types_.qualified(ty, kConst)?;
        }
        expr.compound_static
            .set(!thread && (file_scope || explicit_static));
        expr.compound_static_copy.set(false);
        let persistent = expr.compound_static.get() || thread;
        if !self.c_inline_constraint_.is_null() {
            self.note_c_inline_object(ty, scope.as_ref(), persistent, location);
        }
        let saved_static = self.c_static_initializer_.get();
        let saved_constexpr = self.c_constexpr_initializer_.get();
        let saved_legacy = self.c_legacy_initializer_.get();
        self.c_static_initializer_.set(persistent);
        self.c_constexpr_initializer_.set(constant);
        self.c_legacy_initializer_.set(
            if expr.compound_static.get()
                && self.c_before_c99_.get()
                && self.c_pedantic_.get()
                && !expr.base_.quiet_c_extensions
            {
                CLegacyInitializer::Static
            } else {
                CLegacyInitializer::None
            },
        );
        let record = ty.unqualified_type().class_entity();
        if persistent
            && self.hosted_.get()
            && record.is_some_and(|record| {
                record.c_contains_flexible_array.get()
                    || record.c_contains_nested_flexible_array.get()
            })
        {
            self.c_designated_list(list, ty, scope, true)?;
        } else {
            self.list_initialize(list, ty, scope, false)?;
        }
        if (persistent || constant) && !self.failed() {
            self.check_c_static_initializer(list.upcast(), constant.then_some(ty), None, false)?;
        }
        if constant && IsComplex(ty) && !self.failed() && self.c_compound_constant(expr)?.is_none()
        {
            return Err(self.error(
                location,
                Message::new(c"a C constexpr compound initializer cannot be evaluated"),
            ));
        }
        self.c_static_initializer_.set(saved_static);
        self.c_constexpr_initializer_.set(saved_constexpr);
        self.c_legacy_initializer_.set(saved_legacy);
        if self.failed() {
            return Ok(None);
        }
        let facts = self.new_facts_node(
            expr.upcast(),
            list.get().base_.facts.get().must().r#type.get(),
            ValueCategory::LValue,
        )?;
        if let Some(runtime_type) = runtime_type {
            self.graph_
                .set_runtime_bounds(expr.as_ptr().cast(), runtime_type.as_ref())?;
            facts.as_ref().or_flags(kRuntimeTypeEvaluation);
        }
        Ok(Some(facts))
    }
}

#[repr(u8)]
enum RegisterObject {
    None,
    Declared,
    CompoundLiteral,
}

fn c_register_object(mut expr: Node<'_, Expr>) -> RegisterObject {
    loop {
        match expr.kind {
            ExprKind::Paren => expr = expr.cast::<ParenExpr>().get().inner.get(),
            ExprKind::Selection => {
                expr = expr.cast::<SelectionExpr>().get().selected.node().must();
            }
            ExprKind::Member => {
                let member = expr.cast::<MemberExpr>();
                if member.op != TokenKind::OP_DOT {
                    return RegisterObject::None;
                }
                expr = member.get().base.node().must();
            }
            ExprKind::Subscript => {
                let subscript = expr.cast::<SubscriptExpr>().get();
                expr = if expr.facts.get().must().flags() & kCommuted != 0 {
                    subscript.index.get().must()
                } else {
                    subscript.base.get().must()
                };
                if expr.facts.get().must().r#type.get().must().kind != TypeKind::Array {
                    return RegisterObject::None;
                }
            }
            ExprKind::Id => {
                let entity = expr.facts.get().must().entity.get();
                return if entity.is_some_and(|entity| entity.flags()[C_REGISTER_STORAGE].get()) {
                    RegisterObject::Declared
                } else {
                    RegisterObject::None
                };
            }
            ExprKind::FunctionalCast => {
                return if expr
                    .cast::<FunctionalCastExpr>()
                    .compound_has(FunctionalCastExpr::Register)
                {
                    RegisterObject::CompoundLiteral
                } else {
                    RegisterObject::None
                };
            }
            _ => return RegisterObject::None,
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(crate) fn check_c_register_address(
        &self,
        expr: Node<'a, Expr>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        match c_register_object(expr) {
            RegisterObject::Declared => Err(self.error(
                location,
                Message::new(c"taking the address of a register object or its subobject"),
            )),
            RegisterObject::CompoundLiteral => Err(self.error(
                location,
                Message::new(c"taking the address of a register compound literal"),
            )),
            RegisterObject::None => Ok(()),
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy)]
struct ExprNode<'a>(Node<'a, Expr>);

impl CppDefault for ExprNode<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

type PendingBounds<'a> = SmallList<ExprNode<'a>, 8>;

fn KnownBoundCondition(expr: Node<'_, Expr>, truth: &mut bool) -> bool {
    let condition = c_initializer_operand(expr);
    let facts = condition.facts.get().must();
    if (condition.kind != ExprKind::Literal && facts.flags() & kFolded == 0)
        || !IsIntegralOrUnscopedEnum(facts.r#type.get().must())
    {
        return false;
    }
    *truth = facts.value() != 0;
    true
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn c_static_initializer_operands(
        &mut self,
        expr: Node<'a, Expr>,
        legacy_initializer: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut pending = PendingBounds::<'a>::new();
        if legacy_initializer {
            pending.push(ExprNode(expr))?;
        } else {
            self.analyzer_
                .visit_runtime_bounds(expr, &mut |bound| pending.push(ExprNode(bound)))?;
        }
        while let Some(&ExprNode(next)) = pending.last() {
            let bound = c_initializer_operand(next);
            pending.truncate(pending.len() - 1);
            match bound.kind {
                ExprKind::Id
                | ExprKind::Literal
                | ExprKind::KeywordLiteral
                | ExprKind::TypeTrait => {}
                ExprKind::Sizeof => {
                    self.analyzer_
                        .visit_runtime_bounds(bound, &mut |e| pending.push(ExprNode(e)))?;
                    if bound.facts.get().must().flags() & kRuntimeSizeOperand != 0
                        && let Some(operand) = bound.cast::<SizeofExpr>().get().operand.get()
                    {
                        pending.push(ExprNode(operand))?;
                    }
                }
                ExprKind::Selection => {
                    pending.push(ExprNode(
                        bound.cast::<SelectionExpr>().get().selected.node().must(),
                    ))?;
                }
                ExprKind::Cast => {
                    self.analyzer_
                        .visit_runtime_bounds(bound, &mut |e| pending.push(ExprNode(e)))?;
                    pending.push(ExprNode(
                        bound.cast::<CastExpr>().get().operand.get().must(),
                    ))?;
                }
                ExprKind::FunctionalCast => {
                    let literal = bound.cast::<FunctionalCastExpr>();
                    self.analyzer_
                        .visit_runtime_bounds(bound, &mut |e| pending.push(ExprNode(e)))?;
                    if let Some(braced) = literal.get().braced.get() {
                        pending.push(ExprNode(braced.upcast()))?;
                    } else {
                        for argument in literal.get().arguments.as_slice() {
                            pending.push(ExprNode(argument.get().must()))?;
                        }
                    }
                }
                ExprKind::BracedInit => {
                    for element in bound.cast::<BracedInitList>().get().elements.as_slice() {
                        pending.push(ExprNode(element.get().must()))?;
                    }
                }
                ExprKind::Member => {
                    pending.push(ExprNode(
                        bound.cast::<MemberExpr>().get().base.node().must(),
                    ))?;
                }
                ExprKind::Subscript => {
                    let subscript = bound.cast::<SubscriptExpr>().get();
                    pending.push(ExprNode(subscript.base.get().must()))?;
                    pending.push(ExprNode(subscript.index.get().must()))?;
                }
                ExprKind::Unary => {
                    let unary = bound.cast::<UnaryExpr>().get();
                    if matches!(unary.op, TokenKind::OP_INC | TokenKind::OP_DEC) {
                        return Ok(false);
                    }
                    pending.push(ExprNode(unary.operand.get().must()))?;
                }
                ExprKind::Binary => {
                    let binary = bound.cast::<BinaryExpr>().get();
                    if binary.op == TokenKind::OP_COMMA {
                        return Ok(false);
                    }
                    let left = binary.left.get().must();
                    pending.push(ExprNode(left))?;
                    let mut truth = false;
                    if !legacy_initializer
                        && matches!(binary.op, TokenKind::OP_LAND | TokenKind::OP_LOR)
                        && KnownBoundCondition(left, &mut truth)
                        && truth == (binary.op == TokenKind::OP_LOR)
                    {
                        continue;
                    }
                    pending.push(ExprNode(binary.right.get().must()))?;
                }
                ExprKind::Conditional => {
                    let choice = bound.cast::<ConditionalExpr>().get();
                    let condition = choice.condition.get().must();
                    pending.push(ExprNode(condition))?;
                    let mut truth = false;
                    if !legacy_initializer && KnownBoundCondition(condition, &mut truth) {
                        let selected = if truth {
                            choice.then_expr.get()
                        } else {
                            choice.else_expr.get()
                        };
                        if let Some(selected) = selected {
                            pending.push(ExprNode(selected))?;
                        }
                    } else {
                        if let Some(then_expr) = choice.then_expr.get() {
                            pending.push(ExprNode(then_expr))?;
                        }
                        pending.push(ExprNode(choice.else_expr.get().must()))?;
                    }
                }
                ExprKind::Call | ExprKind::BuiltinTrait => {
                    let facts = bound.facts.get().must();
                    if bound.kind == ExprKind::Call
                        && legacy_initializer
                        && facts
                            .entity
                            .get_as::<FunctionEntity>()
                            .is_some_and(|function| function.builtin.get() != BuiltinFunction::None)
                    {
                        continue;
                    }
                    if facts.flags() & kFolded == 0 {
                        return Ok(false);
                    }
                }
                _ => return Ok(false),
            }
        }
        Ok(true)
    }

    pub(crate) fn evaluate_c_initializer(
        &mut self,
        expr: Node<'a, Expr>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        self.analyzer_
            .graph_
            .constant_evaluations
            .update(|mut counter| *counter.pre_increment());
        self.c_constant_expression_ = true;
        self.c_static_initializer_ = true;
        let mut value = expr;
        if let Some(literal) = expr.downcast::<FunctionalCastExpr>()
            && expr.facts.get().must().flags() & kRuntimeTypeEvaluation == 0
            && (literal.compound_static.get() || literal.compound_static_copy.get())
        {
            value = literal.get().braced.get().must().upcast();
        }
        let mut result = ConstValueDraft::zero();
        if !self.rvalue(value, &mut result)? || !self.complete(&result)? || self.incomplete_class_ {
            return Ok(None);
        }
        self.publish(&result, expr.location)
    }
}
