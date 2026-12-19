//! Closure creation, capture discovery/finalization, call operators and numbering.
use super::analysis_records_h::LambdaFrame;
use super::analyzer_h::{
    Analyzer, AnalyzerFailure, DeclaratorUse, DeferredUse, DeferredUseKind, Message,
};
use super::analyzer_keys_h::{ClosureContextKey, EntityPair, LocalNumberKey};
use super::ast_declarations_h::{
    ConstrainedTemplateDecl, Decl, DeclKind, FunctionBody, FunctionDecl, TemplateDecl,
};
use super::ast_expressions_h::{
    BinaryExpr, ConditionalExpr, Expr, ExprKind, LambdaCapture, LambdaExpr, MemberExpr,
    SubscriptExpr,
};
use super::ast_names_h::{ListLink, Name, NameComponent, NameComponentKind};
use super::ast_types_h::{
    AttributeKind, DeclSpecKind, DeclSpecifier, Declarator, DeclaratorSuffix, DeclaratorSuffixKind,
    FunctionQualifier, FunctionQualifierKind, Initializer, ParameterClause,
};
use super::constant_values_h::{HeldAsConstant, ValueKind};
use super::conversions_h::{ClassOfRef, IsIntegralOrUnscopedEnum, IsScalar, IsVoid};
use super::declaration_records_h::{ConstructionKind, Specifiers};
use super::entity_records_h::{
    ClassEntity, Entity, EntityKind, SubobjectMutability, TemplateParameterEntity, VariableEntity,
};
use super::expression_facts_h::{
    Conversion, ConversionDraft, ExprFacts, LvalueTransform, ValueCategory, kCommuted,
    kOperatorCall, kStaticConstant,
};
use super::function_records_h::{
    Capture, ClosureFacts, CopyKind, FunctionEffect, FunctionEntity, head_ref,
};
use super::fundamental_type_h::FundamentalType;
use super::lookup_h::LookupFilter;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Access, Constant, RefQualifier, Type, TypeKind, kConst, kVolatile};
use super::small_list_h::SmallList;
use super::template_records_h::TypeList;
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, OptChild, OptRef, RefNode};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::io::{Cursor, Write};
use std::mem::MaybeUninit;
use std::num::NonZeroU32;
use std::ops::ControlFlow;
use std::ptr;

#[repr(transparent)]
#[derive(Clone, Copy)]
struct FrameToken(NonZeroU32);

impl CppDefault for FrameToken {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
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

impl Zeroed for TemplateDecl {
    const ZEROED: Self = Self {
        base_: Zeroed::ZEROED,
        parameters: OptRef::null(),
        declaration: OptChild::null(),
    };
}

impl Zeroed for ConstrainedTemplateDecl {
    const ZEROED: Self = Self {
        base_: Zeroed::ZEROED,
        constraint: OptChild::null(),
    };
}

impl Zeroed for FunctionDecl {
    const ZEROED: Self = Self {
        base_: Zeroed::ZEROED,
        specifiers: ListLink::none(),
        declarator: OptRef::null(),
        body: Zeroed::ZEROED,
        attributes: OptRef::null(),
        declared: Link::null(),
    };
}

fn DeclaratorId<'a>(mut declarator: Option<RefNode<'a, Declarator>>) -> Option<RefNode<'a, Name>> {
    while let Some(current) = declarator {
        if let Some(name) = current.get().name.get() {
            return Some(name);
        }
        declarator = current.get().nested.get();
    }
    None
}

