//! Translation of dev/src/sema/analyzer_bodies.cpp.
//! Function/statement bodies and expression-name traversal.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, CFunctionConstraint, Message};
use super::entity_records_h::{
    C_REGISTER_STORAGE, ClassEntity, Entity, EntityKind, VariableEntity,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::lookup_h::{LookupFilter, LookupResult};
use super::preprocessor_h::SourcePositions;
use super::pretty_function_cpp::{PredefinedFunctionName, PrettyFunctionName};
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::kConst;
use crate::ast_names_h::ListLink;
use crate::compat::arena_h::ArenaNode;
use crate::compat::byte_string::ByteString;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, DraftView, Node, RefNode};
use crate::compat::zeroed::Zeroed;
use std::ffi::CStr;

const kConstexprTryExtension: &CStr = c"a try-block in a constexpr function requires C++20";

#[cold]
#[inline(never)]
fn AllowConstexprTry(
    positions: Option<&dyn SourcePositions>,
    relaxed_constexpr: bool,
    location: u32,
) -> Result<bool, AnalyzerFailure> {
    if relaxed_constexpr && let Some(positions) = positions {
        return Ok(positions.allow_cxx_extension(location, 20, kConstexprTryExtension, true)?);
    }
    Ok(false)
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn expression(
        &self,
        expr: Option<Node<'a, super::ast_expressions_h::Expr>>,
        scope: ArenaNode<'a, Scope>,
        expanded: bool,
    ) -> Result<(), AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(());
        };
        let scope_ref = scope.as_ref();
        if self.semantic()
            && self.template_depth_.get() == 0
            && self.body_field(|b| &b.pattern) == Some(false)
        {
            let facts = crate::compat::cpp_try!(self.typed_value(Some(expr), scope));
            crate::compat::cpp_try!(self.potential_use(expr, None, true));
            crate::compat::cpp_try!(self.check_temporary_destruction(facts, expr.location));
            return Ok(());
        }
        if !expanded
            && self.template_depth_.get() != 0
            && self.semantic()
            && Scope::has_parameter_packs(scope_ref)
            && self
                .expression_packs(Some(expr), scope_ref, None, None)?
                .is_some()
        {
            return Err(Self::error(
                self,
                expr.location,
                Message::new(c"an expression names an unexpanded parameter pack"),
            ));
        }
        self.expression_walk(Some(expr), scope, false)
    }

    #[inline(never)]
    pub(super) fn unqualified(
        &self,
        scope: ArenaNode<'a, Scope>,
        name: &'a Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let name_nn = Some(ptr::NonNull::from(name));
        if self.assign_key_.get().map(ptr::NonNull::from) == name_nn {
            let mut found = Some(scope_ref);
            while let Some(cur) = found
                && cur.kind != ScopeKind::Class
            {
                found = cur.parent.get();
            }
            if let Some(found) = found {
                crate::compat::cpp_try!(self.implicit_members_for(found, Some(name)));
            }
        }
        let mut result = crate::compat::cpp_try!(self.names_.unqualified(scope_ref, name, filter));
        if !self.deduction_default_context_.is_empty() {
            result = self.deduction_default_lookup(scope_ref, name, filter, result)?;
        }
        let predefined = self.func_.get().map(ptr::NonNull::from) == name_nn
            || self.function_name_.get().map(ptr::NonNull::from) == name_nn
            || self.pretty_function_.get().map(ptr::NonNull::from) == name_nn;
        if !result.found() && filter == LookupFilter::Ordinary && !predefined {
            return self.builtin_lookup(name, result);
        }
        if !predefined || filter != LookupFilter::Ordinary {
            return Ok(result);
        }
        let mut function = Some(scope);
        while let Some(cur) = function
            && (cur.kind != ScopeKind::Function || cur.entity.is_null())
        {
            function = cur.get_same_link(|s| &s.parent);
        }
        if let Some(binding) = result.binding
            && let Some(entity) = binding.entity.get()
        {
            let same_function = function
                .is_some_and(|f| entity.owner.get().is_some_and(|o| ptr::eq(o, f.as_ref())));
            let predefined_var = binding
                .entity
                .get_as::<VariableEntity>()
                .is_some_and(|v| v.is_predefined_name());
            if !predefined_var || same_function {
                return Ok(result);
            }
        } else if result.binding.is_some() {
            return Ok(result);
        }
        let Some(function) = function else {
            return Ok(result);
        };
        let Some(owner) = function.as_ref().entity.get_as::<FunctionEntity>() else {
            return Ok(result);
        };
        let is_pretty = self.pretty_function_.get().map(ptr::NonNull::from) == name_nn;
        let pending = is_pretty && self.template_depth_.get() != 0;
        let text = if pending {
            ByteString::new()
        } else if is_pretty {
            crate::compat::cpp_try!(PrettyFunctionName(owner, self.graph_, false))
        } else {
            crate::compat::cpp_try!(PredefinedFunctionName(owner))
        };
        let length = text.len();
        let char_ty = self.types_.fundamental_ref(FundamentalType::Char).must();
        let element = crate::compat::cpp_try!(self.types_.qualified(char_ty, kConst));
        let ty = crate::compat::cpp_try!(self.types_.array(
            element,
            if pending {
                0
            } else {
                (length as u64).wrapping_add(1)
            },
            None,
        ));
        let label = if pending {
            None
        } else {
            Some(crate::compat::cpp_try!(
                self.copy_label_bytes(text.as_bytes())
            ))
        };
        let variable = crate::compat::cpp_try!(super::entity_records_h::alloc_predefined_name_in(
            self.arena_,
            label
        ));
        variable.set_identity_link(|v| &v.base.name, Some(name));
        variable.set_same_link(|v| &v.base.owner, Some(function));
        variable.set_link_ref(|v| &v.base.r#type, Some(ty));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .entities
                .set(self.graph_.entities.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .entities
                .update(|mut counter| *counter.pre_increment());
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Variable,
            Some(name),
            Some(variable.upcast()),
            Some(ty),
        ));
        Binding::set_dependent(binding.as_ref(), pending);
        Binding::set_hidden(binding.as_ref(), true);
        crate::compat::cpp_try!(Self::declare_in(self, function, binding));
        Ok(crate::compat::cpp_try!(
            self.names_.unqualified(scope_ref, name, filter)
        ))
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn expression_walk(
        &self,
        expr: Option<Node<'a, super::ast_expressions_h::Expr>>,
        scope: ArenaNode<'a, Scope>,
        unevaluated: bool,
    ) -> Result<(), AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(());
        };
        if self.template_depth_.get() != 0 && self.semantic() {
            crate::compat::cpp_try!(self.validate_fixed_expression(Some(expr), scope));
        }
        let base = self.expression_work_.len();
        crate::compat::cpp_try!(
            self.expression_work_
                .push(super::declaration_records_h::PendingExpr { expr, unevaluated })
        );
        while self.expression_work_.len() > base {
            let pending = self.expression_work_.last().unwrap();
            self.expression_work_.pop();
            crate::compat::cpp_try!(self.expression_names(
                pending.expr,
                scope,
                pending.unevaluated,
            ));
        }
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn initializer_names(
        &self,
        initializer: RefNode<'a, super::ast_types_h::Initializer>,
        scope: ArenaNode<'a, Scope>,
        constructs_class: bool,
    ) -> Result<(), AnalyzerFailure> {
        use super::ast_types_h::InitializerKind;
        let saved = self.suppress_implicit_.get();
        self.suppress_implicit_
            .set(self.suppress_implicit_.get() || constructs_class);
        let init_ref = initializer.get();
        match init_ref.kind {
            InitializerKind::Assign | InitializerKind::Braced => {
                crate::compat::cpp_try!(self.expression(init_ref.expression.get(), scope, false,))
            }
            InitializerKind::Parenthesized => {
                for arg in init_ref.arguments.iter() {
                    crate::compat::cpp_try!(self.expression(arg.get(), scope, false));
                }
            }
            _ => {}
        }
        self.suppress_implicit_.set(saved);
        Ok(())
    }
}

use super::ast_expressions_h::*;
use super::ast_names_h::{Name, NameComponent, NameComponentKind};
use super::ast_types_h::{
    DeclSpecKind, DeclSpecifier, Declarator, DeclaratorSuffixKind, InitializerKind,
};
use super::conversions_h::IsArithmetic;
use super::declaration_records_h::{PendingExpr, Specifiers};
use super::gnu_builtins_h::GnuTrait;
use super::semantic_graph_h::Binding;
use super::semantic_types_h::{Type, TypeKind};
use super::template_records_h::{IsDependentMember, TemplateRole, TypeList};
use super::token_kind_h::TokenKind;
use std::ptr;

fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn PlainLiteral(literal: Node<'_, LiteralExpr>) -> Result<bool, AnalyzerFailure> {
    let spelling = &literal.get().spelling;
    let bytes = spelling.bytes();
    let mut parts = super::text_literal_h::TextLiteralParts {
        prefix: super::text_literal_h::EncodingPrefix::None,
        raw: false,
        quote: 0,
        body_begin: 0,
        body_end: 0,
        suffix_begin: 0,
    };
    if super::text_literal_cpp::SplitTextLiteral(bytes, spelling.length(), &mut parts) {
        return Ok(parts.suffix_begin == spelling.length());
    }
    let kind = crate::compat::cpp_try!(super::number_literal_cpp::ClassifyNumber(
        bytes,
        spelling.length(),
        super::number_literal_h::NumberDialect::Gnu,
    ))
    .kind;
    Ok(kind == super::number_literal_h::NumberLiteralKind::Integer
        || kind == super::number_literal_h::NumberLiteralKind::Floating)
}

