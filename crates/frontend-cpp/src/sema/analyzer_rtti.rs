#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_rtti.cpp.
//! RTTI typing, ordered deferred-use replay and dynamic-cast facts.
use super::analyzer_h::{
    Analyzer, AnalyzerFailure, DeferredUse, DeferredUseKind, Message, NameTypeUse,
};
use super::ast_expressions_h::{CastExpr, Expr, ExprKind, IdExpr, ParenExpr, TypeTraitExpr};
use super::ast_names_h::NameComponentKind;
use super::conversions_h::{ClassOfRef, ConversionRules, IsVoid};
use super::entity_records_h::{ClassEntity, NamespaceEntity, VariableEntity};
use super::expression_facts_h::{
    ExprFacts, ValueCategory, kBoundMember, kDependentUse, kDynamicType, kOverloadSet,
    kReferenceCast, kRuntimeCheck, kTypeIdentity, kValueDependentUse,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::lookup_h::{LookupFilter, LookupResult};
use super::semantic_graph_h::{BindingKind, Scope};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::token_kind_h::TokenKind;
use super::type_table_h::TypeTable;
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use std::ffi::CStr;
use std::ptr;

impl<'a> Analyzer<'a> {
    pub(super) fn defer_use(&self, use_: DeferredUse<'a>) -> Result<(), BadAlloc> {
        self.deferred_uses_.push(use_)
    }

    pub(super) fn demand_variable(
        &self,
        variable: GraphRef<'a, VariableEntity>,
    ) -> Result<(), BadAlloc> {
        if self.unevaluated_.get() != 0 {
            if self.deferring() {
                crate::compat::cpp_try!(Self::defer_use(
                    self,
                    DeferredUse {
                        kind: DeferredUseKind::Variable,
                        call: false,
                        expr: None,
                        facts: None,
                        entity: Some(variable.upcast()),
                        function: None,
                        function_node: None,
                        scope: None,
                        message: None,
                        location: 0,
                    },
                ));
            }
            return Ok(());
        }
        let record = variable.get();
        let Some(templ) = record.templ.get() else {
            return Ok(());
        };
        if templ.pattern.get().is_none() || templ.demanded.get() {
            return Ok(());
        }
        templ.demanded.set(true);
        self.demanded_variables_.push(record)
    }
}

fn IsTypeid(mut expr: Node<'_, Expr>) -> bool {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr.downcast::<TypeTraitExpr>()
        .is_some_and(|trait_expr| trait_expr.keyword == TokenKind::KW_TYPEID)
}

fn Unqualified<'a>(types: &TypeTable<'a>, ty: &'a Type) -> Result<&'a Type, BadAlloc> {
    if ty.kind != TypeKind::Array {
        return Ok(ty.unqualified_type());
    }
    let original = ty.element_type().must();
    let element = crate::compat::cpp_try!(Unqualified(types, original));
    if ptr::eq(element, original) {
        Ok(ty)
    } else {
        types.array(element, ty.bound, ty.owner.borrow())
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn type_identity(
        &self,
        expr: Node<'a, Expr>,
        op: TokenKind,
        operands: &[Option<Node<'a, Expr>>],
        selected: Option<&'a FunctionEntity>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if self.host_objects_.get() || (op != TokenKind::OP_EQ && op != TokenKind::OP_NE) {
            return Ok(None);
        }
        if operands.len() != 2 {
            return Ok(None);
        }
        let (Some(left), Some(right)) = (operands[0], operands[1]) else {
            return Ok(None);
        };
        let Some(type_info) = self.type_info_.get() else {
            return Ok(None);
        };
        if !IsTypeid(left) || !IsTypeid(right) {
            return Ok(None);
        }
        let Some(selected) = selected else {
            return Ok(None);
        };
        if !selected.member.get() {
            return Ok(None);
        }
        let Some(owner) = selected.base.owner.get() else {
            return Ok(None);
        };
        if owner.entity.ptr().cast_const() != ptr::from_ref(&type_info.base) {
            return Ok(None);
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr,
            self.types_.fundamental_ref(FundamentalType::Bool),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kTypeIdentity);
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn type_info_class(
        &self,
        location: u32,
    ) -> Result<&'a ClassEntity, AnalyzerFailure> {
        if let Some(cls) = self.type_info_.get() {
            return Ok(cls);
        }
        let space = crate::compat::cpp_try!(self.names_.qualified(
            self.graph_.global_ref().must(),
            self.std_key_.get().must(),
            LookupFilter::Namespace,
        ));
        let found = if let Some(binding) = space.binding
            && let Some(namespace) = binding.as_ref().entity.get_as::<NamespaceEntity>()
        {
            let scope = namespace.scope.get().must();
            let key = crate::compat::cpp_try!(self.identifiers_.intern_bytes(b"type_info"));
            crate::compat::cpp_try!(self.names_.qualified(scope, key, LookupFilter::Elaborated))
        } else {
            LookupResult::default()
        };
        let cls = found
            .binding
            .filter(|binding| !found.ambiguous && binding.kind == BindingKind::Type)
            .and_then(|binding| binding.as_ref().r#type.get())
            .and_then(ClassOfRef);
        let Some(cls) = cls else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"typeid without a declaration of std::type_info (5.2.8p6)"),
            ));
        };
        self.type_info_.set(Some(cls));
        Ok(cls)
    }

    #[inline(never)]
    pub(super) fn typeid_expression(
        &self,
        expr: Node<'a, TypeTraitExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let type_info = crate::compat::cpp_try!(self.type_info_class(expr_ref.base_.location));
        let mut dynamic = false;
        let queried = if let Some(written) = expr_ref.r#type.get() {
            let Some(mut queried) = crate::compat::cpp_try!(self.type_id(written.get(), scope))
            else {
                return Ok(None);
            };
            if queried.is_reference() {
                queried = queried.element_type().must();
            }
            let cls = ClassOfRef(queried);
            if cls.is_some() && !crate::compat::cpp_try!(self.require_complete(cls)) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"typeid of an incomplete class type"),
                    true,
                ));
                return Ok(None);
            }
            Some(queried)
        } else {
            crate::compat::cpp_try!(self.typeid_operand(
                expr_ref.operand.get().must(),
                scope,
                &mut dynamic,
            ))
        };
        let Some(queried) = queried else {
            return Ok(None);
        };
        let ty = crate::compat::cpp_try!(
            self.types_
                .qualified(type_info.base.r#type.get().must(), kConst,)
        );
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::LValue,
        ));
        let target = crate::compat::cpp_try!(Unqualified(self.types_, queried));
        facts.set_tagged_p2(|f| &f.data, Some(target));
        if dynamic {
            facts.or_flags(kDynamicType);
        }
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn typeid_operand(
        &self,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        dynamic: &mut bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let first = self.deferred_uses_.len();
        let saved = self.deferring_.get();
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        self.deferring_.set(self.unevaluated_.get());
        let mut named: Option<&'a Type> = None;
        let mut facts: Option<&'a ExprFacts> = None;
        // The kind is tested exactly, as the C++ does: a concept-id (kind
        // Concept) shares IdExpr's record and is no name to classify.
        let name = if operand.kind == ExprKind::Id {
            operand
                .downcast::<IdExpr>()
                .and_then(|identifier| identifier.get().name.get())
        } else {
            None
        };
        let mut classified = name.is_some_and(|name| {
            let name = name.get();
            name.qualified() && {
                let last = name.last_component();
                last.kind == NameComponentKind::Identifier && !last.has_arguments
            }
        });
        if classified {
            let name_node = name.must();
            let name_ref = name_node.get();
            let uses = self.names_.dependent_uses();
            let values = self.names_.value_parameter_uses();
            let found =
                crate::compat::cpp_try!(self.lookup_name(name_ref, scope, LookupFilter::Ordinary,));
            if !self.failed() {
                if !name_ref.dependent_qualifier.get()
                    && found.binding.is_some_and(|binding| {
                        binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias
                    })
                {
                    named = crate::compat::cpp_try!(self.named_type(
                        name_ref,
                        scope,
                        NameTypeUse::Type,
                    ));
                } else if Self::variable_template_of(found.binding.map(|binding| binding.as_ref()))
                    .is_some()
                {
                    classified = false;
                } else {
                    facts = crate::compat::cpp_try!(self.binding_expression(
                        operand,
                        Some(name_node),
                        found,
                        Some(scope),
                    ));
                    if let Some(found_facts) = facts {
                        if self.names_.dependent_uses() != uses {
                            found_facts.or_flags(kDependentUse);
                            self.names_.note_value_parameter_use();
                        }
                        if self.names_.value_parameter_uses() != values {
                            found_facts.or_flags(kValueDependentUse);
                        }
                    }
                }
            }
        }
        if !classified {
            facts = crate::compat::cpp_try!(self.typed(Some(operand), scope));
        }
        self.deferring_.set(saved);
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(1));
        if let Some(ty) = named
            && ty.is_reference()
        {
            named = ty.element_type();
        }
        let queried = named.or_else(|| facts.and_then(|facts| facts.r#type.get()));
        let cls = queried.and_then(ClassOfRef);
        if cls.is_some() && !crate::compat::cpp_try!(self.require_complete(cls)) {
            self.deferred_uses_.truncate(first);
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                operand.location,
                Message::new(c"typeid of an incomplete class type"),
                true,
            ));
            return Ok(None);
        }
        *dynamic = named.is_none()
            && cls.is_some_and(|cls| {
                facts.must().category() != ValueCategory::PRValue && cls.polymorphic.get()
            });
        if *dynamic {
            crate::compat::cpp_try!(self.replay_uses(first));
        }
        self.deferred_uses_.truncate(first);
        if named.is_some() || facts.is_none() {
            return Ok(named);
        }
        let mut facts = facts.must();
        if crate::compat::cpp_try!(self.resolve_lone_function(operand)) {
            facts = Self::facts_of_ref(operand.get()).must();
        }
        let static_member = facts.flags() & kOverloadSet == 0
            && facts
                .entity
                .get_as::<FunctionEntity>()
                .is_some_and(|function| function.is_static.get());
        if facts.flags() & kOverloadSet != 0
            || (facts.flags() & kBoundMember != 0 && !static_member)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                operand.location,
                Message::new(c"typeid of a function name that is not an object"),
                false,
            ));
            return Ok(None);
        }
        Ok(facts.r#type.get())
    }

    pub(super) fn replay_uses(&self, first: usize) -> Result<(), AnalyzerFailure> {
        let count = self.deferred_uses_.len();
        let mut i = first;
        while i < count {
            let use_ = self.deferred_uses_.at(i);
            match use_.kind {
                DeferredUseKind::Function => {
                    if let Some(node) = use_.function_node {
                        crate::compat::cpp_try!(self.odr_use_node(node, use_.call, use_.expr));
                    } else {
                        crate::compat::cpp_try!(self.odr_use_ref(
                            use_.function.must(),
                            use_.call,
                            use_.expr,
                        ));
                    }
                }
                DeferredUseKind::Local => {
                    crate::compat::cpp_try!(self.local_name(
                        use_.expr,
                        use_.facts,
                        use_.entity,
                        use_.scope,
                    ));
                    crate::compat::cpp_try!(self.potential_use(use_.expr.must(), None, false,));
                }
                DeferredUseKind::This => {
                    crate::compat::cpp_try!(self.capture_this(use_.location))
                }
                DeferredUseKind::Variable => {
                    crate::compat::cpp_try!(
                        self.demand_variable(use_.entity.must().cast::<VariableEntity>(),)
                    )
                }
                DeferredUseKind::Error => {
                    return Err(Self::error(self, use_.location, use_.message.must()));
                }
            }
            i = i.wrapping_add(1);
        }
        Ok(())
    }

    pub(super) fn evaluated_error(
        &self,
        location: u32,
        message: &'static CStr,
    ) -> Result<(), AnalyzerFailure> {
        let message = Message::new(message);
        if self.unevaluated_.get() == 0 {
            return Err(Self::error(self, location, message));
        }
        if self.deferring() {
            crate::compat::cpp_try!(Self::defer_use(
                self,
                DeferredUse {
                    kind: DeferredUseKind::Error,
                    call: false,
                    expr: None,
                    facts: None,
                    entity: None,
                    function: None,
                    function_node: None,
                    scope: None,
                    message: Some(message),
                    location,
                },
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn dynamic_cast_expression(
        &self,
        expr: Node<'a, CastExpr>,
        target: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let Some(source) = crate::compat::cpp_try!(self.typed(expr_ref.operand.get(), scope))
        else {
            return Ok(None);
        };
        let pointer = target.kind == TypeKind::Pointer;
        let to = if pointer || target.is_reference() {
            target.element_type()
        } else {
            None
        };
        let goal = to.and_then(ClassOfRef);
        let mut from: Option<&'a Type> = None;
        if pointer {
            let value = crate::compat::cpp_try!(self.decayed(source));
            from = if value.kind == TypeKind::Pointer {
                value.element_type()
            } else {
                None
            };
        } else if target.is_reference() {
            from = source.r#type.get();
        }
        let origin = from.and_then(ClassOfRef);
        if (goal.is_some() && !crate::compat::cpp_try!(self.require_complete(goal)))
            || (origin.is_some() && !crate::compat::cpp_try!(self.require_complete(origin)))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"a dynamic_cast to or from an incomplete class"),
                true,
            ));
            return Ok(None);
        }
        if pointer && to.is_some_and(IsVoid) {
            if !origin.is_some_and(|origin| origin.polymorphic.get()) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"a dynamic_cast to void* of no pointer to a polymorphic class",),
                    false,
                ));
                return Ok(None);
            }
            let fp = crate::compat::cpp_try!(self.types_.pointer(from.must()));
            if ConversionRules::<AnalyzerFailure>::casts_away_constness(
                fp,
                target.unqualified_type(),
            ) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"a dynamic_cast casting away constness"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(self.decayed(source));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(target.unqualified_type()),
                ValueCategory::PRValue,
            ));
            facts.or_flags(kRuntimeCheck);
            return Ok(Some(facts.as_ref()));
        }
        if goal.is_none()
            || origin.is_none()
            || ptr::eq(origin.must(), goal.must())
            || crate::compat::cpp_try!(self.conversions().is_base_of(goal, origin))
        {
            let mut pretyped = self.pretyped_.get();
            pretyped[0] = expr_ref.operand.get();
            self.pretyped_.set(pretyped);
            let facts = crate::compat::cpp_try!(self.explicit_conversion(
                expr.upcast(),
                Some(target),
                expr_ref.operand.get(),
                expr_ref.cast,
                Some(scope),
            ));
            let mut pretyped = self.pretyped_.get();
            pretyped[0] = None;
            self.pretyped_.set(pretyped);
            if facts.is_some() && (origin.is_none() || goal.is_none()) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(
                        c"a dynamic_cast not to or from a pointer or reference to a class",
                    ),
                    false,
                ));
                return Ok(None);
            }
            return Ok(facts);
        }
        if !origin.must().polymorphic.get() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"a dynamic_cast of an operand of no polymorphic class"),
                false,
            ));
            return Ok(None);
        }
        let fp = crate::compat::cpp_try!(self.types_.pointer(from.must()));
        let tp = crate::compat::cpp_try!(self.types_.pointer(to.must()));
        if ConversionRules::<AnalyzerFailure>::casts_away_constness(fp, tp) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"a dynamic_cast casting away constness"),
                false,
            ));
            return Ok(None);
        }
        if !pointer
            && target.kind == TypeKind::LValueReference
            && source.category() != ValueCategory::LValue
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"a dynamic_cast of an rvalue to an lvalue reference"),
                false,
            ));
            return Ok(None);
        }
        if pointer {
            crate::compat::cpp_try!(self.decayed(source));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(target.unqualified_type()),
                ValueCategory::PRValue,
            ));
            facts.or_flags(kRuntimeCheck);
            return Ok(Some(facts.as_ref()));
        }
        let category = if target.kind == TypeKind::LValueReference {
            ValueCategory::LValue
        } else {
            ValueCategory::XValue
        };
        let facts = crate::compat::cpp_try!(self.new_facts_node(expr.upcast(), to, category));
        facts.or_flags(kRuntimeCheck | kReferenceCast);
        facts.set_tagged_p2(|f| &f.data, Some(target));
        Ok(Some(facts.as_ref()))
    }
}