fn InNestedBody(scope: Option<&Scope>, owner: Option<&Scope>) -> bool {
    let Some(owner) = owner else {
        return false;
    };
    let mut nested = false;
    let mut s = scope;
    while let Some(current) = s {
        if ptr::eq(current, owner) {
            return nested;
        }
        nested = nested || current.kind == ScopeKind::Class || current.kind == ScopeKind::Function;
        s = current.parent.get();
    }
    false
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn captured_type(
        &self,
        entity: GraphRef<'a, Entity>,
        r#type: &'a Type,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let Some(owner) = entity.owner.get() else {
            return Ok(r#type);
        };
        if owner.kind != ScopeKind::Block && owner.kind != ScopeKind::Function {
            return Ok(r#type);
        }
        if let Some(variable) = entity.downcast::<VariableEntity>()
            && (variable.is_static.get()
                || variable.is_extern.get()
                || variable.is_thread_local().get()
                || variable.member.get())
        {
            return Ok(r#type);
        }
        let entity_ptr = entity.as_ptr().cast_const();
        let mut copy_mutable: Option<bool> = None;
        let found_copy = self.for_each_body_frame(|context| {
            let Some(frame_id) = context.lambda else {
                return ControlFlow::Break(false);
            };
            let function = context.function.must();
            if !function.scope.is_null() && Self::encloses(function.scope.get(), Some(owner)) {
                return ControlFlow::Break(false);
            }
            let (closure_ptr, expr) = self
                .lambda_frame_ref(frame_id, |frame| {
                    (
                        frame.closure.must().as_ptr().cast_const(),
                        frame.expr.must(),
                    )
                })
                .must();
            let by_copy = self.captured_.find(&EntityPair {
                first: closure_ptr.cast(),
                second: entity_ptr,
            });
            if by_copy.is_none() && !expr.has_default() {
                return ControlFlow::Break(false);
            }
            if by_copy.map_or(expr.capture_default != TokenKind::OP_ASS, |c| !c) {
                return ControlFlow::Continue(());
            }
            copy_mutable = Some(expr.is_mutable());
            ControlFlow::Break(true)
        });
        if found_copy != Some(true) {
            return Ok(r#type);
        }
        let member = if r#type.is_reference() {
            r#type.element_type().must()
        } else {
            r#type
        };
        if member.kind == TypeKind::Function {
            return Ok(r#type);
        }
        Ok(if copy_mutable.must() {
            member
        } else {
            self.types_.qualified(member, member.cv | kConst)?
        })
    }

    #[inline(never)]
    pub(super) fn add_capture(
        &self,
        frame_id: NonZeroU32,
        entity: GraphRef<'a, Entity>,
        written: bool,
        by_copy: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let closure_ptr = self
            .lambda_frame_ref(frame_id, |frame| frame.closure.must().as_ptr().cast_const())
            .must();
        let key = EntityPair {
            first: closure_ptr.cast(),
            second: entity.as_ptr().cast_const(),
        };
        if self.captured_.contains(&key) {
            if written {
                return Err(self.error(
                    location,
                    Message::new(c"an entity captured twice (5.1.2p8)"),
                ));
            }
            return Ok(());
        }
        self.captured_.insert(&key, &by_copy)?;
        self.lambda_frame_mut(frame_id, |frame| frame.captures.push(entity))
            .must()?;
        Ok(())
    }

    pub(super) fn capture_variable(
        &self,
        entity: GraphRef<'a, Entity>,
        location: u32,
        defer_failure: bool,
    ) -> Result<bool, AnalyzerFailure> {
        enum WalkStop {
            Found,
            NotFound,
            SealedUnfound,
            Alloc(BadAlloc),
        }
        let entity_ptr = entity.as_ptr().cast_const();
        let entity_owner = entity.owner.get();
        let is_init_capture = entity
            .downcast::<VariableEntity>()
            .is_some_and(|v| v.init_capture().get());
        let mut crossed = SmallList::<FrameToken, 8>::new();
        let stop = self.for_each_body_frame(|context| {
            let Some(function) = context.function else {
                return ControlFlow::Break(WalkStop::NotFound);
            };
            if !function.scope.is_null() && Self::encloses(function.scope.get(), entity_owner) {
                return ControlFlow::Break(WalkStop::Found);
            }
            let Some(frame_id) = context.lambda else {
                return ControlFlow::Break(WalkStop::NotFound);
            };
            let (closure_ptr, expr, is_sealed) = self
                .lambda_frame_ref(frame_id, |frame| {
                    (
                        frame.closure.must().as_ptr().cast_const(),
                        frame.expr.must(),
                        frame.sealed,
                    )
                })
                .must();
            let key = EntityPair {
                first: closure_ptr.cast(),
                second: entity_ptr,
            };
            if is_init_capture && self.captured_.contains(&key) {
                return ControlFlow::Break(WalkStop::Found);
            }
            if is_sealed {
                if !self.captured_.contains(&key) {
                    return ControlFlow::Break(if defer_failure {
                        WalkStop::NotFound
                    } else {
                        WalkStop::SealedUnfound
                    });
                }
                return ControlFlow::Break(WalkStop::Found);
            }
            if defer_failure && !expr.has_default() && !self.captured_.contains(&key) {
                return ControlFlow::Break(WalkStop::NotFound);
            }
            if let Err(err) = crossed.push(FrameToken(frame_id)) {
                return ControlFlow::Break(WalkStop::Alloc(err));
            }
            ControlFlow::Continue(())
        });
        match stop {
            Some(WalkStop::Found) => {}
            None | Some(WalkStop::NotFound) => return Ok(false),
            Some(WalkStop::Alloc(err)) => return Err(err.into()),
            Some(WalkStop::SealedUnfound) => {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a templated lambda's body names an automatic variable its closure did not capture",
                    ),
                ));
            }
        }
        let mut i = crossed.len() as u32;
        while i != 0 {
            i = i.wrapping_sub(1);
            let frame_id = crossed[i as usize].0;
            let (closure_ptr, expr) = self
                .lambda_frame_ref(frame_id, |frame| {
                    (
                        frame.closure.must().as_ptr().cast_const(),
                        frame.expr.must(),
                    )
                })
                .must();
            if self.captured_.contains(&EntityPair {
                first: closure_ptr.cast(),
                second: entity_ptr,
            }) {
                continue;
            }
            if !expr.has_default() {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a lambda odr-uses an automatic variable it does not capture (5.1.2p11)",
                    ),
                ));
            }
            self.add_capture(
                frame_id,
                entity,
                false,
                expr.capture_default == TokenKind::OP_ASS,
                location,
            )?;
        }
        Ok(true)
    }

    pub(super) fn potential_array_operand(
        &self,
        expr: Node<'a, Expr>,
        target: &'a Type,
    ) -> Result<Option<&'a Conversion>, AnalyzerFailure> {
        let facts = expr.get().facts.get().must();
        let mut conversion = ConversionDraft::zeroed();
        if !self
            .conversions()
            .implicit(&Self::operand_of(facts), target, false, &mut conversion)?
        {
            self.substitution_error(
                expr.location,
                Message::new(c"invalid array operand conversion"),
                false,
            )?;
            return Ok(None);
        }
        Ok(Some(self.record_conversion(facts, &conversion)?))
    }

    #[inline(never)]
    pub(super) fn potential_use(
        &self,
        expr: Node<'a, Expr>,
        binding: Option<&ConversionDraft<'_>>,
        discarded: bool,
    ) -> Result<(), AnalyzerFailure> {
        if self.capture_scan_.get().is_some()
            && self.body_field(|body| &body.pattern).unwrap_or(false)
        {
            return Ok(());
        }
        let Some(root_facts) = expr.get().facts.get() else {
            return Ok(());
        };
        if self.unevaluated_.get() != 0 || !root_facts.potential_result() {
            return Ok(());
        }
        let ty = root_facts.r#type.get().must();
        let discard = discarded && ty.cv & kVolatile == 0;
        let read = !discarded
            && binding.is_some_and(|b| {
                b.constructor.is_none() && b.first == LvalueTransform::LvalueToRvalue
            })
            && ty.cv & kVolatile == 0
            && ty.unqualified_type().kind != TypeKind::Class;
        let mut discards = SmallList::<ExprNode<'a>, 16>::new();
        let mut work = SmallList::<ExprNode<'a>, 16>::new();
        work.push(ExprNode(expr))?;
        while !work.is_empty() {
            let e = WithoutParentheses(work.pop().must().0);
            let Some(facts) = e.get().facts.get() else {
                continue;
            };
            if !facts.potential_result() {
                continue;
            }
            facts.set_potential_result(false);
            if discard {
                facts.set_non_odr_value(true);
                discards.push(ExprNode(e))?;
            }
            let entity = facts.entity.handle();
            let variable = entity.and_then(GraphRef::downcast::<VariableEntity>);
            let leaf = e.kind == ExprKind::Id
                || (e.kind == ExprKind::Member && variable.is_some_and(|var| !var.member.get()));
            if leaf && let Some(entity) = entity {
                let value = if let Some(var) = variable {
                    self.variable_value(var.get())?
                } else {
                    None
                };
                let entity_ty = entity.get().r#type.get().must();
                let reference = entity_ty.is_reference();
                let usable_reference = reference && value.is_some();
                let original = usable_reference
                    || (discard && !reference)
                    || (read
                        && value.is_some()
                        && self.present_mutable_subobjects(entity_ty, 0)?
                            == SubobjectMutability::None);
                if original {
                    facts.set_non_odr_value(if discard {
                        variable.is_none_or(|var| !Self::OriginalStorageAvailable(var.get()))
                    } else {
                        value.is_some()
                    });
                    continue;
                }
                let automatic = entity.owner.get().is_some_and(|owner| {
                    owner.kind == ScopeKind::Block || owner.kind == ScopeKind::Function
                }) && variable.is_none_or(|var| {
                    !var.is_static.get() && !var.is_extern.get() && !var.is_thread_local().get()
                });
                if automatic && !self.capture_variable(entity, e.location, false)? {
                    return Err(self.error(
                        e.location,
                        Message::new(
                            c"a local class odr-uses an automatic variable of an enclosing function (9.8p1)",
                        ),
                    ));
                }
                continue;
            }
            match e.kind {
                ExprKind::Member => {
                    let base = e.cast::<MemberExpr>().get().base.node().must();
                    work.push(ExprNode(base))?;
                }
                ExprKind::Subscript => {
                    let subscript = e.cast::<SubscriptExpr>().get();
                    let array = if facts.flags() & kCommuted != 0 {
                        subscript.index.get().must()
                    } else {
                        subscript.base.get().must()
                    };
                    work.push(ExprNode(array))?;
                }
                ExprKind::Binary => {
                    let binary = e.cast::<BinaryExpr>().get();
                    let operand = if binary.op == TokenKind::OP_COMMA {
                        binary.right.get().must()
                    } else {
                        binary.left.get().must()
                    };
                    work.push(ExprNode(operand))?;
                }
                ExprKind::Conditional => {
                    let choice = e.cast::<ConditionalExpr>().get();
                    let then_expr = choice
                        .then_expr
                        .get()
                        .unwrap_or_else(|| choice.condition.get().must());
                    work.push(ExprNode(then_expr))?;
                    work.push(ExprNode(choice.else_expr.get().must()))?;
                }
                _ => {}
            }
        }
        for i in (0..discards.len()).rev() {
            let e = discards[i].0;
            let facts = e.get().facts.get().must();
            match e.kind {
                ExprKind::Member => {
                    if let Some(var) = facts
                        .entity
                        .handle()
                        .and_then(GraphRef::downcast::<VariableEntity>)
                        && var.member.get()
                    {
                        let base = e.cast::<MemberExpr>().get().base.node().must();
                        facts.set_non_odr_value(base.get().facts.get().must().non_odr_value());
                    }
                }
                ExprKind::Subscript => {
                    let subscript = e.cast::<SubscriptExpr>().get();
                    let array = if facts.flags() & kCommuted != 0 {
                        subscript.index.get().must()
                    } else {
                        subscript.base.get().must()
                    };
                    facts.set_non_odr_value(array.get().facts.get().must().non_odr_value());
                }
                ExprKind::Binary => {
                    let binary = e.cast::<BinaryExpr>().get();
                    let operand = if binary.op == TokenKind::OP_COMMA {
                        binary.right.get().must()
                    } else {
                        binary.left.get().must()
                    };
                    facts.set_non_odr_value(operand.get().facts.get().must().non_odr_value());
                }
                ExprKind::Conditional => {
                    let choice = e.cast::<ConditionalExpr>().get();
                    let then_expr = choice
                        .then_expr
                        .get()
                        .unwrap_or_else(|| choice.condition.get().must());
                    let else_expr = choice.else_expr.get().must();
                    facts.set_non_odr_value(
                        then_expr.get().facts.get().must().non_odr_value()
                            || else_expr.get().facts.get().must().non_odr_value(),
                    );
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub(super) fn odr_use_constant_operand(
        &self,
        expr: Node<'a, Expr>,
    ) -> Result<(), AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let Some(facts) = e.get().facts.get() else {
            return Ok(());
        };
        if facts.category() == ValueCategory::PRValue || facts.flags() & kOperatorCall != 0 {
            return Ok(());
        }
        if let Some(conditional) = e.downcast::<ConditionalExpr>() {
            if let Some(then_expr) = conditional.get().then_expr.get() {
                self.odr_use_constant_operand(then_expr)?;
            }
            self.odr_use_constant_operand(conditional.get().else_expr.get().must())?;
            return Ok(());
        }
        if let Some(binary) = e.downcast::<BinaryExpr>()
            && binary.op == TokenKind::OP_COMMA
        {
            self.odr_use_constant_operand(binary.get().right.get().must())?;
            return Ok(());
        }
        if e.kind != ExprKind::Id {
            return Ok(());
        }
        let Some(entity) = facts.entity.handle() else {
            return Ok(());
        };
        let Some(variable) = entity.downcast::<VariableEntity>() else {
            return Ok(());
        };
        let Some(owner) = entity.owner.get() else {
            return Ok(());
        };
        if owner.kind != ScopeKind::Block && owner.kind != ScopeKind::Function {
            return Ok(());
        }
        if variable.is_static.get() || variable.is_extern.get() || variable.is_thread_local().get()
        {
            return Ok(());
        }
        if facts.flags() & kStaticConstant == 0
            && !(variable.is_constexpr.get()
                && IsScalar(variable.base.r#type.get().must())
                && facts.r#type.get().must().cv & kVolatile == 0)
        {
            return Ok(());
        }
        if !self.capture_variable(entity, e.location, false)? {
            return Err(self.error(
                e.location,
                Message::new(
                    c"a local class odr-uses an automatic variable of an enclosing function (9.8p1)",
                ),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn sealed_frame(
        &self,
        closure: &'a ClassEntity,
        frame: &mut LambdaFrame<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let closure_ptr = ptr::from_ref(closure);
        let Some(facts_node) = self.graph_.closure_facts_node(closure_ptr) else {
            return Ok(false);
        };
        let facts = facts_node.as_ref();
        let Some(lambda_expr) = facts.lambda.node() else {
            return Ok(false);
        };
        let closure_handle = closure
            .scope
            .get()
            .must()
            .entity
            .handle()
            .and_then(GraphRef::downcast::<ClassEntity>)
            .must();
        frame.closure = Some(self.arena_.own_graph(closure_handle));
        frame.facts = Some(facts_node);
        frame.expr = Some(lambda_expr);
        frame.this_captured = !facts.this_member.is_null();
        frame.this_copied = frame.this_captured
            && ClassOfRef(facts.this_member.get().must().base.r#type.get().must()).is_some();
        frame.sealed = true;
        for capture in facts.capture_slice() {
            let captured_entity = capture.entity.handle().must();
            frame.captures.push(captured_entity)?;
            let key = EntityPair {
                first: closure_ptr.cast(),
                second: captured_entity.as_ptr().cast_const(),
            };
            if !self.captured_.contains(&key) {
                let value = !capture
                    .member
                    .get()
                    .must()
                    .base
                    .r#type
                    .get()
                    .must()
                    .is_reference();
                self.captured_.insert(&key, &value)?;
            }
        }
        Ok(true)
    }

    pub(super) fn capture_this(&self, location: u32) -> Result<(), AnalyzerFailure> {
        if self.unevaluated_.get() != 0 {
            if self.deferring() {
                self.defer_use(DeferredUse {
                    kind: DeferredUseKind::This,
                    call: false,
                    expr: None,
                    facts: None,
                    entity: None,
                    function: None,
                    function_node: None,
                    scope: None,
                    message: None,
                    location,
                })?;
            }
            return Ok(());
        }
        let mut missing = false;
        self.for_each_body_field(
            |body| &body.lambda,
            |lambda| {
                let Some(frame_id) = lambda else {
                    return ControlFlow::Break(());
                };
                let action = self
                    .lambda_frame_mut(frame_id, |frame| {
                        if frame.this_captured {
                            0u8
                        } else if !frame.expr.must().has_default() || frame.sealed {
                            1u8
                        } else {
                            frame.this_captured = true;
                            2u8
                        }
                    })
                    .must();
                match action {
                    0 => ControlFlow::Break(()),
                    1 => {
                        missing = true;
                        ControlFlow::Break(())
                    }
                    _ => ControlFlow::Continue(()),
                }
            },
        );
        if missing {
            return Err(self.error(
                location,
                Message::new(c"a lambda uses `this` without capturing it (5.1.2p10)"),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn closure_conversion(
        &self,
        entity: &'a ClassEntity,
        conversion_function: bool,
    ) -> Result<(), AnalyzerFailure> {
        let Some(facts_node) = self.graph_.closure_facts_node(ptr::from_ref(entity)) else {
            return Ok(());
        };
        let facts = facts_node.as_ref();
        if !facts.convertible()
            || !facts.conversion.is_null()
            || (!facts.invoker.is_null() && !conversion_function)
        {
            return Ok(());
        }
        let call = facts.call.get().must();
        // Resolve the C++17 exception type before reading the canonical signature.
        if self.cxx17_.get() {
            self.function_nothrow(call)?;
        }
        let operator_type = call.base.r#type.get().must().canonical_type();
        let function_type = self.types_.function_with_exception(
            operator_type.element_type().must(),
            operator_type.param_list(),
            operator_type.variadic,
            0,
            RefQualifier::None,
            operator_type.owner_type(),
        )?;
        let closure_scope_node = facts_node
            .get_same_link(|f| &f.call)
            .must()
            .get_same_link(|f| &f.base.owner)
            .must();
        let closure_scope = closure_scope_node.as_ref();
        if facts.invoker.is_null() {
            let invoker_key = match self.invoker_key_.get() {
                Some(key) => key,
                None => {
                    let key = self.special_key_ref(c"__invoke")?;
                    self.invoker_key_.set(Some(key));
                    key
                }
            };
            let invoker = self.new_entity_node::<FunctionEntity>(
                EntityKind::Function,
                Some(invoker_key),
                Some(closure_scope_node),
                Some(function_type),
            )?;
            let invoker_ref = invoker.as_ref();
            invoker_ref.label.set_static(c"_FUN");
            let sig = self.signature_of(function_type)?;
            invoker.set_link_ref(|f| &f.signature, Some(sig));
            invoker_ref.member.set(true);
            invoker_ref.is_static.set(true);
            invoker_ref.is_inline.set(true);
            invoker_ref.is_constexpr.set(call.is_constexpr.get());
            invoker_ref.is_consteval().set(call.is_consteval().get());
            invoker_ref.inline_member.set(true);
            invoker_ref.defined.set(true);
            invoker.set_identity_link(|f| &f.body, call.body.borrow());
            facts_node.get_same_link(|f| &f.call).must().copy_same_link(
                |f| &f.scope,
                invoker,
                |f| &f.scope,
            );
            invoker.set_link_ref(|f| &f.parameters, call.parameters.get());
            invoker_ref.exception_spec.set(call.exception_spec.get());
            invoker_ref.nothrow.set(call.nothrow.get());
            if let Some(thrown) = self.graph_.throw_specification_types(&call.base) {
                self.graph_
                    .set_throw_specification_types(&invoker_ref.base, thrown)?;
            }
            facts_node.set_link(|f| &f.invoker, Some(invoker));
        }
        if !conversion_function {
            return Ok(());
        }
        let pointer = self.types_.pointer(function_type)?;
        let conversion_type =
            self.types_
                .function(pointer, &[], false, kConst, RefQualifier::None)?;
        let conversion = self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            self.conversion_key_.get(),
            Some(closure_scope_node),
            Some(conversion_type),
        )?;
        let conversion_ref = conversion.as_ref();
        conversion_ref
            .label
            .set_static(c"operator <function pointer>");
        let sig = self.signature_of(conversion_type)?;
        conversion.set_link_ref(|f| &f.signature, Some(sig));
        conversion_ref.member.set(true);
        conversion_ref.conversion.set(true);
        conversion_ref.is_inline.set(true);
        conversion_ref.is_constexpr.set(self.cxx17_.get());
        conversion_ref.is_consteval().set(call.is_consteval().get());
        conversion_ref.inline_member.set(true);
        conversion_ref.nothrow.set(true);
        let binding = self.new_binding_node(
            BindingKind::Function,
            self.conversion_key_.get(),
            Some(conversion.upcast()),
            Some(conversion_type),
        )?;
        binding.set_same_link(|b| &b.declared_in, Some(closure_scope_node));
        binding.as_ref().access.set(Access::Public);
        self.names_.declare(closure_scope, binding)?;
        facts_node.set_link(|f| &f.conversion, Some(conversion));
        Ok(())
    }

    pub(super) fn require_deduced(
        &self,
        function: &'a FunctionEntity,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if self.cxx17_.get() {
            self.function_nothrow(function)?;
        }
        if !self.holds_auto(
            function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type(),
        ) {
            return Ok(true);
        }
        if function.instantiated.get()
            && self.instantiate_definition_ref(function)?
            && !self.holds_auto(
                function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type(),
            )
        {
            return Ok(true);
        }
        self.substitution_error(
            location,
            Message::new(c"a function whose return type is not deduced yet (7.1.6.4p11)"),
            false,
        )
    }

    #[inline(never)]
    pub(super) fn local_name(
        &self,
        expr: Option<Node<'a, Expr>>,
        facts: Option<&'a ExprFacts>,
        entity: Option<GraphRef<'a, Entity>>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        if self.unevaluated_.get() != 0 {
            if self.deferring() {
                self.defer_use(DeferredUse {
                    kind: DeferredUseKind::Local,
                    call: false,
                    expr,
                    facts,
                    entity,
                    function: None,
                    function_node: None,
                    scope,
                    message: None,
                    location: 0,
                })?;
            }
            return Ok(());
        }
        let expr = expr.must();
        let facts = facts.must();
        let entity = entity.must();
        let scope_ref = scope.map(ArenaNode::as_ref);
        if self
            .default_argument_scope_
            .get()
            .is_some_and(|s| scope_ref.is_some_and(|sc| ptr::eq(s, sc)))
            && entity.kind() == EntityKind::Parameter
        {
            return Err(self.error(
                expr.location,
                Message::new(c"a parameter used as an evaluated expression in a default argument"),
            ));
        }
        let variable = entity.downcast::<VariableEntity>();
        if !self.semantic()
            || self.template_depth_.get() != 0
            || !InNestedBody(scope_ref, entity.owner.get())
        {
            return Ok(());
        }
        if let Some(variable) = variable
            && variable.is_static.get()
        {
            let entity_owner = entity.owner.get();
            self.for_each_body_field(
                |body| &body.function,
                |function| {
                    let Some(function) = function else {
                        return ControlFlow::Break(());
                    };
                    if !function.scope.is_null()
                        && Self::encloses(function.scope.get(), entity_owner)
                    {
                        return ControlFlow::Break(());
                    }
                    function.names_enclosing_statics.set(true);
                    ControlFlow::Continue(())
                },
            );
            return Ok(());
        }
        if let Some(variable) = variable
            && (variable.is_extern.get() || variable.is_thread_local().get())
        {
            return Ok(());
        }
        let facts_ty = facts.r#type.get().must();
        let mut value = Constant::zero();
        let integer = variable.is_some()
            && facts_ty.cv & kConst != 0
            && IsIntegralOrUnscopedEnum(facts_ty)
            && self.constant_value(Some(expr), scope, &mut value, false)?;
        let published = if let Some(var) = variable
            && (var.is_constexpr.get() || var.base.r#type.get().must().is_reference())
        {
            self.variable_value(var.get())?
        } else {
            None
        };
        let scalar = variable.is_some_and(|var| {
            var.is_constexpr.get()
                && IsScalar(var.base.r#type.get().must())
                && facts_ty.cv & kVolatile == 0
                && published.is_some()
        });
        if integer {
            facts.or_flags(kStaticConstant);
            facts.set_value(value.bits);
        } else if let Some(published) = published
            && scalar
            && published.kind() == ValueKind::Integer
            && HeldAsConstant(published)
        {
            facts.or_flags(kStaticConstant);
            facts.set_value(published.bits());
        }
        let original = published.is_some()
            && (variable.must().base.r#type.get().must().is_reference()
                || facts.flags() & kStaticConstant == 0);
        facts.set_potential_result(original);
        let has_default = self
            .body_field(|body| &body.lambda)
            .flatten()
            .is_some_and(|frame_id| {
                self.lambda_frame_ref(frame_id, |frame| frame.expr.must().has_default())
                    .unwrap_or(false)
            });
        let capture = original || (!integer && !scalar) || has_default;
        let captured = capture && self.capture_variable(entity, expr.location, true)?;
        if capture && !captured && !integer && !scalar {
            facts.set_potential_result(true);
        }
        if captured {
            let entity_ptr = entity.as_ptr().cast_const();
            let mut need_const = false;
            self.for_each_body_field(
                |body| &body.lambda,
                |lambda| {
                    let Some(frame_id) = lambda else {
                        return ControlFlow::Break(());
                    };
                    let (closure_ptr, is_mutable) = self
                        .lambda_frame_ref(frame_id, |frame| {
                            (
                                frame.closure.must().as_ptr().cast_const(),
                                frame.expr.must().is_mutable(),
                            )
                        })
                        .must();
                    let by_copy = self.captured_.find(&EntityPair {
                        first: closure_ptr.cast(),
                        second: entity_ptr,
                    });
                    if by_copy != Some(true) {
                        return ControlFlow::Continue(());
                    }
                    if !is_mutable {
                        need_const = true;
                    }
                    ControlFlow::Break(())
                },
            );
            if need_const {
                let cur_ty = facts.r#type.get().must();
                if cur_ty.kind != TypeKind::Function {
                    let qualified = self.types_.qualified(cur_ty, cur_ty.cv | kConst)?;
                    self.arena_
                        .own_ref(facts)
                        .set_link_ref(|f| &f.r#type, Some(qualified));
                }
            }
        }
        Ok(())
    }

    pub(super) fn return_deduction(
        &self,
        facts: &'a ExprFacts,
        location: u32,
        operand: Node<'a, Expr>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let constrained = !self.placeholder_constraints_.is_empty();
        let (placeholder, body_function) = self
            .with_body_ref(|body| (body.placeholder, body.function))
            .must();
        if self
            .decltype_auto_placeholder_ref()
            .is_some_and(|da| placeholder.is_some_and(|p| ptr::eq(p, da)))
        {
            let result = self.decltype_result(operand, facts)?;
            if constrained {
                self.check_result_constraint(result, location, || {
                    self.body_field(|body| &body.function).flatten().must()
                })?;
            }
            return Ok(result);
        }
        let function = body_function.must();
        if function
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .and_then(|e| self.graph_.closure_call(ptr::from_ref(e).cast()))
            .is_some_and(|call| ptr::eq(call, function))
        {
            let decayed = self.decayed(facts)?;
            let result = if IsVoid(decayed) {
                self.types_.fundamental_ref(FundamentalType::Void).must()
            } else {
                decayed.canonical_type()
            };
            if constrained {
                self.check_result_constraint(Some(result), location, || {
                    self.body_field(|body| &body.function).flatten().must()
                })?;
            }
            return Ok(Some(result));
        }
        let declared = placeholder.must();
        let mut deduced = TypeList::new();
        deduced.push(None)?;
        let facts_ty = facts.r#type.get().must();
        if IsVoid(facts_ty) {
            if !self
                .auto_placeholder_ref()
                .is_some_and(|auto| ptr::eq(declared.unqualified_type(), auto))
            {
                return Err(self.error(
                    location,
                    Message::new(c"a void return deduces no reference or pointer to auto"),
                ));
            }
            if constrained {
                self.check_result_constraint(Some(facts_ty), location, || {
                    self.body_field(|body| &body.function).flatten().must()
                })?;
            }
            return Ok(self.types_.fundamental_ref(FundamentalType::Void));
        }
        if !self.deduce_argument(declared, facts_ty, facts.category(), 0, &mut deduced)?
            || deduced.as_slice()[0].is_none()
        {
            return Err(self.error(
                location,
                Message::new(c"the return statement deduces no return type (7.1.6.4p7)"),
            ));
        }
        let deduced_type = deduced.as_slice()[0].must();
        if constrained {
            self.check_result_constraint(Some(deduced_type), location, || {
                self.body_field(|body| &body.function).flatten().must()
            })?;
        }
        Ok(Some(
            self.replaced_auto(declared, deduced_type, 0)?
                .canonical_type(),
        ))
    }

    #[inline(never)]
    pub(super) fn deduced_result(
        &self,
        facts: Option<&'a ExprFacts>,
        location: u32,
        operand: Option<Node<'a, Expr>>,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let placeholder = self.body_field(|body| &body.placeholder).must();
        let result = if let Some(facts) = facts {
            self.return_deduction(facts, location, operand.must())?
        } else if placeholder.is_none_or(|p| {
            self.auto_placeholder_ref()
                .is_some_and(|auto| ptr::eq(p.unqualified_type(), auto))
                || self
                    .decltype_auto_placeholder_ref()
                    .is_some_and(|da| ptr::eq(p, da))
        }) {
            self.types_.fundamental_ref(FundamentalType::Void)
        } else {
            None
        };
        let Some(result) = result else {
            return Err(self.error(
                location,
                Message::new(c"a return without a value deduces no reference or pointer to auto"),
            ));
        };
        if facts.is_none() && !self.placeholder_constraints_.is_empty() && placeholder.is_some() {
            self.check_result_constraint(Some(result), location, || {
                self.body_field(|body| &body.function).flatten().must()
            })?;
        }
        if self.semantic() && self.template_depth_.get() == 0 {
            self.check_abstract_object(Some(result), location)?;
        }
        let (deduced, body_result, body_function) = self
            .with_body_ref(|body| (body.deduced, body.result, body.function))
            .must();
        if deduced {
            let body_result = body_result.must();
            if !ptr::eq(result.canonical_type(), body_result.canonical_type()) {
                return Err(self.error(
                    location,
                    Message::new(c"return statements deduce different return types (7.1.6.4p9)"),
                ));
            }
            return Ok(body_result);
        }
        self.deduce_function_result_ref(body_function.must(), result)?;
        self.update_body(|body| {
            body.result = Some(result);
            body.deduced = true;
        });
        Ok(result)
    }

    #[inline(always)]
    fn deduce_function_result_ref(
        &self,
        function: &'a FunctionEntity,
        result: &'a Type,
    ) -> Result<(), AnalyzerFailure> {
        let old = function.base.r#type.get().must();
        if function.templated.get()
            && function.placeholder_result.get()
            && let Some(templ) = function.templ.get()
            && templ.definition_type.is_null()
        {
            self.arena_
                .own_ref(templ)
                .set_link_ref(|t| &t.definition_type, Some(old));
        }
        let new_type = self.types_.function_with_exception(
            result,
            old.param_list(),
            old.variadic,
            old.function_cv,
            old.r#ref,
            old.owner_type(),
        )?;
        let function_in = self.arena_.own_ref(function);
        function_in.set_link_ref(|f| &f.base.r#type, Some(new_type));
        let sig = self.signature_of(new_type)?;
        function_in.set_link_ref(|f| &f.signature, Some(sig));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn deduce_function_result(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        result: &'a Type,
    ) -> Result<(), AnalyzerFailure> {
        self.deduce_function_result_ref(function.as_ref(), result)
    }

    #[inline(never)]
    pub(super) fn lambda_expression(
        &self,
        expr: Node<'a, LambdaExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        if expr_ref.is_mutable() && expr_ref.parameters.get().is_some_and(|p| p.explicit_object) {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                super::analyzer_h::Message::new(c"an explicit object lambda cannot be mutable"),
            ));
        }

        let location = expr_ref.base_.location;
        if expr_ref.is_constexpr() && !self.cxx17_.get() {
            return Err(self.error(location, Message::new(c"a constexpr lambda requires C++17")));
        }
        if !self.cxx20_.get()
            && self.unevaluated_.get() & (super::analyzer_h::kConstantProbeOperand - 1) != 0
        {
            return Err(self.error(
                location,
                Message::new(c"a lambda-expression in an unevaluated operand requires C++20"),
            ));
        }
        if self.template_depth_.get() != 0 {
            return Err(self.error(
                location,
                Message::new(
                    c"a lambda in a template definition is analyzed in its instantiations",
                ),
            ));
        }
        let typed_before = expr_ref
            .base_
            .facts
            .get()
            .and_then(|f| ClassOfRef(f.r#type.get().must()));
        if let Some(typed_before) = typed_before
            && self
                .graph_
                .closure_call(ptr::from_ref(typed_before))
                .is_some()
        {
            return Ok(Some(
                self.new_facts_node(
                    expr.upcast(),
                    typed_before.base.r#type.get(),
                    ValueCategory::PRValue,
                )?
                .as_ref(),
            ));
        }
        let where_ = self.declaration_scope_node(scope);
        let closure = self.new_class(TokenKind::KW_CLASS, None, Some(where_))?;
        let mut buffer = [0u8; 40];
        let local_num = self.graph_.local_types.get().wrapping_add(1);
        self.graph_.local_types.set(local_num);
        let mut cursor = Cursor::new(&mut buffer[..]);
        let _ = write!(&mut cursor, "__lambda{local_num}");
        let length = cursor.position() as usize;
        let label = self.copy_label_bytes(&buffer[..length])?;
        closure.set_cstr_link(|c| &c.label, Some(label));
        closure.set_cstr_link(|c| &c.local_label, Some(label));
        let closure_scope = self.new_scope_node(
            ScopeKind::Class,
            Some(where_),
            Some(where_),
            Some(closure.upcast()),
            Some(label),
        )?;
        closure.set_same_link(|c| &c.scope, Some(closure_scope));
        Scope::set_dumped(closure_scope.as_ref(), false);
        let facts_node = self.arena_.alloc_zeroed_node::<ClosureFacts>()?;
        facts_node.set_link_ref(
            |f| &f.enclosing,
            self.body_field(|body| &body.function).flatten(),
        );
        facts_node.as_ref().clause_token.set(expr_ref.clause_token);
        facts_node.as_ref().body_token.set(expr_ref.body_token);
        if !expr_ref.template_parameters.is_null() {
            return self.templated_lambda(closure, facts_node, expr, scope);
        }
        let Some(call) = self.closure_call(Some(closure), expr, Some(scope))? else {
            return Ok(None);
        };
        facts_node.set_same_link(|f| &f.call, Some(call));
        self.graph_
            .closure_index
            .set(closure.as_ptr().cast(), self.graph_.closures.len() as u32)?;
        self.graph_.closures.push(facts_node)?;
        let closure_ref = closure.as_ref();
        closure_ref.complete.set(true);
        closure_ref.empty.set(true);
        closure_ref.not_aggregate.set(true);
        if self.semantic() {
            self.number_closure(closure, facts_node)?;
        }
        let frame = LambdaFrame {
            closure: Some(closure),
            facts: Some(facts_node),
            expr: Some(expr),
            this_captured: false,
            this_copied: false,
            sealed: false,
            captures: SmallList::new(),
        };
        let deducible =
            self.with_lambda_frame(frame, |frame_id| -> Result<bool, AnalyzerFailure> {
                let capture_scope = self.explicit_captures(frame_id, scope)?;
                let mut body_draft = self
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<FunctionBody>()?;
                body_draft.set_child_cell(|b| &b.body, expr_ref.body.get());
                let body = body_draft.publish_ref();
                let mut parent = capture_scope;
                if let Some(pattern_parameters) = expr_ref.pattern_parameters.get() {
                    parent = self.function_pack_scope(
                        capture_scope,
                        pattern_parameters.get(),
                        expr_ref.parameter_packs.as_slice(),
                        call.as_ref().base.r#type.get().must(),
                    )?;
                }
                let saved_scope = self.expression_scope_.get();
                let saved_naming = self.naming_class_.get();
                let saved_prefix = self.last_prefix_.get();
                let saved_unevaluated = self.unevaluated_.get();
                let saved_deferring = self.deferring_.get();
                let saved_throwing = self.potentially_throwing_.get();
                let saved_soft = self.soft_substitution_.get();
                let saved_callee = self.callee_name_.get();
                let saved_deducing = self.deducing_call_.get();
                let saved_lambda = self.pending_lambda_.get();
                self.unevaluated_.set(0);
                self.deferring_.set(0);
                self.soft_substitution_.set(0);
                self.callee_name_.set(false);
                self.deducing_call_.set(
                    if expr_ref.trailing.is_null() && !expr_ref.body.is_null() {
                        Some(call.as_ref())
                    } else {
                        None
                    },
                );
                self.pending_lambda_.set(Some(frame_id));
                self.lambda_bodies_
                    .set(self.lambda_bodies_.get().wrapping_add(1));
                let deducible = match self.function_body(
                    call,
                    call.as_ref().base.r#type.get().must(),
                    expr_ref.parameters.get(),
                    body,
                    Some(closure_scope),
                    Some(parent),
                ) {
                    Ok(value) => value,
                    Err(error) => {
                        if self.pending_lambda_.get() == Some(frame_id) {
                            self.pending_lambda_.set(saved_lambda);
                        }
                        return Err(error);
                    }
                };
                self.lambda_bodies_
                    .set(self.lambda_bodies_.get().wrapping_sub(1));
                self.pending_lambda_.set(saved_lambda);
                self.deducing_call_.set(saved_deducing);
                self.expression_scope_.set(saved_scope);
                self.naming_class_.set(saved_naming);
                self.last_prefix_.set(saved_prefix);
                self.unevaluated_.set(saved_unevaluated);
                self.deferring_.set(saved_deferring);
                self.potentially_throwing_.set(saved_throwing);
                self.soft_substitution_.set(saved_soft);
                self.callee_name_.set(saved_callee);
                let initialized_scope = if !ptr::eq(capture_scope.as_ref(), scope.as_ref()) {
                    Some(capture_scope.as_ref())
                } else {
                    None
                };
                self.finish_captures(frame_id, initialized_scope)?;
                Ok(deducible)
            })?;
        if self.semantic() {
            self.declare_destructor(closure, location)?;
            self.classify_copy_members(closure)?;
            self.virtual_facts(closure, location)?;
        }
        if self.lambda_bodies_.get() == 0 {
            self.captured_.clear()?;
        }
        if !expr_ref.has_default() && expr_ref.captures.is_empty() && self.semantic() {
            facts_node.as_ref().set_convertible(true);
            closure_ref.has_conversion_functions.set(true);
        }
        if !deducible && self.deferring_reserved_.get() != 0 {
            Self::defer_reserved_call(self, location);
            return Ok(None);
        }
        Ok(Some(
            self.new_facts_node(
                expr.upcast(),
                closure_ref.base.r#type.get(),
                ValueCategory::PRValue,
            )?
            .as_ref(),
        ))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn templated_lambda(
        &self,
        closure: ArenaNode<'a, ClassEntity>,
        facts: ArenaNode<'a, ClosureFacts>,
        expr: Node<'a, LambdaExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        self.graph_
            .closure_index
            .set(closure.as_ptr().cast(), self.graph_.closures.len() as u32)?;
        self.graph_.closures.push(facts)?;
        facts.set_link_node(|f| &f.lambda, Some(expr));
        let closure_ref = closure.as_ref();
        closure_ref.empty.set(true);
        closure_ref.not_aggregate.set(true);
        let frame = LambdaFrame {
            closure: Some(closure),
            facts: Some(facts),
            expr: Some(expr),
            this_captured: false,
            this_copied: false,
            sealed: false,
            captures: SmallList::new(),
        };
        self.with_lambda_frame(frame, |frame_id| -> Result<(), AnalyzerFailure> {
            let capture_scope = self.explicit_captures(frame_id, scope)?;
            let initialized_scope = if !ptr::eq(capture_scope.as_ref(), scope.as_ref()) {
                Some(capture_scope.as_ref())
            } else {
                None
            };
            let call = self.templated_closure_call(closure, expr, capture_scope, frame_id)?;
            facts.set_same_link(|f| &f.call, Some(call));
            closure_ref.complete.set(true);
            if self.semantic() {
                self.number_closure(closure, facts)?;
            }
            let count = self
                .lambda_frame_ref(frame_id, |f| f.captures.len())
                .must();
            for i in 0..count {
                let entity = self
                    .lambda_frame_ref(frame_id, |f| f.captures[i])
                    .must();
                if entity
                    .owner
                    .get()
                    .is_some_and(|o| initialized_scope.is_some_and(|is| ptr::eq(o, is)))
                    && entity
                        .downcast::<VariableEntity>()
                        .is_some_and(|v| v.init_capture().get())
                {
                    continue;
                }
                if !self.capture_variable(entity, expr_ref.base_.location, false)? {
                    return Err(self.error(
                        expr_ref.base_.location,
                        Message::new(
                            c"a lambda captures an automatic variable outside its enclosing function",
                        ),
                    ));
                }
            }
            let this_captured = self
                .lambda_frame_ref(frame_id, |f| f.this_captured)
                .must();
            if this_captured {
                self.capture_this(expr_ref.base_.location)?;
            }
            self.finish_captures(frame_id, initialized_scope)
        })?;
        if self.semantic() {
            self.declare_destructor(closure, expr_ref.base_.location)?;
            self.classify_copy_members(closure)?;
            self.virtual_facts(closure, expr_ref.base_.location)?;
        }
        if self.lambda_bodies_.get() == 0 {
            self.captured_.clear()?;
        }
        Ok(Some(
            self.new_facts_node(
                expr.upcast(),
                closure_ref.base.r#type.get(),
                ValueCategory::PRValue,
            )?
            .as_ref(),
        ))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn templated_closure_call(
        &self,
        closure: ArenaNode<'a, ClassEntity>,
        expr: Node<'a, LambdaExpr>,
        _scope: ArenaNode<'a, Scope>,
        frame_id: NonZeroU32,
    ) -> Result<ArenaNode<'a, FunctionEntity>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let mut arena = self.arena_.as_discard_arena();
        let mut components = self.arena_.alloc_zeroed_draft_slice::<NameComponent>(1)?;
        components.as_mut_slice()[0].update_tagged_head(
            |c| &c.head,
            |h| {
                h.kind = NameComponentKind::Operator;
                h.op = TokenKind::OP_LPAREN;
                h.location = location;
            },
        );
        let components = components.publish();
        let mut name = arena.alloc_zeroed::<Name>()?;
        name.set_list(|n| &n.components, components);
        name.set(|n| &n.location, location);
        let name = name.publish_ref();

        let constraints = expr_ref.constraints.get();
        let mut q_count = 0usize;
        if !expr_ref.is_mutable() && !expr_ref.parameters.get().is_some_and(|p| p.explicit_object) {
            q_count += 1;
        }
        if expr_ref.has_noexcept() {
            q_count += 1;
        }
        if expr_ref.has_throw() {
            q_count += 1;
        }
        if !expr_ref.trailing.is_null() {
            q_count += 1;
        }
        if constraints.is_some_and(|c| !c.trailing.is_null()) {
            q_count += 1;
        }
        let qualifiers = if q_count != 0 {
            let mut slice = self
                .arena_
                .alloc_zeroed_draft_slice::<FunctionQualifier>(q_count)?;
            let mut idx = 0usize;
            let buf = slice.as_mut_slice();
            if !expr_ref.is_mutable()
                && !expr_ref.parameters.get().is_some_and(|p| p.explicit_object)
            {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::Cv);
                buf[idx].set(|q| &q.token, TokenKind::KW_CONST);
                idx += 1;
            }
            if expr_ref.has_noexcept() {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::Noexcept);
                buf[idx].set(|q| &q.location, location);
                buf[idx].set(|q| &q.has_operand, !expr_ref.noexcept_operand.is_null());
                buf[idx].set_child(|q| &q.noexcept_operand, expr_ref.noexcept_operand.get());
                idx += 1;
            }
            if expr_ref.has_throw() {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::Throw);
                buf[idx].set(|q| &q.location, location);
                buf[idx].set_opt_ref_list(
                    |q| &q.throw_types,
                    ArenaSlice::<()>::from_opt_ref_list(&expr_ref.throw_types),
                );
                idx += 1;
            }
            if let Some(trailing) = expr_ref.trailing.get() {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::TrailingReturn);
                buf[idx].set_ref(|q| &q.trailing, Some(trailing));
                idx += 1;
            }
            if let Some(c) = constraints
                && let Some(trailing_req) = c.get().trailing.get()
            {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::Requires);
                buf[idx].set_child(|q| &q.noexcept_operand, Some(trailing_req));
            }
            slice.publish()
        } else {
            ArenaSlice::empty()
        };

        let parameters = if let Some(generic) = expr_ref.generic_parameters.get() {
            generic
        } else if let Some(params) = expr_ref.parameters.get() {
            params
        } else {
            arena.alloc_zeroed::<ParameterClause>()?.publish_ref()
        };
        let mut suffixes = self
            .arena_
            .alloc_zeroed_draft_slice::<DeclaratorSuffix>(1)?;
        suffixes.as_mut_slice()[0].set(|s| &s.kind, DeclaratorSuffixKind::Function);
        suffixes.as_mut_slice()[0].set_ref(|s| &s.parameters, Some(parameters));
        suffixes.as_mut_slice()[0].set_list(|s| &s.qualifiers, qualifiers);
        let suffixes = suffixes.publish();

        let mut declarator = arena.alloc_zeroed::<Declarator>()?;
        declarator.set(|d| &d.location, location);
        declarator.set_ref(|d| &d.name, Some(name));
        declarator.set_ref_cell(|d| &d.attributes, expr_ref.attributes.get());
        declarator.set_list(|d| &d.suffixes, suffixes);
        let declarator = declarator.publish_ref();

        let spec_count = if self.cxx17_.get() { 2 } else { 1 };
        let mut specifiers = self
            .arena_
            .alloc_zeroed_draft_slice::<DeclSpecifier>(spec_count)?;
        specifiers.as_mut_slice()[0].update_tagged_head(
            |s| &s.head,
            |h| {
                h.kind = DeclSpecKind::Keyword;
                h.keyword = TokenKind::KW_AUTO;
                h.location = location;
            },
        );
        if spec_count == 2 {
            specifiers.as_mut_slice()[1].update_tagged_head(
                |s| &s.head,
                |h| {
                    h.kind = DeclSpecKind::Keyword;
                    h.keyword = TokenKind::KW_CONSTEXPR;
                    h.location = location;
                },
            );
        }
        let specifiers = specifiers.publish();

        let mut function = arena.alloc_zeroed::<FunctionDecl>()?;
        function
            .sub_mut(|f| &f.base_)
            .set(|d| &d.kind, DeclKind::Function);
        function
            .sub_mut(|f| &f.base_)
            .set(|d| &d.location, location);
        function.set_list(|f| &f.specifiers, specifiers);
        function.set_ref(|f| &f.declarator, Some(declarator));
        function
            .sub_mut(|f| &f.body)
            .set_child_cell(|b| &b.body, expr_ref.body.get());
        let function = function.publish_derived().upcast();

        let head_constraint = constraints.and_then(|c| c.get().head.get());
        let templ_decl: Node<'a, Decl> = if let Some(head_constraint) = head_constraint {
            let mut templ = arena.alloc_zeroed::<ConstrainedTemplateDecl>()?;
            templ
                .sub_mut(|t| &t.base_)
                .sub_mut(|t| &t.base_)
                .set(|d| &d.kind, DeclKind::ConstrainedTemplate);
            templ
                .sub_mut(|t| &t.base_)
                .sub_mut(|t| &t.base_)
                .set(|d| &d.location, location);
            templ
                .sub_mut(|t| &t.base_)
                .set_ref(|t| &t.parameters, expr_ref.template_parameters.get());
            templ
                .sub_mut(|t| &t.base_)
                .set_child(|t| &t.declaration, Some(function));
            templ.set_child(|t| &t.constraint, Some(head_constraint));
            templ.publish_derived().upcast().upcast()
        } else {
            let mut templ = arena.alloc_zeroed::<TemplateDecl>()?;
            templ
                .sub_mut(|t| &t.base_)
                .set(|d| &d.kind, DeclKind::Template);
            templ.sub_mut(|t| &t.base_).set(|d| &d.location, location);
            templ.set_ref(|t| &t.parameters, expr_ref.template_parameters.get());
            templ.set_child(|t| &t.declaration, Some(function));
            templ.publish_derived().upcast()
        };

        let closure_scope = closure.get_same_link(|c| &c.scope).must();
        let saved_access = self.current_access_.get();
        let saved_member_scope = self.member_scope_.get();
        let saved_scan = self.capture_scan_.get();
        let first_deferred = self.deferred_.len();
        self.current_access_.set(TokenKind::KW_PUBLIC);
        self.member_scope_.set(Some(closure_scope.as_ref()));
        self.class_depth_
            .set(self.class_depth_.get().wrapping_add(1));
        self.declaration(templ_decl, closure_scope)?;
        self.class_depth_
            .set(self.class_depth_.get().wrapping_sub(1));
        self.current_access_.set(saved_access);
        self.member_scope_.set(saved_member_scope);
        self.capture_scan_.set(Some(frame_id));
        let finished = self.finish_class_nesting(first_deferred);
        self.capture_scan_.set(saved_scan);
        finished?;
        let op_key = self.operator_key(TokenKind::OP_LPAREN)?.must();
        let found =
            self.names_
                .qualified(closure_scope.as_ref(), op_key, LookupFilter::Ordinary)?;
        let Some(binding) = found
            .binding
            .filter(|binding| binding.kind == BindingKind::Function)
        else {
            return Err(self.error(
                location,
                Message::new(c"a templated lambda without its call operator"),
            ));
        };
        Ok(binding
            .get_same_link(|b| &b.entity)
            .and_then(ArenaNode::downcast::<FunctionEntity>)
            .must())
    }

    #[inline(never)]
    pub(super) fn scan_nested_lambda(
        &self,
        lambda: Node<'a, LambdaExpr>,
        mut scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let lambda_ref = lambda.get();
        for capture in lambda_ref.captures.iter() {
            if let Some(initializer) = capture.initializer.get() {
                self.initializer_names(initializer, scope, false)?;
                continue;
            }
            if capture.kind == TokenKind::KW_THIS || capture.kind == TokenKind::OP_STAR {
                self.capture_scan_mut(|frame| {
                    if frame.expr.must().has_default() {
                        frame.this_captured = true;
                    }
                });
                continue;
            }
            let found =
                self.unqualified(scope, capture.name.get().must(), LookupFilter::Ordinary)?;
            if let Some(binding) = found.binding {
                self.scan_capture(binding.as_ref(), lambda_ref.base_.location)?;
            }
        }
        let Some(body) = lambda_ref.body.get() else {
            return Ok(());
        };
        if let Some(template_parameters) = lambda_ref.template_parameters.get() {
            let parameters = self.new_scope_node(
                ScopeKind::TemplateParameters,
                Some(scope),
                Some(scope),
                None,
                None,
            )?;
            Scope::set_dumped(parameters.as_ref(), false);
            let mut entities: Vec<ArenaNode<'a, TemplateParameterEntity>> = Vec::new();
            self.template_parameters(
                template_parameters,
                parameters,
                true,
                Some(&mut entities),
                -1,
            )?;
            scope = parameters;
        }
        let inner = self.new_scope_node(ScopeKind::Block, Some(scope), Some(scope), None, None)?;
        Scope::set_dumped(inner.as_ref(), false);
        let unknown = self.new_entity_node::<TemplateParameterEntity>(
            EntityKind::TemplateParameter,
            None,
            Some(inner),
            None,
        )?;
        let placeholder = self
            .types_
            .named(TypeKind::TemplateParameter, unknown.upcast())?;
        unknown.set_link_ref(|u| &u.base.r#type, Some(placeholder));
        for capture in lambda_ref.captures.iter() {
            if !capture.initializer.is_null() {
                let variable = self.new_entity_node::<VariableEntity>(
                    EntityKind::Variable,
                    capture.name.get(),
                    Some(inner),
                    Some(placeholder),
                )?;
                let binding = self.new_binding_node(
                    BindingKind::Variable,
                    capture.name.get(),
                    Some(variable.upcast()),
                    Some(placeholder),
                )?;
                binding.as_ref().set_dependent(true);
                binding.as_ref().set_hidden(true);
                self.declare_in(inner, binding)?;
            }
        }
        if let Some(parameters) = lambda_ref.parameters.get() {
            for parameter in parameters.get().parameters.iter() {
                let id = DeclaratorId(parameter.get().must().get().declarator.get());
                if let Some(id) = id {
                    let last = id.get().last_component();
                    if last.kind == NameComponentKind::Identifier {
                        let name = last.identifier();
                        let parameter = self.new_entity_node::<Entity>(
                            EntityKind::Parameter,
                            name,
                            Some(inner),
                            Some(placeholder),
                        )?;
                        let binding = self.new_binding_node(
                            BindingKind::Parameter,
                            name,
                            Some(parameter),
                            Some(placeholder),
                        )?;
                        binding.as_ref().set_dependent(true);
                        binding.as_ref().set_hidden(true);
                        self.declare_in(inner, binding)?;
                    }
                }
            }
        }
        self.statement(body.upcast(), inner)?;
        Ok(())
    }

    #[cold]
    #[inline(never)]
    pub(super) fn explicit_captures(
        &self,
        frame_id: NonZeroU32,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let (expr, closure) = self
            .lambda_frame_ref(frame_id, |frame| (frame.expr.must(), frame.closure.must()))
            .must();
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let mut inner = scope;
        for capture in expr_ref.captures.iter() {
            if !capture.initializer.is_null() && ptr::eq(inner.as_ref(), scope.as_ref()) {
                inner = self.new_scope_node(ScopeKind::Block, Some(scope), None, None, None)?;
                Scope::set_dumped(inner.as_ref(), false);
                let closure_scope = closure.get_same_link(|c| &c.scope).must();
                closure_scope.set_same_link(|s| &s.parent, Some(inner));
                Scope::set_has_parameter_packs(
                    closure_scope.as_ref(),
                    Scope::has_parameter_packs(closure_scope.as_ref())
                        || Scope::has_parameter_packs(inner.as_ref()),
                );
            }
        }
        for capture in expr_ref.captures.iter() {
            if !ptr::eq(inner.as_ref(), scope.as_ref())
                && let Some(capture_name) = capture.name.get()
            {
                let prior = self.names_.unqualified(
                    inner.as_ref(),
                    capture_name,
                    LookupFilter::Ordinary,
                )?;
                if prior.binding.is_some_and(|binding| {
                    binding
                        .declared_in
                        .get()
                        .is_some_and(|s| ptr::eq(s, inner.as_ref()))
                }) {
                    return Err(self.error(
                        location,
                        Message::new(c"an identifier appears twice in a lambda capture list"),
                    ));
                }
            }
            if let Some(initializer) = capture.initializer.get() {
                if let Some(parameters) = expr_ref.parameters.get() {
                    for parameter in parameters.get().parameters.iter() {
                        let parameter = parameter.get().must();
                        if let Some(name) = DeclaratorId(parameter.get().declarator.get())
                            && name.get().last_component().identifier().is_some_and(|id| {
                                capture.name.get().is_some_and(|cn| ptr::eq(id, cn))
                            })
                        {
                            return Err(self.error(
                                location,
                                Message::new(
                                    c"an initialized capture and a lambda parameter have the same name",
                                ),
                            ));
                        }
                    }
                }
                InitializedCapture {
                    analyzer: self,
                    frame: frame_id,
                    capture,
                    outer: scope,
                    inner,
                    initializer,
                }
                .initialized_capture()?;
                continue;
            }
            if capture.kind == TokenKind::KW_THIS || capture.kind == TokenKind::OP_STAR {
                let copy = capture.kind == TokenKind::OP_STAR;
                let this_captured = self
                    .lambda_frame_ref(frame_id, |frame| frame.this_captured)
                    .must();
                if this_captured
                    || (!copy
                        && expr_ref.has_default()
                        && expr_ref.capture_default == TokenKind::OP_ASS)
                {
                    return Err(self.error(
                        location,
                        Message::new(
                            c"`this` captured twice or after a copy capture-default (5.1.2p8)",
                        ),
                    ));
                }
                if self.body_this_type().is_none() {
                    return Err(self.error(
                        location,
                        Message::new(
                            c"`this` captured outside a non-static member function (5.1.2p8)",
                        ),
                    ));
                }
                self.capture_this(location)?;
                self.lambda_frame_mut(frame_id, |frame| {
                    frame.this_captured = true;
                    frame.this_copied = copy;
                });
                continue;
            }
            if capture.pack {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a capture pack expansion that names no function parameter pack (14.5.3p5)",
                    ),
                ));
            }
            if capture.by_reference
                && expr_ref.has_default()
                && expr_ref.capture_default == TokenKind::OP_AMP
            {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a reference capture after a reference capture-default (5.1.2p8)",
                    ),
                ));
            }
            if !capture.by_reference
                && expr_ref.has_default()
                && expr_ref.capture_default == TokenKind::OP_ASS
            {
                return Err(self.error(
                    location,
                    Message::new(c"a copy capture after a copy capture-default (5.1.2p8)"),
                ));
            }
            let found =
                self.unqualified(scope, capture.name.get().must(), LookupFilter::Ordinary)?;
            let binding = if found.found() { found.binding } else { None };
            let automatic = binding.is_some_and(|binding| {
                if binding.entity.is_null() {
                    return false;
                }
                if binding.kind == BindingKind::Parameter {
                    return true;
                }
                if binding.kind != BindingKind::Variable {
                    return false;
                }
                let variable = binding.entity.get_as::<VariableEntity>().must();
                !variable.is_static.get()
                    && !variable.is_extern.get()
                    && !variable.is_thread_local().get()
                    && !variable.member.get()
                    && variable.base.owner.get().is_some_and(|scope| {
                        scope.kind == ScopeKind::Block || scope.kind == ScopeKind::Function
                    })
            });
            if !automatic || self.body_.is_null() {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a capture names no automatic variable of the reaching scope (5.1.2p10)",
                    ),
                ));
            }
            let found_binding_node = binding.must();
            let found_binding = found_binding_node.as_ref();
            let entity_node = found_binding_node.get_same_link(|b| &b.entity).must();
            let entity = entity_node.as_graph_ref();
            if !self.capture_variable(entity, location, false)? {
                return Err(self.error(
                    location,
                    Message::new(c"a capture of a variable a local class cannot use (5.1.2p10)"),
                ));
            }
            self.add_capture(frame_id, entity, true, !capture.by_reference, location)?;
            if !ptr::eq(inner.as_ref(), scope.as_ref()) {
                let variable = entity_node.as_ref();
                let new_binding = self.new_binding_node(
                    found_binding.kind,
                    capture.name.get(),
                    Some(entity_node),
                    variable.r#type.get(),
                )?;
                self.declare_in(inner, new_binding)?;
            }
        }
        Ok(inner)
    }

    #[cold]
    #[inline(never)]
    pub(super) fn finish_captures(
        &self,
        frame_id: NonZeroU32,
        initialized_scope: Option<&'a Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let (facts, closure, expr, this_captured, this_copied, count) = self
            .lambda_frame_ref(frame_id, |frame| {
                (
                    frame.facts.must(),
                    frame.closure.must(),
                    frame.expr.must(),
                    frame.this_captured,
                    frame.this_copied,
                    frame.captures.len() as u32,
                )
            })
            .must();
        let closure_ref = closure.as_ref();
        let closure_scope_node = closure.get_same_link(|c| &c.scope).must();
        if this_captured {
            let this_type = self.body_this_type().must();
            let ty = if this_copied {
                this_type.element_type().must()
            } else {
                this_type
            };
            let member = self.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                None,
                Some(closure_scope_node),
                Some(ty),
            )?;
            member.as_ref().member.set(true);
            self.add_data_member(closure, member.upcast(), 0, false, 0, false)?;
            facts.set_link(|f| &f.this_member, Some(member));
            if this_copied {
                let ctor = self.capture_constructor(closure_ref, ty, expr.base_.location)?;
                facts.set_link_ref(|f| &f.this_constructor, ctor);
            }
        }
        // C++ allocates the capture array only when there are captures
        // (`count != 0 ? arena_.allocate(...) : nullptr`).
        let captures = if count == 0 {
            crate::compat::arena_slice::ArenaCellSlice::empty()
        } else {
            let mut captures = self
                .arena_
                .alloc_zeroed_draft_slice::<Capture>(count as usize)?;
            for i in 0..count {
                let entity = self
                    .lambda_frame_ref(frame_id, |frame| frame.captures[i as usize])
                    .must();
                let declared_ty = entity.get().r#type.get().must();
                let ty = if declared_ty.is_reference() {
                    declared_ty.element_type().must()
                } else {
                    declared_ty
                };
                let by_copy = self.captured_.find(&EntityPair {
                    first: closure.as_ptr().cast(),
                    second: entity.as_ptr().cast_const(),
                });
                let copy = by_copy == Some(true) && ty.kind != TypeKind::Function;
                let member_ty = if copy {
                    ty
                } else {
                    self.types_.reference(ty, false)?
                };
                let member = self.new_entity_node::<VariableEntity>(
                    EntityKind::Variable,
                    None,
                    Some(closure_scope_node),
                    Some(member_ty),
                )?;
                member.as_ref().member.set(true);
                self.add_data_member(closure, member.upcast(), 0, false, 0, false)?;
                let variable = entity.downcast::<VariableEntity>();
                let initialized = variable.is_some_and(|var| {
                    var.base
                        .owner
                        .get()
                        .is_some_and(|o| initialized_scope.is_some_and(|is| ptr::eq(o, is)))
                        && var.init_capture().get()
                });
                let constructor = if initialized {
                    variable.must().get().constructor.get()
                } else if copy {
                    self.capture_constructor(closure_ref, ty, expr.base_.location)?
                } else {
                    None
                };
                let initializer = if initialized {
                    variable.must().get().member_initializer.get()
                } else {
                    None
                };
                let slot = &mut captures.as_mut_slice()[i as usize];
                slot.set_link_graph(|c| &c.entity, Some(entity));
                slot.set_link_arena(|c| &c.member, Some(member));
                slot.set_link_ref(|c| &c.constructor, constructor);
                slot.set_link_ref(|c| &c.initializer, initializer);
            }
            captures.publish_cell_slice()
        };
        facts.set_packed_cell_slice(|f| &f.captures, captures);
        if count != 0 || this_captured {
            closure_ref.empty.set(false);
            closure_ref.non_pod.set(true);
        }
        Ok(())
    }

    pub(super) fn capture_constructor(
        &self,
        closure: &'a ClassEntity,
        ty: &'a Type,
        location: u32,
    ) -> Result<Option<&'a FunctionEntity>, AnalyzerFailure> {
        let mut element = ty;
        while element.kind == TypeKind::Array {
            element = element.element_type().must();
        }
        let Some(cls) = ClassOfRef(element) else {
            return Ok(None);
        };
        if !self.require_complete(Some(cls))? {
            return Err(self.error(
                location,
                Message::new(c"a capture by copy of an object of incomplete class type"),
            ));
        }
        let mut deleted = false;
        let constructor = self.subobject_copy(
            cls,
            CopyKind::CopyConstructor,
            (element.cv, 0),
            Some(closure),
            Some(&mut deleted),
            (ConstructionKind::Direct, false),
        )?;
        let Some(constructor) = constructor else {
            return Err(self.error(
                location,
                Message::new(
                    c"a capture by copy of a class object without an accessible copy constructor (5.1.2p21)",
                ),
            ));
        };
        if deleted {
            return Err(self.error(
                location,
                Message::new(
                    c"a capture by copy of a class object without an accessible copy constructor (5.1.2p21)",
                ),
            ));
        }
        let constructor_ref = constructor.as_ref();
        self.odr_use_node(constructor, true, None)?;
        if !constructor_ref.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        Ok(Some(constructor_ref))
    }

    #[inline(never)]
    pub(super) fn closure_call(
        &self,
        closure: Option<ArenaNode<'a, ClassEntity>>,
        expr: Node<'a, LambdaExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let scope = scope.must();
        let mut arena = self.arena_.as_discard_arena();
        let mut q_count = 0usize;
        if !expr_ref.is_mutable() && !expr_ref.parameters.get().is_some_and(|p| p.explicit_object) {
            q_count += 1;
        }
        if expr_ref.has_throw() {
            q_count += 1;
        }
        if !expr_ref.trailing.is_null() {
            q_count += 1;
        }
        let qualifiers = if q_count != 0 {
            let mut slice = self
                .arena_
                .alloc_zeroed_draft_slice::<FunctionQualifier>(q_count)?;
            let mut idx = 0usize;
            let buf = slice.as_mut_slice();
            if !expr_ref.is_mutable()
                && !expr_ref.parameters.get().is_some_and(|p| p.explicit_object)
            {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::Cv);
                buf[idx].set(|q| &q.token, TokenKind::KW_CONST);
                idx += 1;
            }
            if expr_ref.has_throw() {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::Throw);
                buf[idx].set(|q| &q.location, location);
                buf[idx].set_opt_ref_list(
                    |q| &q.throw_types,
                    ArenaSlice::<()>::from_opt_ref_list(&expr_ref.throw_types),
                );
                idx += 1;
            }
            if let Some(trailing) = expr_ref.trailing.get() {
                buf[idx].set(|q| &q.kind, FunctionQualifierKind::TrailingReturn);
                buf[idx].set_ref(|q| &q.trailing, Some(trailing));
            }
            slice.publish()
        } else {
            ArenaSlice::empty()
        };
        let params = if let Some(p) = expr_ref.parameters.get() {
            p
        } else {
            arena.alloc_zeroed::<ParameterClause>()?.publish_ref()
        };
        let mut suffix_draft = arena.alloc_zeroed::<DeclaratorSuffix>()?;
        suffix_draft.set(|s| &s.kind, DeclaratorSuffixKind::Function);
        suffix_draft.set_ref(|s| &s.parameters, Some(params));
        suffix_draft.set_list(|s| &s.qualifiers, qualifiers);
        let suffix = suffix_draft.publish_ref();

        let saved_prototype = self.pending_prototype_.get();
        let saved_placeholder = self.placeholder_suffix_.get();
        if self.cxx14_.get() {
            self.placeholder_suffix_.set(Some(suffix));
        }
        let result = if !expr_ref.trailing.is_null() {
            self.auto_placeholder_ref()
        } else {
            self.types_.fundamental_ref(FundamentalType::Void)
        };
        let ty = self.apply_suffix(
            suffix.get(),
            result,
            scope,
            location,
            closure.map(ArenaNode::as_ref),
            DeclaratorUse::Declaration,
        );
        self.placeholder_suffix_.set(saved_placeholder);
        let ty = ty?;
        self.pending_prototype_.set(saved_prototype);
        // A deferred reserved builtin call in its declarator (see
        // deferrable_statement), or an invalid parameter or result type in a
        // substitution (14.8.2p8): no call operator.
        if self.failed() {
            return Ok(None);
        }
        let ty = ty.must();
        if self.semantic() && self.template_depth_.get() == 0 {
            let canonical = ty.canonical_type();
            self.check_abstract_object(canonical.element_type(), location)?;
            for &param in canonical.param_list() {
                self.check_abstract_object(Some(param), location)?;
            }
        }
        let name = self.operator_key(TokenKind::OP_LPAREN)?;
        let closure = closure.must();
        let closure_scope_node = closure.get_same_link(|c| &c.scope).must();
        let closure_scope = closure_scope_node.as_ref();
        let call = self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            name,
            Some(closure_scope_node),
            Some(ty),
        )?;
        let call_ref = call.as_ref();
        call_ref.label.set_static(c"operator()");
        let sig = self.signature_of(ty)?;
        call.set_link_ref(|f| &f.signature, Some(sig));
        if !expr_ref.trailing.is_null() && self.cxx20_.get() {
            self.note_placeholder_constraint(
                ptr::from_ref(call_ref).cast(),
                Self::result_placeholder(None, || Some(suffix.get())),
            )?;
        }
        call_ref.member.set(true);
        call_ref.is_operator.set(true);
        call_ref.operator_token.set(TokenKind::OP_LPAREN);
        call_ref.is_inline.set(true);
        call_ref.is_constexpr.set(self.cxx17_.get());
        call_ref.is_consteval().set(expr_ref.is_consteval());
        call_ref.inline_member.set(true);
        call_ref.defined.set(true);
        call.set_link_ref_node(|f| &f.parameters, expr_ref.parameters.get());
        call_ref
            .exception_spec
            .set(expr_ref.has_noexcept() || expr_ref.has_throw());
        call_ref.nothrow.set(
            (expr_ref.has_noexcept()
                && match expr_ref.noexcept_operand.get() {
                    None => true,
                    Some(operand) => self.explicit_value(operand, scope, false)?,
                })
                || (expr_ref.has_throw() && expr_ref.throw_types.is_empty()),
        );
        if expr_ref.has_throw() {
            self.record_throw_specification(call, Some(suffix), scope)?;
        }
        let mut attribute = expr_ref.attributes.get();
        while let Some(attr) = attribute {
            let attr_ref = attr.get();
            if attr_ref.kind == AttributeKind::NoInline {
                call_ref.no_inline.set(true);
            }
            if attr_ref.kind == AttributeKind::Cold {
                call_ref.cold.set(true);
            }
            if attr_ref.kind == AttributeKind::Used {
                call_ref.used().set(true);
            }
            if attr_ref.kind == AttributeKind::ReturnsNonNull {
                call_ref.returns_nonnull.set(true);
            }
            if attr_ref.kind == AttributeKind::Malloc {
                call_ref.noalias_result.set(true);
            }
            let effect = if attr_ref.kind == AttributeKind::Const {
                FunctionEffect::ReadNone
            } else if attr_ref.kind == AttributeKind::Pure {
                FunctionEffect::ReadOnly
            } else {
                FunctionEffect::Default
            };
            if effect.0 > call_ref.effects.get().0 {
                call_ref.effects.set(effect);
            }
            attribute = attr_ref.next.get();
        }
        if self.semantic()
            && let Some(parameters) = expr_ref.parameters.get()
        {
            let saved_defaults = self.default_argument_scope_.get();
            self.default_argument_scope_.set(Some(scope.as_ref()));
            self.record_default_arguments(call, parameters.get(), scope)?;
            self.default_argument_scope_.set(saved_defaults);
        }
        let binding = self.new_binding_node(
            BindingKind::Function,
            call_ref.base.name.borrow(),
            Some(call.upcast()),
            Some(ty),
        )?;
        binding.set_same_link(|b| &b.declared_in, Some(closure_scope_node));
        binding.as_ref().access.set(Access::Public);
        self.names_.declare(closure_scope, binding)?;
        Ok(Some(call))
    }

    #[inline(never)]
    pub(super) fn number_closure(
        &self,
        closure: ArenaNode<'a, ClassEntity>,
        facts: ArenaNode<'a, ClosureFacts>,
    ) -> Result<(), AnalyzerFailure> {
        let Some((body_function, closure_context, default_argument)) =
            self.with_body_ref(|body| (body.function, body.closure_context, body.default_argument))
        else {
            return Ok(());
        };
        let closure_ref = closure.as_ref();
        let closure_ptr = ptr::from_ref(closure_ref);
        let closure_call = self.graph_.closure_call(closure_ptr).must();
        let call = closure_call.base.r#type.get().must().canonical_type();
        let owner = closure_ref.base.owner.get().must();
        let owner_class = (owner.kind == ScopeKind::Class)
            .then(|| owner.entity.get_as::<ClassEntity>())
            .flatten();
        let member_specification =
            body_function.is_none() && self.initializing_.get().is_none() && owner_class.is_some();
        let mut key = SmallList::<&'a Type, 8>::new();
        if member_specification && owner_class.must().templ.is_null() {
            key.push(owner.entity.get().must().r#type.get().must())?;
        }
        let facts_ref = facts.as_ref();
        if let Some(lambda) = facts_ref.lambda.get()
            && lambda.explicit_template_parameter_count != 0
        {
            let head = head_ref(closure_call).must();
            let shape = self.template_shape(
                &head.parameter_list()[..lambda.explicit_template_parameter_count as usize],
            )?;
            key.push(shape)?;
        }
        for &param in call.param_list() {
            key.push(param)?;
        }
        let signature = self.types_.pack(key.as_slice())?;
        let void = self.types_.fundamental_ref(FundamentalType::Void).must();
        key.push(void)?;
        let variadic = self.types_.pack(key.as_slice())?;
        let member_initializer = body_function.is_none()
            && self.initializing_.get().is_some()
            && owner.kind == ScopeKind::Class
            && closure_context.is_some();
        if (member_specification || member_initializer)
            && let Some(closure_context) = closure_context
        {
            let sig = if call.variadic { variadic } else { signature };
            let probe = ClosureContextKey {
                context: closure_context.as_ptr().cast_const(),
                default_argument,
                signature: ptr::from_ref(sig).cast(),
            };
            let earlier = if let Some(old) = self.closure_context_numbers_.find(&probe) {
                self.closure_context_numbers_
                    .set(&probe, &old.wrapping_add(1))?;
                old
            } else {
                self.closure_context_numbers_.insert(&probe, &1)?;
                0
            };
            facts.set_link_graph(|f| &f.context, Some(closure_context));
            facts_ref.default_argument.set(default_argument);
            facts_ref.context_number.set(earlier.min(0xffff) as u16);
        }
        facts_ref.set_member_context(member_specification && owner_class.must().templ.is_null());
        if call.variadic {
            closure_ref
                .local_discriminator
                .set(self.local_number(ptr::from_ref(signature).cast())?);
            facts_ref
                .closure_number
                .set(self.local_number(ptr::from_ref(variadic).cast())?);
            return Ok(());
        }
        closure_ref
            .local_discriminator
            .set(self.local_number(ptr::from_ref(signature).cast())?);
        let earlier_variadic = self
            .local_numbers_
            .find(&LocalNumberKey {
                function: body_function.map_or(ptr::null(), ptr::from_ref),
                key: ptr::from_ref(variadic).cast(),
            })
            .unwrap_or(0);
        let disc = closure_ref.local_discriminator.get() as u32;
        facts_ref.closure_number.set(if disc > earlier_variadic {
            disc.wrapping_sub(earlier_variadic) as u16
        } else {
            0
        });
        Ok(())
    }

    pub(super) fn scan_capture(
        &self,
        binding: &'a Binding,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(frame_id) = self.capture_scan_.get() else {
            return Ok(());
        };
        let Some(entity) = binding.entity.handle() else {
            return Ok(());
        };
        let (lambda, closure_scope) = self
            .lambda_frame_ref(frame_id, |frame| {
                (frame.expr.must(), frame.closure.must().as_ref().scope.get())
            })
            .must();
        if !lambda.has_default() || entity.owner.is_null() {
            return Ok(());
        }
        let member = entity
            .downcast::<VariableEntity>()
            .is_some_and(|variable| variable.member.get())
            || entity
                .downcast::<FunctionEntity>()
                .is_some_and(|function| function.member.get() && !function.is_static.get());
        if member {
            if self
                .body_enclosing_field(|body| &body.this_type)
                .flatten()
                .is_some()
            {
                self.lambda_frame_mut(frame_id, |frame| frame.this_captured = true);
            }
            return Ok(());
        }
        let automatic = binding.kind == BindingKind::Parameter
            || (binding.kind == BindingKind::Variable
                && entity.downcast::<VariableEntity>().is_some_and(|variable| {
                    !variable.is_static.get()
                        && !variable.is_extern.get()
                        && !variable.is_thread_local().get()
                        && matches!(
                            entity.owner.get().must().kind,
                            ScopeKind::Block | ScopeKind::Function
                        )
                }));
        if !automatic || Self::encloses(closure_scope, entity.owner.get()) {
            return Ok(());
        }
        self.add_capture(
            frame_id,
            entity,
            false,
            lambda.capture_default == TokenKind::OP_ASS,
            location,
        )
    }
}