fn LocalType(mut ty: &Type) -> bool {
    while matches!(
        ty.kind,
        TypeKind::Pointer | TypeKind::LValueReference | TypeKind::RValueReference | TypeKind::Array
    ) {
        ty = ty.element_type().must();
    }
    ty = ty.unqualified_type();
    if ty.kind != TypeKind::Class && ty.kind != TypeKind::Enum {
        return false;
    }
    let mut scope = ty.entity.get().must().owner.get();
    while let Some(cur) = scope
        && cur.kind != ScopeKind::Namespace
    {
        if cur.kind == ScopeKind::Block || cur.kind == ScopeKind::Function {
            return true;
        }
        scope = cur.parent.get();
    }
    false
}

impl<'a> Analyzer<'a> {
    pub(super) fn check_id_expression(
        &self,
        name: RefNode<'a, Name>,
        scope: ArenaNode<'a, Scope>,
        allow_undeclared: bool,
        allow_type: bool,
        implicit_c_call: bool,
    ) -> Result<Option<&'a Binding>, AnalyzerFailure> {
        let name_ref = name.get();
        let last = name_ref.last_component();
        if last.kind != NameComponentKind::Identifier {
            return Ok(None);
        }
        let result;
        if !name_ref.qualified() && !last.has_arguments {
            result = crate::compat::cpp_try!(self.unqualified(
                scope,
                last.identifier().must(),
                LookupFilter::Ordinary,
            ));
            if result.ambiguous {
                return Err(Self::error(
                    self,
                    name_ref.location,
                    Message::new(c"ambiguous name"),
                ));
            }
            if !result.found() {
                if implicit_c_call {
                    return Ok(self
                        .implicit_c_function(name, scope)?
                        .map(ArenaNode::as_ref));
                }
                if !allow_undeclared {
                    return Err(Self::error(
                        self,
                        name_ref.location,
                        Message::new(c"undeclared name"),
                    ));
                }
                return Ok(None);
            }
        } else if !name_ref.qualified()
            && allow_undeclared
            && !crate::compat::cpp_try!(self.unqualified(
                scope,
                last.identifier().must(),
                LookupFilter::Ordinary,
            ))
            .found()
        {
            crate::compat::cpp_try!(self.template_argument_names(last, scope, None));
            return Ok(None);
        } else {
            result =
                crate::compat::cpp_try!(self.lookup_name(name_ref, scope, LookupFilter::Ordinary,));
            if self.failed() {
                return Ok(None);
            }
            let dependent = self.last_prefix_.get().dependent.is_some();
            if dependent {
                name_ref.dependent_qualifier.set(true);
            }
            if last.has_arguments
                && (dependent
                    || result
                        .binding
                        .is_some_and(|binding| binding.kind == BindingKind::Function)
                    || result
                        .binding
                        .is_some_and(|binding| IsDependentMember(binding.as_ref())))
            {
                let head = if dependent {
                    None
                } else {
                    Self::SoleTemplateHead(result.functions.map(|functions| functions.as_ref()))
                };
                crate::compat::cpp_try!(self.template_argument_names(last, scope, head));
            }
            if dependent {
                return Ok(None);
            }
        }
        let binding = result.binding.must();
        if IsDependentMember(binding.as_ref()) {
            return Ok(None);
        }
        let kind = binding.kind;
        if kind == BindingKind::Namespace || kind == BindingKind::NamespaceAlias {
            return Err(Self::error(
                self,
                name_ref.location,
                Message::new(c"namespace name used as a value"),
            ));
        }
        if (kind == BindingKind::Type || kind == BindingKind::TypeAlias) && !allow_type {
            return Err(Self::error(
                self,
                name_ref.location,
                Message::new(c"type name used as a value"),
            ));
        }
        Ok(Some(binding.as_ref()))
    }

    pub(super) fn call_names(
        &self,
        call: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        unevaluated: bool,
    ) -> Result<(), AnalyzerFailure> {
        let call_ref = call.get();
        for i in (0..call_ref.arguments.len()).rev() {
            if let Some(arg) = call_ref.arguments.get(i).and_then(|c| c.get()) {
                crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                    expr: arg,
                    unevaluated,
                }));
            }
        }
        let Some(callee_node) = call_ref.callee.node() else {
            return Ok(());
        };
        // Kind Id exactly, as the C++ tests: a concept-id (kind Concept)
        // shares IdExpr's record and is a pending expression like any other.
        let Some(callee_id) = Some(callee_node)
            .filter(|callee| callee.kind == ExprKind::Id)
            .and_then(|callee| callee.downcast::<IdExpr>())
        else {
            crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                expr: callee_node,
                unevaluated,
            }));
            return Ok(());
        };
        let name = callee_id.get().name.get().must();
        let name_ref = name.get();
        if self.deferring_reserved_.get() != 0
            && super::analyzer_calls_cpp::DeferredBuiltinName(name_ref)
            && !crate::compat::cpp_try!(self.unqualified(
                scope,
                name_ref.last_component().identifier().must(),
                LookupFilter::Ordinary,
            ))
            .found()
        {
            return Ok(());
        }
        let callee = crate::compat::cpp_try!(self.check_id_expression(
            name,
            scope,
            !call_ref.arguments.is_empty(),
            true,
            self.c_before_c99_.get(),
        ));
        if self.capture_scan_.get().is_some()
            && let Some(callee) = callee
            && !unevaluated
        {
            self.scan_capture(callee, callee_node.location)?;
        }
        if callee.is_none()
            && self.template_depth_.get() != 0
            && !name_ref.qualified()
            && name_ref.last_component().kind == NameComponentKind::Identifier
            && !call_ref.arguments.is_empty()
        {
            crate::compat::cpp_try!(self.check_unbound_callee(call, name, scope));
        }
        if let Some(callee) = callee
            && (callee.kind == BindingKind::Type || callee.kind == BindingKind::TypeAlias)
            && call_ref.arguments.is_empty()
            && !unevaluated
        {
            let ty = crate::compat::cpp_try!(self.binding_type(callee, call_ref.base_.location));
            crate::compat::cpp_try!(self.value_initialized_class(ty));
        }
        Ok(())
    }

    pub(super) fn template_argument_names(
        &self,
        component: &'a NameComponent,
        scope: ArenaNode<'a, Scope>,
        head: Option<&'a super::template_records_h::TemplateHead>,
    ) -> Result<(), AnalyzerFailure> {
        let mut arguments = TypeList::new();
        crate::compat::cpp_try!(self.template_arguments(
            component,
            scope,
            &mut arguments,
            head,
            None,
        ));
        Ok(())
    }

    pub(super) fn value_initialized_class(
        &self,
        ty: Option<&'a Type>,
    ) -> Result<(), AnalyzerFailure> {
        let Some(ty) = ty else {
            return Ok(());
        };
        if self.suppress_implicit_.get() || self.template_depth_.get() != 0 {
            return Ok(());
        }
        let ty = ty.unqualified_type();
        if ty.kind == TypeKind::Class
            && let Some(cls) = ty
                .entity
                .handle()
                .and_then(GraphRef::downcast::<ClassEntity>)
        {
            let cls_ref = cls.get();
            if !cls_ref.user_declared_constructor.get()
                && cls_ref.implicit_default_constructor.is_null()
                && cls_ref.complete.get()
                && !cls_ref.anonymous.get()
            {
                crate::compat::cpp_try!(
                    self.define_implicit_default_constructor(self.arena_.own_graph(cls))
                );
            }
        }
        Ok(())
    }

    pub(super) fn known_argument_type(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        depth: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if depth > 32 {
            return Ok(None);
        }
        let e = WithoutParentheses(expr);
        let fundamental = self.types_.fundamental_ref(FundamentalType::Int);
        let ty = match e.kind {
            ExprKind::Literal => {
                if crate::compat::cpp_try!(PlainLiteral(e.cast::<LiteralExpr>())) {
                    fundamental
                } else {
                    None
                }
            }
            ExprKind::KeywordLiteral => {
                if e.cast::<KeywordLiteralExpr>().get().keyword != TokenKind::KW_THIS {
                    fundamental
                } else {
                    None
                }
            }
            ExprKind::Sizeof | ExprKind::SizeofPack => fundamental,
            ExprKind::BuiltinTrait => {
                if e.cast::<BuiltinTraitExpr>().get().r#trait < GnuTrait::UnderlyingType {
                    fundamental
                } else {
                    None
                }
            }
            ExprKind::TypeTrait => {
                if e.cast::<TypeTraitExpr>().get().keyword != TokenKind::KW_TYPEID {
                    fundamental
                } else {
                    None
                }
            }
            ExprKind::Unary => {
                let unary = e.cast::<UnaryExpr>().get();
                if unary.op == TokenKind::OP_AMP || unary.op == TokenKind::OP_STAR {
                    return Ok(None);
                }
                let operand = if let Some(op) = unary.operand.get() {
                    crate::compat::cpp_try!(self.known_argument_type(
                        op,
                        scope,
                        depth.wrapping_add(1),
                    ))
                } else {
                    None
                };
                if operand.is_some_and(|ty| IsArithmetic(ty.unqualified_type())) {
                    fundamental
                } else {
                    None
                }
            }
            ExprKind::Binary => {
                let binary = e.cast::<BinaryExpr>().get();
                let left = if let Some(l) = binary.left.get() {
                    crate::compat::cpp_try!(self.known_argument_type(
                        l,
                        scope,
                        depth.wrapping_add(1),
                    ))
                } else {
                    None
                };
                let right = if left.is_some_and(|ty| IsArithmetic(ty.unqualified_type()))
                    && let Some(r) = binary.right.get()
                {
                    crate::compat::cpp_try!(self.known_argument_type(
                        r,
                        scope,
                        depth.wrapping_add(1),
                    ))
                } else {
                    None
                };
                if right.is_some_and(|ty| IsArithmetic(ty.unqualified_type())) {
                    fundamental
                } else {
                    None
                }
            }
            ExprKind::FunctionalCast => {
                let cast = e.cast::<FunctionalCastExpr>().get();
                if self.cxx17_.get()
                    && self
                        .deduction_template(cast.r#type.as_slice(), scope)?
                        .is_some()
                {
                    return Ok(None);
                }
                let mut s = Specifiers::zeroed();
                crate::compat::cpp_try!(self.specifiers(
                    cast.r#type.view(),
                    scope,
                    &mut s,
                    false,
                    false
                ));
                if let Some(ty) = s.r#type
                    && !self.dependent_type(ty)
                    && !LocalType(ty)
                {
                    Some(ty)
                } else {
                    None
                }
            }
            ExprKind::Call => {
                let Some(callee) = e.cast::<CallExpr>().get().callee.node() else {
                    return Ok(None);
                };
                // Kind Id exactly, as the C++ tests (a concept-id shares the record).
                if callee.kind != ExprKind::Id {
                    return Ok(None);
                }
                let Some(callee_id) = callee.downcast::<IdExpr>() else {
                    return Ok(None);
                };
                let name = callee_id.get().name.get().must().get();
                if name.qualified() {
                    return Ok(None);
                }
                let last = name.last_component();
                if last.kind != NameComponentKind::Identifier || last.has_arguments {
                    return Ok(None);
                }
                let r = crate::compat::cpp_try!(self.unqualified(
                    scope,
                    last.identifier().must(),
                    LookupFilter::Ordinary,
                ));
                if r.ambiguous {
                    return Ok(None);
                }
                let Some(binding) = r.binding else {
                    return Ok(None);
                };
                let binding = binding.as_ref();
                let ty = match binding.kind {
                    BindingKind::Type => binding.entity.get().must().r#type.get(),
                    BindingKind::TypeAlias => binding.r#type.get(),
                    _ => return Ok(None),
                };
                let Some(ty) = ty else {
                    return Ok(None);
                };
                if self.dependent_type(ty) || LocalType(ty) {
                    None
                } else {
                    Some(ty)
                }
            }
            ExprKind::Id => {
                let name = e.cast::<IdExpr>().get().name.get().must().get();
                if name.qualified() {
                    return Ok(None);
                }
                let last = name.last_component();
                if last.kind != NameComponentKind::Identifier || last.has_arguments {
                    return Ok(None);
                }
                let r = crate::compat::cpp_try!(self.unqualified(
                    scope,
                    last.identifier().must(),
                    LookupFilter::Ordinary,
                ));
                if r.ambiguous {
                    return Ok(None);
                }
                let Some(binding) = r.binding else {
                    return Ok(None);
                };
                let binding = binding.as_ref();
                if binding.entity.is_null() {
                    return Ok(None);
                }
                let ty = match binding.kind {
                    BindingKind::Variable | BindingKind::Enumerator => {
                        binding.entity.get().must().r#type.get()
                    }
                    BindingKind::Parameter => binding.r#type.get(),
                    _ => return Ok(None),
                };
                let Some(ty) = ty else {
                    return Ok(None);
                };
                if self.dependent_type(ty) || LocalType(ty) {
                    return Ok(None);
                }
                if ty.is_reference() {
                    ty.element_type()
                } else {
                    Some(ty)
                }
            }
            _ => None,
        };
        Ok(ty)
    }

    pub(super) fn check_unbound_callee(
        &self,
        call: Node<'a, CallExpr>,
        name: RefNode<'a, Name>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let call_ref = call.get();
        let count = call_ref.arguments.len();
        let name_ref = name.get();
        let identifier = name_ref.last_component().identifier().must();
        let spelling = identifier.spelling_bytes();
        if spelling.first() == Some(&b'_')
            && spelling
                .get(1)
                .is_some_and(|&second| second == b'_' || second.is_ascii_uppercase())
        {
            return Ok(());
        }
        if count > 8
            || crate::compat::cpp_try!(self.unqualified(scope, identifier, LookupFilter::Ordinary,))
                .found()
        {
            return Ok(());
        }
        let mut types: [Option<&'a Type>; 8] = [None; 8];
        let mut associates = false;
        for (i, slot) in types[..count as usize].iter_mut().enumerate() {
            let argument = call_ref.arguments.get(i as u32).must().get().must();
            if argument.kind == ExprKind::BracedInit {
                return Ok(());
            }
            let Some(ty) = crate::compat::cpp_try!(self.known_argument_type(argument, scope, 0))
            else {
                return Ok(());
            };
            *slot = Some(ty);
            associates = associates || !IsArithmetic(ty.unqualified_type());
        }
        if associates {
            let mut arg_types: [&'a Type; 8] = [types[0].must(); 8];
            for i in 1..count as usize {
                arg_types[i] = types[i].must();
            }
            let found = self.adl_functions_.len();
            crate::compat::cpp_try!(self.argument_dependent_types(
                &arg_types[..count as usize],
                identifier,
                false,
            ));
            let bound = self.adl_functions_.len() != found;
            self.adl_functions_.truncate(found);
            if bound {
                return Ok(());
            }
        }
        Err(Self::error(
            self,
            name_ref.location,
            Message::new(c"undeclared name"),
        ))
    }

    pub(super) fn dependent_object(
        &self,
        object: Node<'a, Expr>,
        arrow: bool,
        scope: &'a Scope,
    ) -> Result<bool, AnalyzerFailure> {
        // Kind Id exactly, as the C++ tests (a concept-id shares the record).
        if object.kind != ExprKind::Id {
            return Ok(false);
        }
        let Some(object_id) = object.downcast::<IdExpr>() else {
            return Ok(false);
        };
        let name = object_id.get().name.get().must();
        let name_ref = name.get();
        let last = name_ref.last_component();
        if name_ref.qualified() || last.has_arguments || last.kind != NameComponentKind::Identifier
        {
            return Ok(false);
        }
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            scope,
            last.identifier().must(),
            LookupFilter::Ordinary,
        ));
        let Some(binding) = found.binding else {
            return Ok(false);
        };
        let binding = binding.as_ref();
        if found.ambiguous
            || (binding.kind != BindingKind::Variable && binding.kind != BindingKind::Parameter)
        {
            return Ok(false);
        }
        let Some(mut ty) = binding.r#type.get() else {
            return Ok(false);
        };
        if ty.is_reference() {
            ty = ty.element_type().must();
        }
        if arrow {
            if ty.unqualified_type().kind != TypeKind::Pointer {
                return Ok(false);
            }
            ty = ty.unqualified_type().element_type().must();
        }
        ty = ty.unqualified_type();
        if !self.dependent_type(ty) {
            return Ok(false);
        }
        if ty.kind == TypeKind::Class {
            let cls = ty.entity.get_as::<ClassEntity>().must();
            return Ok(cls
                .templ
                .get()
                .is_none_or(|facts| facts.role.get() == TemplateRole::Specialization));
        }
        if ty.kind != TypeKind::TemplateParameter {
            return Ok(false);
        }
        let parameter = ty
            .entity
            .get_as::<super::entity_records_h::TemplateParameterEntity>()
            .must();
        if let Some(expr) = parameter.expression.node()
            && !parameter.non_type.get()
            && parameter.pending.is_null()
            && parameter.qualifier.is_null()
            && let Some(expr_scope) = parameter.expression_scope.handle()
        {
            let expr_scope = self.arena_.own_graph(expr_scope);
            let precise = self.precise_dependence_.get();
            self.precise_dependence_.set(true);
            let dependent = crate::compat::cpp_try!(self.type_dependent(Some(expr), expr_scope));
            self.precise_dependence_.set(precise);
            return Ok(dependent);
        }
        Ok(true)
    }

    pub(super) fn expression_names(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        unevaluated: bool,
    ) -> Result<(), AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        match expr.kind {
            ExprKind::Concept => {
                crate::compat::cpp_try!(self.concept_reference(expr.cast::<IdExpr>(), scope));
            }
            ExprKind::Requires => {
                crate::compat::cpp_try!(
                    self.requires_expression(expr.cast::<RequiresExpr>(), scope)
                );
            }
            ExprKind::Id => {
                let name = expr.cast::<IdExpr>().get().name.get().must();
                let binding = crate::compat::cpp_try!(self.check_id_expression(
                    name,
                    scope,
                    false,
                    unevaluated,
                    false,
                ));
                if self.capture_scan_.get().is_some()
                    && let Some(binding) = binding
                    && !unevaluated
                {
                    crate::compat::cpp_try!(self.scan_capture(binding, expr.location));
                }
            }
            ExprKind::Paren => {
                crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                    expr: expr.cast::<ParenExpr>().get().inner.get(),
                    unevaluated,
                }));
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = expr.cast::<BinaryExpr>().get();
                if let Some(right) = binary.right.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: right,
                        unevaluated,
                    }));
                }
                if let Some(left) = binary.left.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: left,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Conditional => {
                let c = expr.cast::<ConditionalExpr>().get();
                if let Some(else_expr) = c.else_expr.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: else_expr,
                        unevaluated,
                    }));
                }
                if let Some(then_expr) = c.then_expr.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: then_expr,
                        unevaluated,
                    }));
                }
                if let Some(condition) = c.condition.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: condition,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Unary | ExprKind::Postfix => {
                if let Some(operand) = expr.cast::<UnaryExpr>().get().operand.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: operand,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Call => {
                crate::compat::cpp_try!(self.call_names(
                    expr.cast::<CallExpr>(),
                    scope,
                    unevaluated,
                ));
            }
            ExprKind::FunctionalCast => {
                let cast = expr.cast::<FunctionalCastExpr>().get();
                let spec_type = if !self.cxx17_.get()
                    || self
                        .deduction_template(cast.r#type.as_slice(), scope)?
                        .is_none()
                {
                    let mut specifiers = Specifiers::zeroed();
                    self.specifiers(cast.r#type.view(), scope, &mut specifiers, false, false)?;
                    specifiers.r#type
                } else {
                    None
                };
                let empty = if let Some(braced) = cast.braced.get() {
                    braced.get().elements.is_empty()
                } else {
                    cast.arguments.is_empty()
                };
                if empty && !unevaluated {
                    crate::compat::cpp_try!(self.value_initialized_class(spec_type));
                }
                if let Some(braced) = cast.braced.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: braced.upcast(),
                        unevaluated,
                    }));
                } else {
                    for arg in cast.arguments.iter() {
                        if let Some(arg) = arg.get() {
                            crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                                expr: arg,
                                unevaluated,
                            }));
                        }
                    }
                }
            }
            ExprKind::Subscript => {
                let s = expr.cast::<SubscriptExpr>().get();
                if let Some(index) = s.index.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: index,
                        unevaluated,
                    }));
                }
                if let Some(base) = s.base.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: base,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Member => {
                let member = expr.cast::<MemberExpr>().get();
                let member_name = member.member.get().must().get();
                let last = member_name.last_component();
                if let Some(base) = member.base.node() {
                    if last.has_arguments
                        && !last.template_keyword
                        && !member_name.qualified()
                        && last.kind != NameComponentKind::Destructor
                        && crate::compat::cpp_try!(self.dependent_object(
                            base,
                            member.op == TokenKind::OP_ARROW,
                            scope_ref,
                        ))
                    {
                        return Err(Self::error(
                            self,
                            member_name.location,
                            Message::new(
                                c"a member template-id of a dependent object needs template",
                            ),
                        ));
                    }
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: base,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Cast => {
                let c = expr.cast::<CastExpr>().get();
                crate::compat::cpp_try!(self.type_id(c.r#type.get().must().get(), scope));
                if let Some(operand) = c.operand.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: operand,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Sizeof => {
                let size = expr.cast::<SizeofExpr>().get();
                if let Some(ty) = size.r#type.get() {
                    crate::compat::cpp_try!(self.type_id(ty.get(), scope));
                }
                if let Some(operand) = size.operand.get() {
                    // Kind Id exactly, as the C++ tests: a concept-id operand
                    // (kind Concept) is a pending expression.
                    if !size.parenthesized
                        && operand.kind == ExprKind::Id
                        && let Some(id) = operand.downcast::<IdExpr>()
                    {
                        crate::compat::cpp_try!(self.check_id_expression(
                            id.get().name.get().must(),
                            scope,
                            false,
                            false,
                            false,
                        ));
                    } else {
                        crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                            expr: operand,
                            unevaluated: true,
                        }));
                    }
                }
            }
            ExprKind::TypeTrait => {
                let t = expr.cast::<TypeTraitExpr>().get();
                if let Some(ty) = t.r#type.get() {
                    crate::compat::cpp_try!(self.type_id(ty.get(), scope));
                }
                if let Some(operand) = t.operand.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: operand,
                        unevaluated: true,
                    }));
                }
            }
            ExprKind::BuiltinTrait => {
                let t = expr.cast::<BuiltinTraitExpr>().get();
                for ty in t.types.iter() {
                    if let Some(ty) = ty.get() {
                        crate::compat::cpp_try!(self.type_id(ty.get(), scope));
                    }
                }
                if let Some(operand) = t.operand.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: operand,
                        unevaluated: t.r#trait == GnuTrait::TypeofOperand,
                    }));
                }
            }
            ExprKind::New => {
                crate::compat::cpp_try!(self.new_expression(
                    expr.cast::<NewExpr>(),
                    scope,
                    unevaluated,
                ));
            }
            ExprKind::Delete => {
                if let Some(operand) = expr.cast::<DeleteExpr>().get().operand.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: operand,
                        unevaluated,
                    }));
                }
            }
            ExprKind::BracedInit => {
                let list = expr.cast::<BracedInitList>().get();
                for i in (0..list.elements.len()).rev() {
                    if let Some(element) = list.elements.get(i).and_then(|c| c.get()) {
                        crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                            expr: element,
                            unevaluated,
                        }));
                    }
                }
            }
            ExprKind::PackExpansion => {
                if let Some(pattern) = expr.cast::<PackExpansionExpr>().get().pattern.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: pattern,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Fold => {
                let fold = expr.cast::<FoldExpr>().get();
                if let Some(pattern) = fold.pattern.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: pattern,
                        unevaluated,
                    }));
                }
                if let Some(init) = fold.init.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: init,
                        unevaluated,
                    }));
                }
            }
            ExprKind::SizeofPack => {
                let pack = expr.cast::<SizeofPackExpr>().get().pack.get().must();
                let found =
                    crate::compat::cpp_try!(self.unqualified(scope, pack, LookupFilter::Ordinary,));
                let b = found.binding;
                let template_pack = b.is_some_and(|b| {
                    b.entity
                        .get_as::<super::entity_records_h::TemplateParameterEntity>()
                        .is_some_and(|p| p.pack.get())
                });
                let function_pack = b.is_some_and(|b| {
                    b.kind == BindingKind::Parameter
                        && b.r#type
                            .get()
                            .is_some_and(|ty| ty.kind == TypeKind::Expansion)
                });
                let bound_pack = b.is_some_and(|b| {
                    b.r#type
                        .get()
                        .is_some_and(|ty| ty.kind == TypeKind::BoundPack)
                });
                let mut count = 0;
                // A captured argument pack is valid even while a residual
                // expansion leaves its cardinality unknown until substitution.
                if !template_pack
                    && !function_pack
                    && !bound_pack
                    && !crate::compat::cpp_try!(self.pack_size(pack, scope_ref, &mut count))
                {
                    return Err(Self::error(
                        self,
                        expr.location,
                        Message::new(c"sizeof... of a name that is no parameter pack"),
                    ));
                }
            }
            ExprKind::Coroutine => {
                if let Some(operand) = expr
                    .cast::<super::ast_expressions_h::CoroutineExpr>()
                    .get()
                    .operand
                    .get()
                {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: operand,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Throw => {
                if let Some(operand) = expr.cast::<ThrowExpr>().get().operand.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: operand,
                        unevaluated,
                    }));
                }
            }
            ExprKind::Statement => {
                crate::compat::cpp_try!(self.statement_block(expr.cast::<StatementExpr>(), scope));
            }
            ExprKind::Lambda => {
                if self.capture_scan_.get().is_some() && !unevaluated {
                    crate::compat::cpp_try!(
                        self.scan_nested_lambda(expr.cast::<LambdaExpr>(), scope)
                    );
                }
            }
            _ => {
                if self.capture_scan_.get().is_some()
                    && expr.kind == ExprKind::KeywordLiteral
                    && expr.cast::<KeywordLiteralExpr>().get().keyword == TokenKind::KW_THIS
                {
                    self.capture_scan_mut(|frame| {
                        if frame.expr.must().get().has_default() {
                            frame.this_captured = true;
                        }
                    });
                }
            }
        }
        Ok(())
    }

    pub(super) fn new_expression(
        &self,
        expr: Node<'a, NewExpr>,
        scope: ArenaNode<'a, Scope>,
        unevaluated: bool,
    ) -> Result<(), AnalyzerFailure> {
        let expr_ref = expr.get();
        if expr_ref.has_placement {
            for arg in expr_ref.placement.iter() {
                if let Some(arg) = arg.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: arg,
                        unevaluated,
                    }));
                }
            }
        }
        let orig_type = expr_ref.r#type.get().must().get();
        let mut skip_outer_array = false;
        if let Some(orig_decl) = orig_type.declarator.get() {
            let suffixes = orig_decl.get().suffixes.as_slice();
            if let Some(first) = suffixes.first()
                && first.kind == DeclaratorSuffixKind::Array
                && let Some(bound) = first.bound.get()
            {
                crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                    expr: bound,
                    unevaluated,
                }));
                skip_outer_array = true;
            }
        }
        let ty = if Self::TypeIdHoldsAuto(orig_type) {
            None
        } else if skip_outer_array {
            crate::compat::cpp_try!(self.type_id_without_outer_array(orig_type, scope))
        } else {
            crate::compat::cpp_try!(self.type_id(orig_type, scope))
        };
        let init = expr_ref.initializer.get();
        let empty = init.is_none_or(|init| {
            init.kind == InitializerKind::Parenthesized && init.arguments.is_empty()
        });
        if empty && !unevaluated && ty.is_some() {
            crate::compat::cpp_try!(self.value_initialized_class(ty));
        }
        let Some(init) = init else {
            return Ok(());
        };
        let init_ref = init.get();
        if init_ref.kind == InitializerKind::Parenthesized {
            for arg in init_ref.arguments.iter() {
                if let Some(arg) = arg.get() {
                    crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                        expr: arg,
                        unevaluated,
                    }));
                }
            }
        } else if (init_ref.kind == InitializerKind::Braced
            || init_ref.kind == InitializerKind::Assign)
            && let Some(init_expr) = init_ref.expression.get()
        {
            crate::compat::cpp_try!(self.expression_work_.push(PendingExpr {
                expr: init_expr,
                unevaluated,
            }));
        }
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn statement_expression(
        &self,
        expr: Node<'a, StatementExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a super::expression_facts_h::ExprFacts>, AnalyzerFailure> {
        let scope_node = scope.must();
        crate::compat::cpp_try!(self.statement_block(expr, scope_node));
        if self.deferred_reserved_call() {
            return Ok(None);
        }
        let last = super::ast_statements_h::StatementExprValue(expr);
        let value = last.and_then(|stmt| stmt.get().expression.get());
        let facts = value.and_then(|v| v.get().facts.get());
        let void_type = self.types_.fundamental_ref(FundamentalType::Void).must();
        let Some(value) = value else {
            return self
                .new_facts_node(
                    expr.upcast(),
                    Some(void_type),
                    super::expression_facts_h::ValueCategory::PRValue,
                )
                .map(|n| Some(n.as_ref()));
        };
        let Some(facts_type) = facts.and_then(|f| f.r#type.get()) else {
            return self
                .new_facts_node(
                    expr.upcast(),
                    Some(void_type),
                    super::expression_facts_h::ValueCategory::PRValue,
                )
                .map(|n| Some(n.as_ref()));
        };
        if super::conversions_h::IsVoid(facts_type) {
            return self
                .new_facts_node(
                    expr.upcast(),
                    Some(void_type),
                    super::expression_facts_h::ValueCategory::PRValue,
                )
                .map(|n| Some(n.as_ref()));
        }
        let mut ty = facts_type.unqualified_type();
        if ty.kind == TypeKind::Array {
            ty = crate::compat::cpp_try!(self.types_.pointer(ty.element_type().must()));
        } else if ty.kind == TypeKind::Function {
            ty = crate::compat::cpp_try!(self.types_.pointer(ty));
        }
        if ty.kind == TypeKind::Class && !self.c_source_.get() {
            let cls = ty.entity.get_as::<ClassEntity>().must();
            self.expression_scope_.set(scope);
            if !crate::compat::cpp_try!(self.same_class_source(cls, value)) {
                crate::compat::cpp_try!(self.convert_node(value, ty, false, false));
            } else {
                crate::compat::cpp_try!(self.record_copy(
                    cls,
                    (ty, value),
                    expr.get().base_.location,
                    true,
                    None,
                    true,
                ));
            }
        } else {
            crate::compat::cpp_try!(self.convert_node(value, ty, false, false));
        }
        self.new_facts_node(
            expr.upcast(),
            Some(ty),
            super::expression_facts_h::ValueCategory::PRValue,
        )
        .map(|n| Some(n.as_ref()))
    }
}

use super::analysis_records_h::{BodyContext, Candidate, PendingGoto, PendingLabel, Resolution};
use super::ast_declarations_h::FunctionBody;
use super::ast_declarations_h::{CtorInitializer, InitDeclarator};
use super::ast_statements_h::*;
use super::ast_types_h::ParameterClause;
use super::conversions_h::{ClassOfRef, ConversionRules, IsVoid, Operand};
use super::declaration_records_h::{CaseValueRange, ConstructionKind, SwitchContext};
use super::expression_facts_h::{ConversionDraft, ExprFacts, ValueCategory};
use super::function_records_h::pattern_ref;
use super::integral_arithmetic_h::{
    ConvertIntegral, IntegralKind, IntegralKindOf, IsIntegralType, Representable,
};
use super::semantic_types_h::Constant;
use crate::compat::byte_string::BorrowedCStr;

fn DeclaratorId<'a>(mut d: Option<RefNode<'a, Declarator>>) -> Option<RefNode<'a, Name>> {
    while let Some(cur) = d {
        if let Some(name) = cur.get().name.get() {
            return Some(name);
        }
        d = cur.get().nested.get();
    }
    None
}

fn IsIntegralOrEnumeration(ty: &Type) -> bool {
    IsIntegralType(ty) || ty.kind == TypeKind::Enum
}