// An initialized capture is a single synchronous demand within the existing
// lambda frame. Only the analyzer's guarded capture walk can create a phase.
pub(super) struct InitializedCapture<'input, 'unit> {
    analyzer: &'input Analyzer<'unit>,
    frame: NonZeroU32,
    capture: &'unit LambdaCapture,
    outer: ArenaNode<'unit, Scope>,
    inner: ArenaNode<'unit, Scope>,
    initializer: RefNode<'unit, Initializer>,
}

pub(super) struct CaptureDeduction<'phase, 'input, 'unit> {
    phase: &'phase InitializedCapture<'input, 'unit>,
    saved_deduced: Option<&'unit Type>,
    specifiers: Specifiers<'unit>,
    declared: &'unit Type,
}

pub(super) struct InitializedVariable<'phase, 'input, 'unit> {
    phase: &'phase InitializedCapture<'input, 'unit>,
    variable: ArenaNode<'unit, VariableEntity>,
    ty: &'unit Type,
}

impl<'input, 'unit> InitializedCapture<'input, 'unit> {
    pub(super) fn analyzer(&self) -> &'input Analyzer<'unit> {
        self.analyzer
    }

    pub(super) fn capture(&self) -> &'unit LambdaCapture {
        self.capture
    }

    pub(super) fn initializer(&self) -> RefNode<'unit, Initializer> {
        self.initializer
    }

    pub(super) fn begin_deduction(
        &self,
    ) -> Result<CaptureDeduction<'_, 'input, 'unit>, AnalyzerFailure> {
        let analyzer = self.analyzer;
        let saved_deduced = analyzer.auto_deduced_.get();
        analyzer.auto_deduced_.set(None);
        let auto = analyzer.auto_placeholder_ref().must();
        let mut specifiers = Specifiers::zeroed();
        specifiers.r#type = Some(auto);
        specifiers.auto_type = true;
        let declared = if self.capture.by_reference {
            analyzer.types_.reference(auto, false)?
        } else {
            auto
        };
        Ok(CaptureDeduction {
            phase: self,
            saved_deduced,
            specifiers,
            declared,
        })
    }
}