struct SwapVec<'s, T: Copy> {
    slot: &'s crate::compat::reentrant::Slot<Vec<T>>,
    vec: Vec<T>,
}

impl<'s, T: Copy> SwapVec<'s, T> {
    #[inline(always)]
    fn take(slot: &'s crate::compat::reentrant::Slot<Vec<T>>) -> Self {
        let mut vec = Vec::new();
        slot.swap(&mut vec);
        Self { slot, vec }
    }
}

impl<T: Copy> Drop for SwapVec<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        self.slot.swap(&mut self.vec);
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn default_argument_names(
        &self,
        function: Option<ArenaNode<'a, FunctionEntity>>,
        clause: RefNode<'a, ParameterClause>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        let mut any = false;
        for param in clause.get().parameters.iter() {
            any = any
                || param
                    .get()
                    .is_some_and(|p| !p.get().default_argument.is_null());
        }
        if !any {
            return Ok(());
        }
        let function = function.must();
        if self.class_depth_.get() != 0 {
            crate::compat::cpp_try!(self.deferred_.push(
                super::declaration_records_h::DeferredBody {
                    function: Some(function),
                    r#type: Some(function.as_ref().base.r#type.get().must().canonical_type(),),
                    parameters: Some(clause),
                    body: None,
                    print: None,
                    parent: scope,
                    member: None,
                    constant: None,
                },
            ));
        } else {
            crate::compat::cpp_try!(self.type_default_arguments(function, clause, scope));
        }
        Ok(())
    }
}

// The body owner lends linked syntax and stationary semantic facts to the
// handler algorithms. Body contexts themselves never leave a short operation.
pub(super) mod handler_queries {
    use super::super::analysis_records_h::Candidate;
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
    use super::super::analyzer_handlers_cpp;
    use super::super::ast_expressions_h::{Expr, ParenExpr, ThrowExpr};
    use super::super::ast_statements_h::{ExceptionDeclaration, TryStmt};
    use super::super::conversions_h::IsVoid;
    use super::super::declaration_records_h::{ConstructionKind, DeclaratorInfo};
    use super::super::entity_records_h::{ClassEntity, Entity, EntityKind, VariableEntity};
    use super::super::expression_facts_h::{ExprFacts, ValueCategory};
    use super::super::function_records_h::{CopyKind, FunctionEntity};
    use super::super::fundamental_type_h::FundamentalType;
    use super::super::identifier_table_h::Identifier;
    use super::super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
    use super::super::semantic_types_h::{Type, TypeKind};
    use crate::compat::arena_h::ArenaNode;
    use crate::compat::derived::GraphRef;
    use crate::compat::node::Must as _;
    use crate::compat::node::{Node, RefNode};
    use std::ffi::CStr;
    use std::marker::PhantomData;
    use std::ptr;

    type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