impl<'phase, 'input, 'unit> CaptureDeduction<'phase, 'input, 'unit> {
    pub(super) fn initialize(
        self,
        direct: bool,
    ) -> Result<InitializedVariable<'phase, 'input, 'unit>, AnalyzerFailure> {
        let phase = self.phase;
        let analyzer = phase.analyzer;
        let initializer = phase.initializer;
        let location = initializer.location;
        let clause = direct
            .then(|| super::lambda_initializers_cpp::direct_capture_clause(initializer.get()));
        let ty = analyzer
            .deduced_capture_type(
                &self.specifiers,
                self.declared,
                initializer,
                clause,
                phase.outer,
                location,
            )?
            .must();
        analyzer.auto_deduced_.set(self.saved_deduced);
        let variable = analyzer.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            phase.capture.name.get(),
            Some(phase.inner),
            Some(ty),
        )?;
        let variable_ref = variable.as_ref();
        variable_ref.defined.set(true);
        variable_ref.init_capture().set(true);
        variable.set_link_ref_node(|v| &v.member_initializer, Some(initializer));
        if analyzer.semantic() {
            analyzer.initialize_variable(variable, ty, initializer.get(), phase.outer, location)?;
        } else {
            analyzer.initializer_names(initializer, phase.outer, ClassOfRef(ty).is_some())?;
        }
        Ok(InitializedVariable {
            phase,
            variable,
            ty,
        })
    }
}

impl InitializedVariable<'_, '_, '_> {
    pub(super) fn finish(self, throwing: u32) -> Result<(), AnalyzerFailure> {
        let phase = self.phase;
        let analyzer = phase.analyzer;
        let capture = phase.capture;
        let initializer = phase.initializer;
        let expression =
            super::lambda_initializers_cpp::capture_throwing_expression(initializer.get());
        let variable = self.variable;
        variable.as_ref().throwing_initializer().set(
            analyzer.potentially_throwing_.get() != throwing
                || match expression {
                    Some(expression) => analyzer.may_throw(expression, 0)?,
                    None => false,
                },
        );
        let entity_handle = variable.as_graph_ref().upcast();
        let binding = analyzer.new_binding_node(
            BindingKind::Variable,
            capture.name.get(),
            Some(variable.upcast()),
            Some(self.ty),
        )?;
        analyzer.declare_in(phase.inner, binding)?;
        analyzer.add_capture(
            phase.frame,
            entity_handle,
            true,
            !capture.by_reference,
            initializer.location,
        )
    }
}