    #[derive(Clone, Copy)]
    pub(in super::super) struct TypeId<'id>(&'id Type, Brand<'id>);
    impl PartialEq for TypeId<'_> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.0, other.0)
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Class<'id>(GraphRef<'id, ClassEntity>, Brand<'id>);
    impl PartialEq for Class<'_> {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Facts<'id>(&'id ExprFacts, Brand<'id>);
    impl PartialEq for Facts<'_> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.0, other.0)
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct SavedScope<'id>(ArenaNode<'id, Scope>, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(in super::super) struct ScopeId<'id>(GraphRef<'id, Scope>, Brand<'id>);
    impl<'id> ScopeId<'id> {
        fn from_node(node: ArenaNode<'id, Scope>) -> Self {
            Self(node.as_graph_ref(), PhantomData)
        }
        fn from_handle(scope: GraphRef<'id, Scope>) -> Self {
            Self(scope, PhantomData)
        }
        fn as_ref(self) -> &'id Scope {
            self.0.get()
        }
    }
    impl PartialEq for ScopeId<'_> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.as_ref(), other.as_ref())
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Variable<'id>(ArenaNode<'id, VariableEntity>, Brand<'id>);
    impl PartialEq for Variable<'_> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.0.as_ref(), other.0.as_ref())
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct BindingId<'id>(ArenaNode<'id, Binding>, Brand<'id>);
    impl PartialEq for BindingId<'_> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.0.as_ref(), other.0.as_ref())
        }
    }

    #[derive(Clone, Copy)]
    enum FunctionRef<'id> {
        Node(ArenaNode<'id, FunctionEntity>),
        Ref(&'id FunctionEntity),
    }

    impl<'id> FunctionRef<'id> {
        fn as_ref(self) -> &'id FunctionEntity {
            match self {
                Self::Node(node) => node.as_ref(),
                Self::Ref(r) => r,
            }
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Function<'id>(FunctionRef<'id>, Brand<'id>);
    impl PartialEq for Function<'_> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.0.as_ref(), other.0.as_ref())
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Named<'id>(GraphRef<'id, Entity>, Brand<'id>);
    impl PartialEq for Named<'_> {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Name<'id>(&'id Identifier, Brand<'id>);
    impl PartialEq for Name<'_> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.0, other.0)
        }
    }

    impl<'id> TypeId<'id> {
        pub(in super::super) fn kind(self) -> TypeKind {
            self.0.kind
        }
        pub(in super::super) fn is_void(self) -> bool {
            IsVoid(self.0)
        }
        pub(in super::super) fn is_reference(self) -> bool {
            self.0.is_reference()
        }
        pub(in super::super) fn array_element(self) -> Option<Self> {
            self.0
                .array_element()
                .map(|element| Self(element, PhantomData))
        }
        pub(in super::super) fn element(self) -> Option<Self> {
            self.0
                .element_type()
                .map(|element| Self(element, PhantomData))
        }
        pub(in super::super) fn unqualified(self) -> Self {
            Self(self.0.unqualified_type(), PhantomData)
        }
        pub(in super::super) fn pointee(self) -> Option<Self> {
            self.0.pointee().map(|target| Self(target, PhantomData))
        }
        pub(in super::super) fn class(self) -> Option<Class<'id>> {
            let u = self.0.unqualified_type();
            if u.kind != TypeKind::Class {
                return None;
            }
            u.entity
                .handle()
                .and_then(GraphRef::downcast::<ClassEntity>)
                .map(|cls| Class(cls, PhantomData))
        }
    }

    impl Class<'_> {
        pub(in super::super) fn has_scope(self) -> bool {
            !self.0.get().scope.is_null()
        }
    }

    impl<'id> ScopeId<'id> {
        pub(in super::super) fn default_parameters(self) -> bool {
            Scope::default_parameters(self.as_ref())
        }
        pub(in super::super) fn kind(self) -> ScopeKind {
            self.as_ref().kind
        }
        pub(in super::super) fn parent(self) -> Option<Self> {
            self.as_ref().parent.handle().map(Self::from_handle)
        }
    }

    impl<'id> Named<'id> {
        pub(in super::super) fn owner(self) -> Option<ScopeId<'id>> {
            self.0.get().owner.handle().map(ScopeId::from_handle)
        }
    }

    impl<'id> Facts<'id> {
        pub(in super::super) fn type_id(self) -> Option<TypeId<'id>> {
            self.0.r#type.get().map(|ty| TypeId(ty, PhantomData))
        }
        pub(in super::super) fn flags(self) -> u32 {
            self.0.flags()
        }
        pub(in super::super) fn category(self) -> ValueCategory {
            self.0.category()
        }
        pub(in super::super) fn set_category(self, category: ValueCategory) {
            self.0.set_category(category);
        }
    }

    impl<'id> Variable<'id> {
        pub(in super::super) fn set_defined(self) {
            self.0.as_ref().defined.set(true);
        }
        pub(in super::super) fn constructor(self) -> Option<Function<'id>> {
            self.0
                .as_ref()
                .constructor
                .get()
                .map(|ctor| Function(FunctionRef::Ref(ctor), PhantomData))
        }
        pub(in super::super) fn set_constructor(self, function: Option<Function<'id>>) {
            match function.map(|f| f.0) {
                Some(FunctionRef::Node(node)) => self.0.set_link(|v| &v.constructor, Some(node)),
                Some(FunctionRef::Ref(r)) => self.0.set_link_ref(|v| &v.constructor, Some(r)),
                None => self.0.set_link(|v| &v.constructor, None),
            }
        }
    }

    pub(in super::super) struct Declared<'id> {
        r#type: Option<TypeId<'id>>,
        has_name: bool,
        name: Option<Name<'id>>,
    }
    impl<'id> Declared<'id> {
        pub(in super::super) fn type_id(&self) -> TypeId<'id> {
            self.r#type.must()
        }
        pub(in super::super) fn has_name(&self) -> bool {
            self.has_name
        }
        pub(in super::super) fn name(&self) -> Option<Name<'id>> {
            self.name
        }
    }

    enum SyntaxNode<'id, T> {
        Node(Node<'id, T>),
        Ref(RefNode<'id, T>),
    }
    impl<T> Copy for SyntaxNode<'_, T> {}
    impl<T> Clone for SyntaxNode<'_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }

    pub(in super::super) struct Syntax<'call, 'id, T>(
        SyntaxNode<'id, T>,
        PhantomData<&'call ()>,
        Brand<'id>,
    );
    impl<T> Copy for Syntax<'_, '_, T> {}
    impl<T> Clone for Syntax<'_, '_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<'id, T> Syntax<'_, 'id, T> {
        pub(in super::super) fn node(self) -> Node<'id, T> {
            match self.0 {
                SyntaxNode::Node(node) => node,
                SyntaxNode::Ref(_) => unreachable!("RefNode syntax has no polymorphic Node"),
            }
        }
        fn ref_node(self) -> RefNode<'id, T> {
            match self.0 {
                SyntaxNode::Ref(node) => node,
                SyntaxNode::Node(node) => RefNode::from_ref(node.get()),
            }
        }
    }
    impl<'call, 'id> Syntax<'call, 'id, Expr> {
        pub(in super::super) fn parenthesized(self) -> Option<Self> {
            self.node().downcast::<ParenExpr>().map(|p| {
                Self(
                    SyntaxNode::Node(p.get().inner.get()),
                    PhantomData,
                    PhantomData,
                )
            })
        }
    }

    pub(in super::super) struct MoveChoice<'id>(Candidate<'id>, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(in super::super) struct Query<'call, 'arena, 'id> {
        analyzer: &'call Analyzer<'id>,
        scope: Option<ArenaNode<'id, Scope>>,
        _arena: PhantomData<&'arena ()>,
        brand: Brand<'id>,
    }

    fn enter<'call, 'arena, Result>(
        analyzer: &'call Analyzer<'arena>,
        scope: Option<ArenaNode<'arena, Scope>>,
        use_query: impl FnOnce(Query<'call, 'arena, 'arena>) -> Result,
    ) -> Result {
        use_query(Query {
            analyzer,
            scope,
            _arena: PhantomData,
            brand: PhantomData,
        })
    }

    impl<'call, 'id> Query<'call, '_, 'id> {
        pub(in super::super) fn error(&self, at: u32, reason: &'static CStr) -> AnalyzerFailure {
            self.analyzer.error(at, Message::new(reason))
        }
        pub(in super::super) fn scope(&self) -> Option<ScopeId<'id>> {
            self.scope.map(ScopeId::from_node)
        }
        pub(in super::super) fn semantic(&self) -> bool {
            self.analyzer.semantic()
        }
        pub(in super::super) fn typed(
            &self,
            expr: Syntax<'call, 'id, Expr>,
        ) -> Result<Option<Facts<'id>>, AnalyzerFailure> {
            Ok(self
                .analyzer
                .typed(Some(expr.node()), self.scope.must())?
                .map(|facts| Facts(facts, PhantomData)))
        }
        pub(in super::super) fn check_resolved(
            &self,
            expr: Syntax<'call, 'id, Expr>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.check_resolved(expr.node())
        }
        pub(in super::super) fn pointer(
            &self,
            ty: TypeId<'id>,
        ) -> Result<TypeId<'id>, AnalyzerFailure> {
            Ok(TypeId(self.analyzer.types_.pointer(ty.0)?, PhantomData))
        }
        pub(in super::super) fn complete_pointee(
            &self,
            ty: TypeId<'id>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.complete_pointee(ty.0, location)
        }
        pub(in super::super) fn require_complete(
            &self,
            class: Class<'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.require_complete(Some(class.0.get()))
        }
        pub(in super::super) fn convert(
            &self,
            expr: Syntax<'call, 'id, Expr>,
            ty: TypeId<'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .convert_node(expr.node(), ty.0, false, false)?;
            Ok(())
        }
        pub(in super::super) fn check_abstract(
            &self,
            ty: TypeId<'id>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.check_abstract_object(Some(ty.0), location)
        }
        pub(in super::super) fn check_destruction(
            &self,
            ty: TypeId<'id>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.check_destruction_in(
                ty.0,
                self.scope.map(ArenaNode::as_ref),
                location,
            )?;
            Ok(())
        }
        pub(in super::super) fn set_expression_scope(&self) {
            self.analyzer.expression_scope_.set(self.scope);
        }
        pub(in super::super) fn automatic_entity(
            &self,
            expr: Syntax<'call, 'id, Expr>,
        ) -> Option<Named<'id>> {
            Analyzer::automatic_entity(expr.node()).map(|e| Named(e, PhantomData))
        }
        pub(in super::super) fn body_parents(
            &self,
        ) -> (Option<ScopeId<'id>>, Option<ScopeId<'id>>) {
            let Some((try_parent, default_argument_parent)) = self
                .analyzer
                .with_body_ref(|body| (body.try_parent, body.default_argument_parent))
            else {
                return (None, None);
            };
            (
                try_parent.map(ScopeId::from_node),
                default_argument_parent.map(ScopeId::from_node),
            )
        }
        pub(in super::super) fn encloses(
            &self,
            outer: Option<ScopeId<'id>>,
            inner: Option<ScopeId<'id>>,
        ) -> bool {
            Analyzer::encloses(outer.map(ScopeId::as_ref), inner.map(ScopeId::as_ref))
        }
        pub(in super::super) fn same_default_root(
            &self,
            one: ScopeId<'id>,
            other: Option<ScopeId<'id>>,
        ) -> bool {
            let Some(other) = other else {
                return false;
            };
            ptr::eq(
                self.analyzer.names_.default_parameter_root(one.as_ref()),
                self.analyzer.names_.default_parameter_root(other.as_ref()),
            )
        }
        pub(in super::super) fn candidate(&self) -> MoveChoice<'id> {
            MoveChoice(Candidate::zeroed(), PhantomData)
        }
        pub(in super::super) fn moves_from(
            &self,
            class: Class<'id>,
            expr: Syntax<'call, 'id, Expr>,
            choice: &mut MoveChoice<'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer
                .moves_from(class.0.get(), expr.node(), &mut choice.0)
        }
        pub(in super::super) fn facts_of(&self, expr: Syntax<'call, 'id, Expr>) -> Facts<'id> {
            Facts(expr.node().get().facts.get().must(), PhantomData)
        }
        pub(in super::super) fn record_copy(
            &self,
            class: Class<'id>,
            ty: TypeId<'id>,
            expr: Syntax<'call, 'id, Expr>,
            location: u32,
            choice: Option<&MoveChoice<'id>>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.record_copy(
                class.0.get(),
                (ty.0, expr.node()),
                location,
                true,
                choice.map(|x| &x.0),
                true,
            )?;
            Ok(())
        }
        pub(in super::super) fn exceptions_disabled_in_body(&self) -> bool {
            !self.analyzer.exceptions_.get()
                && self.analyzer.body_field(|body| &body.pattern) == Some(false)
        }
        pub(in super::super) fn throw_argument(
            &self,
            expr: Syntax<'call, 'id, ThrowExpr>,
        ) -> Option<Syntax<'call, 'id, Expr>> {
            expr.node()
                .get()
                .operand
                .get()
                .map(|expr| Syntax(SyntaxNode::Node(expr), PhantomData, PhantomData))
        }
        pub(in super::super) fn publish_throw(
            &self,
            expr: Syntax<'call, 'id, ThrowExpr>,
            thrown: Option<TypeId<'id>>,
        ) -> Result<Option<&'id ExprFacts>, AnalyzerFailure> {
            let void_ty = self
                .analyzer
                .types_
                .fundamental_ref(FundamentalType::Void)
                .must();
            let facts = self.analyzer.new_facts_node(
                expr.node().upcast(),
                Some(void_ty),
                ValueCategory::PRValue,
            )?;
            facts.set_tagged_p2(|f| &f.data, thrown.map(|x| x.0));
            self.analyzer
                .potentially_throwing_
                .set(self.analyzer.potentially_throwing_.get().wrapping_add(1));
            Ok(Some(facts.as_ref()))
        }
        pub(in super::super) fn try_parent(&self) -> Option<SavedScope<'id>> {
            let try_parent = self
                .analyzer
                .body_field(|body| &body.try_parent)
                .flatten()?;
            Some(SavedScope(try_parent, PhantomData))
        }
        pub(in super::super) fn enter_try_body(&self) {
            let scope = self.scope;
            self.analyzer.update_body(|body| {
                body.try_parent = scope;
                body.handled = body.handled.wrapping_add(1);
            });
        }
        pub(in super::super) fn restore_try_parent(&self, parent: Option<SavedScope<'id>>) {
            self.analyzer.update_body(|body| {
                body.try_parent = parent.map(|old| old.0);
            });
        }
        pub(in super::super) fn finish_try_handlers(&self) {
            self.analyzer.update_body(|body| {
                body.handled = body.handled.wrapping_sub(1);
            });
        }
        pub(in super::super) fn compound(
            &self,
            stmt: Syntax<'call, 'id, TryStmt>,
        ) -> Result<(), AnalyzerFailure> {
            let body = stmt.node().get().body.get().must();
            self.analyzer
                .compound(body, self.scope.must(), false, true)?;
            Ok(())
        }
        pub(in super::super) fn handlers(
            &self,
            stmt: Syntax<'call, 'id, TryStmt>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .handlers(stmt.node().get().handlers.as_slice(), self.scope.must())?;
            Ok(())
        }
        pub(in super::super) fn publish_exception_type(
            &self,
            exception: Syntax<'call, 'id, ExceptionDeclaration>,
            ty: TypeId<'id>,
        ) {
            self.analyzer
                .arena_
                .set_ast_ref_link(exception.ref_node(), |e| &e.r#type, Some(ty.0));
        }
        pub(in super::super) fn new_variable(
            &self,
            name: Option<Name<'id>>,
            ty: TypeId<'id>,
        ) -> Result<Variable<'id>, AnalyzerFailure> {
            let variable = self.analyzer.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                name.map(|x| x.0),
                self.scope,
                Some(ty.0),
            )?;
            Ok(Variable(variable, PhantomData))
        }
        pub(in super::super) fn new_binding(
            &self,
            name: Option<Name<'id>>,
            variable: Variable<'id>,
            ty: TypeId<'id>,
        ) -> Result<BindingId<'id>, AnalyzerFailure> {
            let binding = self.analyzer.new_binding_node(
                BindingKind::Variable,
                name.map(|x| x.0),
                Some(variable.0.upcast()),
                Some(ty.0),
            )?;
            Ok(BindingId(binding, PhantomData))
        }
        pub(in super::super) fn print_in(&self, binding: BindingId<'id>) {
            Analyzer::print_in_node(self.scope.must(), binding.0);
        }
        pub(in super::super) fn declare_in(
            &self,
            binding: BindingId<'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.declare_in(self.scope.must(), binding.0)?;
            Ok(())
        }
        pub(in super::super) fn publish_exception_binding(
            &self,
            exception: Syntax<'call, 'id, ExceptionDeclaration>,
            binding: BindingId<'id>,
        ) {
            self.analyzer.arena_.set_ast_ref_link_graph(
                exception.ref_node(),
                |e| &e.declared,
                Some(binding.0.as_graph_ref()),
            );
        }
        pub(in super::super) fn mark_catch_parameter(
            &self,
            variable: Variable<'id>,
        ) -> Result<(), crate::compat::BadAlloc> {
            self.analyzer
                .catch_parameters_
                .set(ptr::from_ref(variable.0.as_ref()).cast(), 1)
        }
        pub(in super::super) fn subobject_copy(
            &self,
            class: Class<'id>,
            ty: TypeId<'id>,
            deleted: &mut bool,
        ) -> Result<Option<Function<'id>>, AnalyzerFailure> {
            Ok(self
                .analyzer
                .subobject_copy(
                    class.0.get(),
                    CopyKind::CopyConstructor,
                    (ty.0.cv, 0),
                    Some(class.0.get()),
                    Some(deleted),
                    (ConstructionKind::Direct, false),
                )?
                .map(|ctor| Function(FunctionRef::Node(ctor), PhantomData)))
        }
        pub(in super::super) fn check_special_access(
            &self,
            function: Function<'id>,
            class: Class<'id>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.check_special_access(
                Some(function.0.as_ref()),
                Some(class.0.get()),
                self.scope.map(ArenaNode::as_ref),
                location,
                None,
            )
        }
        pub(in super::super) fn odr_use(
            &self,
            function: Function<'id>,
        ) -> Result<(), AnalyzerFailure> {
            match function.0 {
                FunctionRef::Node(node) => self.analyzer.odr_use_node(node, true, None),
                FunctionRef::Ref(r) => self.analyzer.odr_use_ref(r, true, None),
            }
        }
    }

    impl<'a> Analyzer<'a> {
        #[inline(never)]
        pub(in super::super) fn throw_operand(
            &self,
            operand: Node<'a, Expr>,
            scope: Option<ArenaNode<'a, Scope>>,
            location: u32,
        ) -> Result<Option<&'a Type>, AnalyzerFailure> {
            enter(self, scope, |query| {
                let operand = Syntax(SyntaxNode::Node(operand), PhantomData, PhantomData);
                Ok(analyzer_handlers_cpp::throw_operand(query, operand, location)?.map(|ty| ty.0))
            })
        }

        pub(in super::super) fn throw_expression(
            &self,
            expr: Node<'a, ThrowExpr>,
            scope: Option<ArenaNode<'a, Scope>>,
        ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
            enter(self, scope, |query| {
                analyzer_handlers_cpp::throw_expression(
                    query,
                    Syntax(SyntaxNode::Node(expr), PhantomData, PhantomData),
                )
            })
        }

        pub(in super::super) fn try_statement(
            &self,
            stmt: Node<'a, TryStmt>,
            scope: ArenaNode<'a, Scope>,
        ) -> Result<(), AnalyzerFailure> {
            enter(self, Some(scope), |query| {
                analyzer_handlers_cpp::try_statement(
                    query,
                    Syntax(SyntaxNode::Node(stmt), PhantomData, PhantomData),
                )
            })
        }

        #[inline(never)]
        pub(in super::super) fn exception_declaration(
            &self,
            exception: RefNode<'a, ExceptionDeclaration>,
            info: &DeclaratorInfo<'a>,
            block: ArenaNode<'a, Scope>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            let declared = Declared {
                r#type: info.r#type.map(|ty| TypeId(ty, PhantomData)),
                has_name: info.name.is_some(),
                name: info
                    .name
                    .and_then(|node| node.get().last_component().identifier())
                    .map(|id| Name(id, PhantomData)),
            };
            enter(self, Some(block), |query| {
                analyzer_handlers_cpp::exception_declaration(
                    query,
                    Syntax(SyntaxNode::Ref(exception), PhantomData, PhantomData),
                    declared,
                    location,
                )
            })
        }
    }
}

// Admission from the statement traversal keeps graph and publication
// contracts at the owner. The brand prevents using an operand or a type from
// one statement's analyzer with a different scoped demand.
pub(super) mod asm_analysis {
    use super::{Analyzer, AnalyzerFailure, CStr, Node, Scope, VariableEntity};
    use crate::compat::node::Must as _;
    use crate::compat::{
        BadAlloc,
        arena_h::{ArenaNode, MonotonicArena},
        arena_slice::EitherSliceDraft,
        byte_string::ByteString,
        node::{DraftVal, SpellingLink},
    };
    use crate::{
        analyzer_h::Message,
        asm_model_h::*,
        asm_statements_h::AsmProgram,
        assembly_packet_h::{Packet, PacketBuilder},
        ast_expressions_h::Expr,
        ast_statements_h::{AsmOperand, AsmStmt, GotoStmt},
        constant_interpreter_h::ConstantInterpreter,
        constant_values_h::{ConstValueDraft, RootKind, ValueKind},
        expression_facts_h::ExprFacts,
        semantic_graph_h::SemanticError,
        semantic_types_h::{Constant, Type, TypeKind},
        string_literals_h::StringLiteralUnits,
        target_model_h::{Architecture, describe},
    };
    use std::marker::PhantomData;

    type Brand<'id> = PhantomData<fn(&'id mut ()) -> &'id mut ()>;

    pub(in super::super) struct Query<'tree, 'arena, 'id> {
        analyzer: &'tree Analyzer<'arena>,
        stmt: Node<'arena, AsmStmt>,
        scope: ArenaNode<'arena, Scope>,
        id: Brand<'id>,
    }
    #[derive(Clone, Copy)]
    pub(in super::super) struct Operand<'arena, 'id>(&'arena AsmOperand, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Ty<'arena, 'id>(&'arena Type, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Facts<'arena, 'id>(&'arena ExprFacts, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Label<'arena, 'id>(Node<'arena, GotoStmt>, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Text<'arena, 'id>(&'arena SpellingLink, Brand<'id>);

    pub(super) fn enter<'tree, 'arena, R>(
        analyzer: &'tree Analyzer<'arena>,
        stmt: Node<'arena, AsmStmt>,
        scope: ArenaNode<'arena, Scope>,
        body: impl for<'id> FnOnce(Query<'tree, 'arena, 'id>) -> R,
    ) -> R {
        body(Query {
            analyzer,
            stmt,
            scope,
            id: PhantomData,
        })
    }

    impl<'arena, 'id> Operand<'arena, 'id> {
        fn expr(self) -> Option<Node<'arena, Expr>> {
            self.0.expression.get()
        }
        pub(in super::super) fn name(self) -> Option<&'arena [u8]> {
            self.0
                .name
                .get()
                .map(|name| name.spelling_cstr().to_bytes())
        }
        pub(in super::super) fn location(self) -> u32 {
            self.0.location
        }
        pub(in super::super) fn constraint(self) -> Text<'arena, 'id> {
            Text(&self.0.constraint, self.1)
        }
        pub(in super::super) fn facts(self) -> Facts<'arena, 'id> {
            let expr = self.0.expression.get().must();
            Facts(expr.get().facts.get().must(), self.1)
        }
    }
    impl<'arena, 'id> Facts<'arena, 'id> {
        pub(in super::super) fn get(self) -> &'arena ExprFacts {
            self.0
        }
        pub(in super::super) fn ty(self) -> Ty<'arena, 'id> {
            Ty(self.0.r#type.get().must(), self.1)
        }
        pub(in super::super) fn variable(self) -> Option<&'arena VariableEntity> {
            self.0.entity.get_as::<VariableEntity>()
        }
    }
    impl<'arena, 'id> Ty<'arena, 'id> {
        pub(in super::super) fn get(self) -> &'arena Type {
            self.0
        }
        pub(in super::super) fn unqualified(self) -> Self {
            Self(self.0.unqualified_type(), self.1)
        }
    }
    impl<'arena> Label<'arena, '_> {
        pub(in super::super) fn location(self) -> u32 {
            self.0.get().base_.location
        }
        pub(in super::super) fn name(self) -> &'arena [u8] {
            let label = self.0.get();
            let name = label
                .asm_spelling
                .get()
                .or_else(|| label.label.get())
                .must();
            name.spelling_cstr().to_bytes()
        }
    }
    impl Text<'_, '_> {
        pub(in super::super) fn decode(
            self,
            units: &mut Vec<u64>,
        ) -> Result<bool, AnalyzerFailure> {
            Ok(StringLiteralUnits(self.0.bytes(), units)?.is_some())
        }
    }

    impl<'tree, 'arena, 'id> Query<'tree, 'arena, 'id> {
        pub(in super::super) fn statement(&self) -> &'arena AsmStmt {
            self.stmt.get()
        }
        pub(in super::super) fn c_source(&self) -> bool {
            self.analyzer.c_source()
        }
        pub(in super::super) fn architecture(&self) -> Architecture {
            describe(self.analyzer.types_.target()).architecture
        }
        pub(in super::super) fn error(&self, at: u32, reason: &'static CStr) -> AnalyzerFailure {
            self.analyzer.error(at, Message::new(reason))
        }
        pub(in super::super) fn assembly_error(
            &self,
            at: u32,
            reason: &ByteString,
        ) -> Result<AnalyzerFailure, AnalyzerFailure> {
            let message = self.analyzer.copy_label_bytes(reason.as_bytes())?;
            let loc = if at != 0 {
                at
            } else {
                self.analyzer.substitution_location_.get()
            };
            Ok(match SemanticError::new(loc, message.as_c_str()) {
                Ok(error) => AnalyzerFailure::Semantic(error),
                Err(error) => AnalyzerFailure::Allocation(error),
            })
        }
        pub(in super::super) fn text(&self) -> Text<'arena, 'id> {
            Text(&self.stmt.get().text, self.id)
        }
        pub(in super::super) fn clobber(&self, i: u32) -> Text<'arena, 'id> {
            Text(&self.stmt.get().clobbers.as_slice()[i as usize], self.id)
        }
        pub(in super::super) fn label(&self, i: u32) -> Label<'arena, 'id> {
            let list = &self.stmt.get().labels;
            Label(list.get(i).and_then(|link| link.get()).must(), self.id)
        }
        pub(in super::super) fn operand(&self, i: u32, output: bool) -> Operand<'arena, 'id> {
            let stmt = self.stmt.get();
            let list = if output { &stmt.outputs } else { &stmt.inputs };
            Operand(&list.as_slice()[i as usize], self.id)
        }
        pub(in super::super) fn defer_operands(&self) -> bool {
            self.analyzer.body_field(|b| &b.pattern).unwrap_or(true)
                || !self.analyzer.semantic()
                || self.analyzer.template_depth_.get() != 0
        }
        pub(in super::super) fn visit_label(
            &self,
            label: Label<'arena, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.statement(label.0.upcast(), self.scope)
        }
        pub(in super::super) fn visit_operand(
            &self,
            arg: Operand<'arena, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.expression(arg.expr(), self.scope, false)
        }
        pub(in super::super) fn typed(
            &self,
            arg: Operand<'arena, 'id>,
        ) -> Result<Option<Facts<'arena, 'id>>, AnalyzerFailure> {
            Ok(self
                .analyzer
                .typed(arg.expr(), self.scope)?
                .map(|facts| Facts(facts, self.id)))
        }
        pub(in super::super) fn modifiable(&self, facts: Facts<'arena, 'id>) -> bool {
            self.analyzer.modifiable_lvalue(facts.0)
        }
        pub(in super::super) fn pointer(
            &self,
            ty: Ty<'arena, 'id>,
        ) -> Result<Ty<'arena, 'id>, AnalyzerFailure> {
            Ok(Ty(self.analyzer.types_.pointer(ty.0)?, self.id))
        }
        pub(in super::super) fn sized(
            &self,
            ty: Ty<'arena, 'id>,
            size: &mut u64,
            alignment: &mut u64,
            at: u32,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.type_size(ty.0, size, alignment, at)
        }
        pub(in super::super) fn convert(
            &self,
            arg: Operand<'arena, 'id>,
            ty: Ty<'arena, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .convert_operand(arg.expr().must(), ty.0)
                .map(|_| ())
        }
        pub(in super::super) fn immediate(
            &self,
            arg: Operand<'arena, 'id>,
            high: &mut u64,
        ) -> Result<Option<(Constant<'arena>, Ty<'arena, 'id>)>, AnalyzerFailure> {
            let mut value = Constant::zero();
            let ok = self.analyzer.integral_constant_wide(
                arg.expr(),
                Some(self.scope),
                &mut value,
                high,
            )?;
            if ok {
                let ty = Ty(value.r#type.must(), self.id);
                Ok(Some((value, ty)))
            } else {
                Ok(None)
            }
        }
        pub(in super::super) fn symbol(
            &self,
            arg: Operand<'arena, 'id>,
        ) -> Result<Option<ConstValueDraft<'arena>>, AnalyzerFailure> {
            let mut interpreter = ConstantInterpreter::new(self.analyzer)?;
            let mut value = ConstValueDraft::zero();
            let kind = arg.facts().ty().unqualified().get().kind;
            let designated = kind == TypeKind::Array || kind == TypeKind::Function;
            let expr = arg.expr();
            let known = if designated {
                interpreter.evaluate_designation(expr, &mut value)?
            } else {
                interpreter.evaluate(expr, true, &mut value)?
            };
            Ok((known
                && value.kind == ValueKind::Pointer
                && value.root != RootKind::Null
                && value.root != RootKind::Object)
                .then_some(value))
        }
        pub(in super::super) fn publish(
            &self,
            built: &PacketBuilder,
            addresses: &[ConstValueDraft<'arena>],
        ) -> Result<(), AnalyzerFailure> {
            let arena = self.analyzer.arena_;
            // Preserve the exact C++ allocation request order.
            let packet_slot = arena.allocate_uninit::<Packet>()?;
            let stmt = self.stmt.get();
            let mut definition = built.definition;
            if stmt.is_inline {
                definition.properties |= AP_INLINE_COST_SMALL;
            }
            let text = arena.copy_bytes_slice(built.text.as_bytes())?;
            let operands = preserve(arena, &built.operands)?;
            let alternatives = preserve(arena, &built.alternatives)?;
            let groups = preserve(arena, &built.groups)?;
            let immediates = preserve(arena, &built.immediates)?;
            let pieces = preserve(arena, &built.pieces)?;
            let registers = preserve(arena, &built.registers)?;
            let clobbers = preserve(arena, &built.clobbers)?;
            let constants = preserve(arena, &built.constants)?;
            let mut draft = DraftVal::<'arena, Packet>::new(Packet::with_definition(definition));
            draft.set_packed_cell_slice(
                |p| &p.text,
                crate::compat::arena_slice::ArenaCellSlice::from_copy_slice(text),
            );
            draft.set_list_slice(|p| &p.operands, operands);
            draft.set_list_slice(|p| &p.alternatives, alternatives);
            draft.set_list_slice(|p| &p.groups, groups);
            draft.set_list_slice(|p| &p.immediates, immediates);
            draft.set_list_slice(|p| &p.pieces, pieces);
            draft.set_list_slice(|p| &p.registers, registers);
            draft.set_list_slice(|p| &p.clobbers, clobbers);
            draft.set_list_slice(|p| &p.constants, constants);
            let packet = packet_slot.write_draft_with_self(|_| draft);
            let program = arena.alloc_node(AsmProgram::default())?;
            program.set_link(|p| &p.packet, Some(packet));
            if !addresses.is_empty() {
                let copied = arena.copy_erased_slice(addresses)?;
                program.set_either_slice(|p| &p.addresses, EitherSliceDraft::from_left(copied));
            }
            arena.set_ast_link(self.stmt, |s| &s.program, Some(program.as_ref()));
            Ok(())
        }
    }

    fn preserve<'a, T: Copy>(arena: MonotonicArena<'a>, values: &[T]) -> Result<&'a [T], BadAlloc> {
        if values.is_empty() {
            return Ok(&[]);
        }
        arena.copy_slice(values)
    }
}

#[path = "analyzer_bodies/statements.rs"]
mod statements;
