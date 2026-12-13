//! Translation of dev/src/sema/default_comparisons.cpp.
#![forbid(unsafe_code)]

use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_declarations_h::{DeclKind, FunctionBody, InitDeclarator, SimpleDecl};
use super::ast_expressions_h::{
    BinaryExpr, CastExpr, ConditionalExpr, Expr, ExprKind, IdExpr, KeywordLiteralExpr, MemberExpr,
    SubscriptExpr, UnaryExpr,
};
use super::ast_statements_h::{
    CompoundStmt, Condition, DeclarationStmt, ForStmt, IfStmt, Stmt, StmtKind, ValueStmt,
};
use super::ast_types_h::{
    DeclSpecKind, DeclSpecifier, Declarator, Initializer, InitializerKind, ParameterClause,
    ParameterDeclaration, TypeId,
};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{ClassEntity, EntityKind, VariableEntity};
use super::expression_facts_h::{
    ValueCategory, kBaseCast, kImplicit, kNullLiteral, kOperatorCall, kReferenceCast,
    kRewrittenComparison,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::instantiation_context_h::SoftSubstitution;
use super::internal_error_h::InternalError;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{RefQualifier, Type, TypeKind, kConst};
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::byte_string::BorrowedCStr;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, OptRef};
use crate::compat::{cpp_try, decimal, vector};
use std::ptr;

fn binary_expr<'a>(
    analyzer: &Analyzer<'a>,
    op: TokenKind,
    left: Node<'a, Expr>,
    right: Node<'a, Expr>,
    location: u32,
) -> Result<Node<'a, Expr>, AnalyzerFailure> {
    let mut expr = cpp_try!(
        analyzer
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<BinaryExpr>()
    );
    expr.set(|e| &e.base_.kind, ExprKind::Binary);
    expr.set(|e| &e.base_.location, location);
    expr.set(|e| &e.op, op);
    expr.set_child(|e| &e.left, Some(left));
    expr.set_child(|e| &e.right, Some(right));
    Ok(expr.publish_derived().upcast())
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn default_comparison(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        first: bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let function_ref = function.as_ref();
        let ty = function_ref.base.r#type.get().must().canonical_type();
        let cls = if function_ref.member.get()
            && function_ref.base.owner.get().must().kind == ScopeKind::Class
        {
            function_ref
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
        } else if let Some(befriending) = function_ref.befriending.get() {
            befriending.entity.get()
        } else {
            None
        };
        let Some(cls) = cls else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"invalid defaulted comparison declaration"),
            ));
        };
        if !first
            || ty.variadic
            || function_ref.is_static.get()
            || (function_ref.member.get()
                && (ty.param_count() != 1
                    || ty.function_cv != kConst
                    || ty.r#ref == RefQualifier::RValue))
            || (!function_ref.member.get() && ty.param_count() != 2)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"invalid defaulted comparison declaration"),
            ));
        }
        let cls_ty = cls.base.r#type.get().must();
        for (i, &parameter) in ty.param_list().iter().enumerate() {
            // C++ `&&` short-circuits: `const C` is interned only for an
            // lvalue reference parameter (a by-value one never asks for it).
            let reference = parameter.kind == TypeKind::LValueReference && {
                let qualified = cpp_try!(self.types_.qualified(cls_ty, kConst));
                parameter
                    .element_type()
                    .is_some_and(|e| ptr::eq(e, qualified))
            };
            if !(reference || (!function_ref.member.get() && ptr::eq(parameter, cls_ty)))
                || (i != 0 && !ptr::eq(parameter, ty.param_list()[0]))
                || function_ref
                    .default_arguments_slice()
                    .is_some_and(|defaults| !defaults[i].is_null())
            {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"defaulted comparison parameters must be matching class values or const references",
                    ),
                ));
            }
        }
        if function_ref.operator_token.get() != TokenKind::OP_SPACESHIP
            && ty.element.ptr() != self.types_.fundamental(FundamentalType::Bool)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a defaulted equality comparison must return bool"),
            ));
        }
        function_ref.defined.set(true);
        function_ref.synthesized.set(true);
        function_ref.defaulted.set(true);
        function_ref.is_inline.set(true);
        function_ref.inline_member.set(true);
        let mut parameters_draft = cpp_try!(
            self.arena_
                .as_discard_arena()
                .alloc_zeroed::<ParameterClause>()
        );
        parameters_draft.set(|p| &p.location, location);
        let count = ty.param_count();
        let mut param_list = cpp_try!(
            self.arena_
                .alloc_zeroed_draft_slice::<OptRef<ParameterDeclaration>>(count as usize)
        );
        for i in 0..count as usize {
            let mut parameter = cpp_try!(
                self.arena_
                    .as_discard_arena()
                    .alloc_zeroed::<ParameterDeclaration>()
            );
            parameter.set(|p| &p.location, location);
            let mut declarator =
                cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<Declarator>());
            declarator.set(|d| &d.location, location);
            let key = cpp_try!(self.special_key_ref(if i == 0 {
                c"__comparison_left"
            } else {
                c"__comparison_right"
            }));
            let name = cpp_try!(self.implicit_name(Some(key), location));
            declarator.set_ref(|d| &d.name, Some(name));
            parameter.set_ref_cell(|p| &p.declarator, Some(declarator.publish_ref()));
            param_list.set_ref(i, Some(parameter.publish_ref()));
        }
        parameters_draft.set_opt_ref_list(|p| &p.parameters, param_list.publish());
        let parameters = parameters_draft.publish_ref();
        function.set_link_ref_node(|f| &f.parameters, Some(parameters));
        let mut body_draft = cpp_try!(
            self.arena_
                .as_discard_arena()
                .alloc_zeroed::<FunctionBody>()
        );
        let mut compound = cpp_try!(
            self.arena_
                .as_discard_arena()
                .alloc_zeroed::<CompoundStmt>()
        );
        compound.set(|c| &c.base_.kind, StmtKind::Compound);
        compound.set(|c| &c.base_.location, location);
        body_draft.set_child_cell(|b| &b.body, Some(compound.publish_derived()));
        let body = body_draft.publish_ref();
        let cls_scope = cls.scope.handle().map(|s| self.arena_.own_graph(s));
        cpp_try!(self.define_function(
            function,
            function_ref.base.r#type.get(),
            Some(parameters),
            Some(body),
            cls_scope,
            cls_scope,
        ));
        Ok(true)
    }

    fn comparison_object(
        &self,
        function: &FunctionEntity,
        index: u32,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        if function.member.get() && index == 0 {
            let mut self_expr = cpp_try!(
                self.arena_
                    .as_discard_arena()
                    .alloc_zeroed::<KeywordLiteralExpr>()
            );
            self_expr.set(|e| &e.base_.kind, ExprKind::KeywordLiteral);
            self_expr.set(|e| &e.base_.location, location);
            self_expr.set(|e| &e.keyword, TokenKind::KW_THIS);
            let self_node = self_expr.publish_derived().upcast();
            let mut object = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>());
            object.set(|e| &e.base_.kind, ExprKind::Unary);
            object.set(|e| &e.base_.location, location);
            object.set(|e| &e.op, TokenKind::OP_STAR);
            object.set_child(|e| &e.operand, Some(self_node));
            let object = object.publish_derived().upcast();
            cpp_try!(self.typed(Some(object), scope));
            return Ok(object);
        }
        let mut object = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>());
        object.set(|e| &e.base_.kind, ExprKind::Id);
        object.set(|e| &e.base_.location, location);
        let key = cpp_try!(
            self.special_key_ref(if function.member.get() || index == 0 {
                c"__comparison_left"
            } else {
                c"__comparison_right"
            })
        );
        let name = cpp_try!(self.implicit_name(Some(key), location));
        object.set_ref(|e| &e.name, Some(name));
        let object = object.publish_derived().upcast();
        cpp_try!(self.typed(Some(object), scope));
        Ok(object)
    }

    fn comparison_elements(
        &self,
        (function, ty): (ArenaNode<'a, FunctionEntity>, &'a Type),
        (left, right): (Node<'a, Expr>, Node<'a, Expr>),
        (scope, statements): (ArenaNode<'a, Scope>, &mut Vec<Node<'a, Stmt>>),
        location: u32,
        (category, eligible, nothrow): (&mut u8, &mut bool, &mut bool),
        depth: u32,
    ) -> Result<(), AnalyzerFailure> {
        if ty.is_reference()
            || ty
                .unqualified_type()
                .class_entity()
                .is_some_and(|class| class.key.get() == TokenKind::KW_UNION)
        {
            function.as_ref().deleted.set(true);
            return Ok(());
        }
        if ty.kind == TypeKind::Array {
            let mut spelling = cpp_try!(decimal::unsigned(u64::from(depth)));
            cpp_try!(spelling.insert_prefix(b"__comparison_index"));
            let index = cpp_try!(self.identifiers_.intern_bytes(spelling.as_bytes()));
            let mut declaration =
                cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<SimpleDecl>());
            declaration.set(|d| &d.base_.kind, DeclKind::Simple);
            declaration.set(|d| &d.base_.location, location);
            let mut specs = cpp_try!(self.arena_.alloc_zeroed_draft_slice::<DeclSpecifier>(2));
            for (i, spec) in specs.iter_mut().enumerate() {
                spec.update_tagged_head(
                    |s| &s.head,
                    |h| {
                        h.kind = DeclSpecKind::Keyword;
                        h.keyword = if i == 0 {
                            TokenKind::KW_UNSIGNED
                        } else {
                            TokenKind::KW_LONG
                        };
                    },
                );
            }
            declaration.set_list(|d| &d.specifiers, specs.publish());
            let mut init = DraftVal::<'a, InitDeclarator>::zeroed();
            let mut declarator =
                cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<Declarator>());
            declarator.set(|d| &d.location, location);
            let name = cpp_try!(self.implicit_name(Some(index), location));
            declarator.set_ref(|d| &d.name, Some(name));
            init.set_ref(|i| &i.declarator, Some(declarator.publish_ref()));
            let mut initializer =
                cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<Initializer>());
            initializer.set(|i| &i.location, location);
            initializer.set(|i| &i.kind, InitializerKind::Assign);
            let ulong = self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .must();
            let zero = cpp_try!(self.implicit_constant(ulong, 0, location));
            initializer.set_child(|i| &i.expression, Some(zero));
            init.set_ref(|i| &i.initializer, Some(initializer.publish_ref()));
            let init_slice = cpp_try!(self.arena_.alloc_draft_slice_with(1, |_| init.draft_copy()));
            declaration.set_list(|d| &d.declarators, init_slice.publish());
            let declaration_node = declaration.publish_derived().upcast();
            let use_index = || -> Result<Node<'a, Expr>, AnalyzerFailure> {
                let mut expr = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>());
                expr.set(|e| &e.base_.kind, ExprKind::Id);
                expr.set(|e| &e.base_.location, location);
                let name = cpp_try!(self.implicit_name(Some(index), location));
                expr.set_ref(|e| &e.name, Some(name));
                Ok(expr.publish_derived().upcast())
            };
            let mut objects = [left, right];
            for object in &mut objects {
                let mut element = cpp_try!(
                    self.arena_
                        .as_discard_arena()
                        .alloc_zeroed::<SubscriptExpr>()
                );
                element.set(|e| &e.base_.kind, ExprKind::Subscript);
                element.set(|e| &e.base_.location, location);
                element.set_child(|e| &e.base, Some(*object));
                element.set_child(|e| &e.index, Some(cpp_try!(use_index())));
                *object = element.publish_derived().upcast();
            }
            let mut elements = Vec::new();
            cpp_try!(self.comparison_elements(
                (function, ty.element_type().must()),
                (objects[0], objects[1]),
                (scope, &mut elements),
                location,
                (category, eligible, nothrow),
                depth.wrapping_add(1),
            ));
            let mut loop_stmt = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<ForStmt>());
            loop_stmt.set(|s| &s.base_.kind, StmtKind::For);
            loop_stmt.set(|s| &s.base_.location, location);
            loop_stmt.set_child(|s| &s.init_declaration, Some(declaration_node));
            let mut cond = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<Condition>());
            let bound = cpp_try!(self.implicit_constant(ulong, ty.bound, location));
            let index_expr = cpp_try!(use_index());
            let cmp = cpp_try!(binary_expr(
                self,
                TokenKind::OP_LT,
                index_expr,
                bound,
                location,
            ));
            cond.set_child(|c| &c.expression, Some(cmp));
            loop_stmt.set_ref(|s| &s.condition, Some(cond.publish_ref()));
            let mut increment =
                cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>());
            increment.set(|e| &e.base_.kind, ExprKind::Unary);
            increment.set(|e| &e.base_.location, location);
            increment.set(|e| &e.op, TokenKind::OP_INC);
            increment.set_child(|e| &e.operand, Some(cpp_try!(use_index())));
            loop_stmt.set_child(|s| &s.iteration, Some(increment.publish_derived().upcast()));
            let mut block = cpp_try!(
                self.arena_
                    .as_discard_arena()
                    .alloc_zeroed::<CompoundStmt>()
            );
            block.set(|s| &s.base_.kind, StmtKind::Compound);
            block.set(|s| &s.base_.location, location);
            let items = cpp_try!(self.arena_.as_discard_arena().copy_child_slice(&elements));
            block.set_located_child_list(|s| &s.items, items);
            loop_stmt.set_child(|s| &s.body, Some(block.publish_derived().upcast()));
            cpp_try!(vector::push(
                statements,
                loop_stmt.publish_derived().upcast()
            ));
            return Ok(());
        }
        self.comparison_scalar(
            function,
            ty,
            (left, right),
            (scope, statements),
            location,
            (category, eligible, nothrow),
        )
    }

    #[inline(never)]
    pub(super) fn analyze_comparison_body(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        body: Node<'a, CompoundStmt>,
        scope: ArenaNode<'a, Scope>,
        declared_constexpr: bool,
    ) -> Result<(), AnalyzerFailure> {
        let substitution = SoftSubstitution::new(self);
        let throws_before = self.potentially_throwing_.get();
        let function_ref = function.as_ref();
        if !function_ref.deleted.get() {
            cpp_try!(self.compound(body, scope, true, false));
        }
        function_ref
            .deleted
            .set(function_ref.deleted.get() || substitution.failed());
        let body_ref = body.get();
        // Template patterns and type-only analysis have no synthesized return expression.
        if !function_ref.deleted.get()
            && !body_ref.items.is_empty()
            && function_ref.operator_token.get() != TokenKind::OP_EQ
            && function_ref.operator_token.get() != TokenKind::OP_SPACESHIP
        {
            let equivalent = body_ref
                .items
                .iter()
                .next()
                .must()
                .cast::<ValueStmt>()
                .get()
                .value
                .get()
                .must();
            function_ref
                .deleted
                .set(equivalent.facts.get().is_none_or(|facts| {
                    facts.flags() & kRewrittenComparison == 0
                        || facts.r#type.ptr().cast_const()
                            != self.types_.fundamental(FundamentalType::Bool)
                }));
        }
        if !function_ref.exception_spec.get() {
            function_ref
                .nothrow
                .set(self.potentially_throwing_.get() == throws_before);
        }
        let mut eligible = true;
        let mut used = function_ref.demands.get();
        while let Some(demand) = used {
            let target = demand.function.get().must();
            eligible = eligible
                && (!demand.call.get() || target.is_constexpr.get() || target.trivial.get());
            used = demand.next.get();
        }
        let fn_type = function_ref.base.r#type.get().must();
        for &param in fn_type.param_list() {
            eligible = eligible && cpp_try!(self.literal_type(param));
        }
        eligible =
            eligible && cpp_try!(self.literal_type(fn_type.canonical_type().element_type().must()));
        function_ref
            .is_constexpr
            .set(declared_constexpr || eligible);
        cpp_try!(self.record_function_exception_type(function));
        Ok(())
    }

    fn implicit_comparison_equality(
        &self,
        source: ArenaNode<'a, FunctionEntity>,
        cls: &'a ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let equal = cpp_try!(self.operator_key(TokenKind::OP_EQ)).must();
        let cls_scope = cls.scope.get().must();
        let existing = self.names_.find(cls_scope, equal);
        if existing.is_some_and(|entry| entry.functions.is_some())
            || self.names_.friends(cls_scope, equal).is_some()
        {
            return Ok(());
        }
        let source_ref = source.as_ref();
        let original = source_ref.base.r#type.get().must().canonical_type();
        let boolean = self.types_.fundamental_ref(FundamentalType::Bool).must();
        let ty = cpp_try!(self.types_.function(
            boolean,
            original.param_list(),
            false,
            original.function_cv,
            original.r#ref,
        ));
        let function = cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            Some(equal),
            source.get_same_link(|f| &f.base.owner),
            Some(ty),
        ));
        let function_ref = function.as_ref();
        function.set_cstr_link(|f| &f.label, Some(BorrowedCStr::new(c"operator==")));
        let sig = cpp_try!(self.signature_of(ty));
        function.set_link_ref(|f| &f.signature, Some(sig));
        function_ref.member.set(source_ref.member.get());
        function_ref.is_virtual.set(source_ref.is_virtual.get());
        function_ref.is_constexpr.set(source_ref.is_constexpr.get());
        function_ref
            .is_consteval()
            .set(source_ref.is_consteval().get());
        function_ref
            .internal_linkage
            .set(source_ref.internal_linkage.get());
        function_ref.is_operator.set(true);
        function_ref.operator_token.set(TokenKind::OP_EQ);
        source.copy_same_link(|f| &f.befriending, function, |f| &f.befriending);
        let constraint = self.function_constraint_index_.find(source.as_ptr().cast());
        if constraint != PointerMap::kMissing {
            cpp_try!(
                self.function_constraint_index_
                    .set(function.as_ptr().cast(), constraint)
            );
        }
        let binding = cpp_try!(self.new_binding_node(
            BindingKind::Function,
            Some(equal),
            Some(function.upcast()),
            Some(ty),
        ));
        let binding_ref = binding.as_ref();
        binding.set_cstr_link(
            |b| &b.label,
            function_ref.label.as_cstr().map(BorrowedCStr::new),
        );
        Binding::set_invisible(binding_ref, !function_ref.member.get());
        cpp_try!(self.declare_in(function.get_same_link(|f| &f.base.owner).must(), binding,));
        if function_ref.member.get() {
            let entry = self
                .names_
                .find(cls_scope, source_ref.base.name.borrow().must());
            let mut node = entry
                .and_then(|entry| entry.functions)
                .map(ArenaNode::as_ref);
            while let Some(candidate) = node {
                let source_binding = candidate.binding.get().must();
                if source_binding.entity.ptr() == source.as_ptr().cast() {
                    binding_ref.access.set(source_binding.access.get());
                }
                node = candidate.next.get();
            }
        } else {
            cpp_try!(self.names_.befriend(cls_scope, binding));
        }
        cpp_try!(self.default_comparison(function, true, location));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn comparison_body(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        body: Node<'a, CompoundStmt>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let function_ref = function.as_ref();
        let cls = if function_ref.member.get() {
            function_ref
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must()
        } else {
            function_ref.befriending.get().must().entity.get().must()
        };
        let mut statements = Vec::<Node<'a, Stmt>>::new();
        let location = body.get().base_.location;
        if function_ref.operator_token.get() == TokenKind::OP_SPACESHIP {
            cpp_try!(self.implicit_comparison_equality(function, cls, location));
        }
        let mut category = 0u8;
        let mut eligible = true;
        let mut nothrow = true;
        if function_ref.operator_token.get() != TokenKind::OP_EQ
            && function_ref.operator_token.get() != TokenKind::OP_SPACESHIP
        {
            let mut result = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<ValueStmt>());
            result.set(|s| &s.base_.kind, StmtKind::Return);
            result.set(|s| &s.base_.location, location);
            let right = cpp_try!(self.comparison_object(function_ref, 1, scope, location));
            let left = cpp_try!(self.comparison_object(function_ref, 0, scope, location));
            let value = cpp_try!(binary_expr(
                self,
                function_ref.operator_token.get(),
                left,
                right,
                location,
            ));
            result.set_child(|s| &s.value, Some(value));
            let statement = result.publish_derived().upcast();
            let items = cpp_try!(
                self.arena_
                    .as_discard_arena()
                    .copy_child_slice(&[statement])
            );
            self.arena_
                .set_ast_located_child_list(body, |c| &c.items, items);
            return Ok(());
        }
        let constant = function_ref.member.get()
            || function_ref
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[0]
                .is_reference();
        function_ref
            .deleted
            .set(cls.key.get() == TokenKind::KW_UNION);
        let mut base = cls.bases.get();
        while let Some(current) = base {
            let base_ty = current.entity().r#type.get().must();
            let mut objects: [Option<Node<'a, Expr>>; 2] = [None, None];
            for (i, object) in objects.iter_mut().enumerate() {
                let mut cast = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<CastExpr>());
                cast.set(|e| &e.base_.kind, ExprKind::Cast);
                cast.set(|e| &e.base_.location, location);
                cast.set(|e| &e.cast, TokenKind::KW_STATIC_CAST);
                let operand =
                    cpp_try!(self.comparison_object(function_ref, i as u32, scope, location));
                cast.set_child(|e| &e.operand, Some(operand));
                let cast_node = cast.publish_derived().upcast();
                let ty = cpp_try!(
                    self.types_
                        .qualified(base_ty, if constant { kConst } else { 0 })
                );
                let facts =
                    cpp_try!(self.new_facts_node(cast_node, Some(ty), ValueCategory::LValue));
                facts.set_flags(kImplicit | kBaseCast | kReferenceCast);
                let ref_ty = cpp_try!(self.types_.reference(ty, false));
                facts.set_tagged_p2(|f| &f.data, Some(ref_ty));
                *object = Some(cast_node);
            }
            let ty = cpp_try!(
                self.types_
                    .qualified(base_ty, if constant { kConst } else { 0 })
            );
            cpp_try!(self.comparison_elements(
                (function, ty),
                (objects[0].must(), objects[1].must()),
                (scope, &mut statements),
                location,
                (&mut category, &mut eligible, &mut nothrow),
                0,
            ));
            base = current.next.get();
        }
        let mut member = cls.members.get();
        while let Some(current) = member {
            let variable = current.variable.get().must();
            let Some(var_name) = variable.name.borrow() else {
                let object = ClassOfRef(variable.r#type.get().must());
                function_ref.deleted.set(
                    function_ref.deleted.get()
                        || object.is_some_and(|o| o.key.get() == TokenKind::KW_UNION),
                );
                member = current.next.get();
                continue;
            };
            let mut objects: [Option<Node<'a, Expr>>; 2] = [None, None];
            for (i, object) in objects.iter_mut().enumerate() {
                let mut access =
                    cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<MemberExpr>());
                access.set(|e| &e.base_.kind, ExprKind::Member);
                access.set(|e| &e.base_.location, location);
                access.set(|e| &e.op, TokenKind::OP_DOT);
                let obj = cpp_try!(self.comparison_object(function_ref, i as u32, scope, location));
                access.set_link_node(|e| &e.base, Some(obj));
                let name = cpp_try!(self.implicit_name(Some(var_name), location));
                access.set_ref(|e| &e.member, Some(name));
                *object = Some(access.publish_derived().upcast());
            }
            let is_mutable = current
                .variable
                .get_as::<VariableEntity>()
                .is_some_and(|v| v.is_mutable.get());
            let cv = if constant && !is_mutable { kConst } else { 0 };
            let ty = cpp_try!(self.types_.qualified(variable.r#type.get().must(), cv));
            cpp_try!(self.comparison_elements(
                (function, ty),
                (objects[0].must(), objects[1].must()),
                (scope, &mut statements),
                location,
                (&mut category, &mut eligible, &mut nothrow),
                0,
            ));
            member = current.next.get();
        }
        if function_ref.deleted.get() {
            return Ok(());
        }
        let mut result = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<ValueStmt>());
        result.set(|s| &s.base_.kind, StmtKind::Return);
        result.set(|s| &s.base_.location, location);
        if function_ref.operator_token.get() == TokenKind::OP_SPACESHIP {
            let mut result_type = function_ref
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            if self.holds_auto(Some(result_type)) {
                let Some(cls) = cpp_try!(self.comparison_category(u32::from(category), location))
                else {
                    return Ok(());
                };
                let cls_ty = cls.base.r#type.get().must();
                cpp_try!(self.deduce_function_result(function, cls_ty));
                self.update_body(|body| {
                    body.result = Some(cls_ty);
                    body.deduce_result = false;
                    body.placeholder = None;
                });
                result_type = cls_ty;
            }
            let Some(result_class) = cpp_try!(self.comparison_category(0, location)) else {
                function_ref.deleted.set(true);
                return Ok(());
            };
            let value = cpp_try!(self.comparison_value(result_class, b"equal", scope, location));
            let cast = cpp_try!(self.comparison_cast(value, result_type, location));
            result.set_child(|s| &s.value, Some(cast));
        } else {
            let boolean = self.types_.fundamental_ref(FundamentalType::Bool).must();
            let one = cpp_try!(self.implicit_constant(boolean, 1, location));
            result.set_child(|s| &s.value, Some(one));
        }
        let fn_type = function_ref.base.r#type.get().must();
        eligible =
            eligible && cpp_try!(self.literal_type(fn_type.canonical_type().element_type().must()));
        for &param in fn_type.param_list() {
            eligible = eligible && cpp_try!(self.literal_type(param));
        }
        function_ref
            .is_constexpr
            .set(function_ref.is_constexpr.get() || eligible);
        if !function_ref.exception_spec.get() {
            function_ref.nothrow.set(nothrow);
        }
        cpp_try!(vector::push(
            &mut statements,
            result.publish_derived().upcast()
        ));
        let items = cpp_try!(self.arena_.as_discard_arena().copy_child_slice(&statements));
        self.arena_
            .set_ast_located_child_list(body, |c| &c.items, items);
        Ok(())
    }
}

fn copy_subobject_use<'a>(
    analyzer: &Analyzer<'a>,
    source: Node<'a, Expr>,
) -> Result<Node<'a, Expr>, AnalyzerFailure> {
    let result: Node<'a, Expr> = match source.kind {
        ExprKind::Id => {
            let copy = cpp_try!(
                analyzer
                    .arena_
                    .as_discard_arena()
                    .copy_node(source.cast::<IdExpr>())
            );
            copy.publish_derived().upcast()
        }
        ExprKind::KeywordLiteral => {
            let copy = cpp_try!(
                analyzer
                    .arena_
                    .as_discard_arena()
                    .copy_node(source.cast::<KeywordLiteralExpr>())
            );
            copy.publish_derived().upcast()
        }
        ExprKind::Cast => {
            let src = source.cast::<CastExpr>();
            let mut cast = cpp_try!(analyzer.arena_.as_discard_arena().copy_node(src));
            let operand = cpp_try!(copy_subobject_use(analyzer, src.get().operand.get().must(),));
            cast.set_child(|c| &c.operand, Some(operand));
            cast.publish_derived().upcast()
        }
        ExprKind::Unary => {
            let src = source.cast::<UnaryExpr>();
            let mut unary = cpp_try!(analyzer.arena_.as_discard_arena().copy_node(src));
            let operand = cpp_try!(copy_subobject_use(analyzer, src.get().operand.get().must(),));
            unary.set_child(|u| &u.operand, Some(operand));
            unary.publish_derived().upcast()
        }
        ExprKind::Member => {
            let src = source.cast::<MemberExpr>();
            let mut member = cpp_try!(analyzer.arena_.as_discard_arena().copy_node(src));
            let base = cpp_try!(copy_subobject_use(analyzer, src.get().base.node().must(),));
            member.set_link_node(|m| &m.base, Some(base));
            member.publish_derived().upcast()
        }
        ExprKind::Subscript => {
            let src = source.cast::<SubscriptExpr>();
            let mut element = cpp_try!(analyzer.arena_.as_discard_arena().copy_node(src));
            let base = cpp_try!(copy_subobject_use(analyzer, src.get().base.get().must(),));
            let index = cpp_try!(copy_subobject_use(analyzer, src.get().index.get().must(),));
            element.set_child(|s| &s.base, Some(base));
            element.set_child(|s| &s.index, Some(index));
            element.publish_derived().upcast()
        }
        _ => {
            return Err(AnalyzerFailure::Internal(cpp_try!(
                InternalError::from_cstr(
                    c"unexpected implied comparison subobject",
                    InternalError::kNoLocation
                )
            )));
        }
    };
    if let Some(src_facts) = source.get().facts.get()
        && src_facts.flags() & kImplicit != 0
    {
        let mut snap = src_facts.snapshot();
        snap.set_identity_link(|f| &f.conversion, None);
        let facts = cpp_try!(analyzer.arena_.alloc_draft(snap));
        analyzer
            .arena_
            .set_ast_link(result, |e| &e.facts, Some(facts.as_ref()));
    } else {
        analyzer.arena_.set_ast_link(result, |e| &e.facts, None);
    }
    Ok(result)
}

impl<'a> Analyzer<'a> {
    fn comparison_cast(
        &self,
        operand: Option<Node<'a, Expr>>,
        ty: &'a Type,
        location: u32,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let mut type_operand = cpp_try!(
            self.arena_
                .as_discard_arena()
                .alloc_zeroed::<KeywordLiteralExpr>()
        );
        type_operand.set(|e| &e.base_.kind, ExprKind::KeywordLiteral);
        type_operand.set(|e| &e.base_.location, location);
        type_operand.set(|e| &e.keyword, TokenKind::KW_NULLPTR);
        let type_operand = type_operand.publish_derived().upcast();
        let facts = cpp_try!(self.new_facts_node(type_operand, Some(ty), ValueCategory::PRValue));
        facts.set_flags(kImplicit);
        let mut specifier = DraftVal::<'a, DeclSpecifier>::zeroed();
        specifier.update_tagged_head(|s| &s.head, |h| h.kind = DeclSpecKind::Decltype);
        specifier.set_tagged_n2(|s| &s.head, Some(type_operand));
        let mut cast = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<CastExpr>());
        cast.set(|e| &e.base_.kind, ExprKind::Cast);
        cast.set(|e| &e.base_.location, location);
        cast.set(|e| &e.cast, TokenKind::KW_STATIC_CAST);
        let mut type_id = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<TypeId>());
        type_id.set(|t| &t.location, location);
        let spec_slice = cpp_try!(
            self.arena_
                .alloc_draft_slice_with(1, |_| specifier.draft_copy())
        );
        type_id.set_list_cell(|t| &t.specifiers, spec_slice.publish());
        cast.set_ref(|e| &e.r#type, Some(type_id.publish_ref()));
        cast.set_child(|e| &e.operand, operand);
        Ok(cast.publish_derived().upcast())
    }
}

#[derive(Clone, Copy)]
pub(super) struct ShapeExpr<'a>(Option<Node<'a, Expr>>);

#[derive(Clone, Copy)]
pub(super) struct ShapeType<'a>(&'a Type);

pub(super) struct ShapeCategory<'a> {
    identity: Option<&'a ClassEntity>,
    pub(super) spelling: &'a [u8],
}

pub(super) struct ComparisonShape<'d, 'a> {
    analyzer: &'d Analyzer<'a>,
    function: ArenaNode<'a, FunctionEntity>,
    ty: &'a Type,
    left: Node<'a, Expr>,
    right: Node<'a, Expr>,
    scope: ArenaNode<'a, Scope>,
    statements: &'d mut Vec<Node<'a, Stmt>>,
    location: u32,
}

impl ShapeExpr<'_> {
    pub(super) fn present(self) -> bool {
        self.0.is_some()
    }
}

impl<'d, 'a> ComparisonShape<'d, 'a> {
    pub(super) fn operator(&self) -> TokenKind {
        self.function.as_ref().operator_token.get()
    }

    pub(super) fn delete(&self) {
        self.function.as_ref().deleted.set(true);
    }

    pub(super) fn declared(&self) -> ShapeType<'a> {
        ShapeType(
            self.function
                .as_ref()
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must(),
        )
    }

    pub(super) fn inferred(&self, declared: ShapeType<'a>) -> bool {
        self.analyzer.holds_auto(Some(declared.0))
    }

    pub(super) fn category(&self, ty: ShapeType<'a>) -> ShapeCategory<'a> {
        let identity = ClassOfRef(ty.0);
        let spelling = identity
            .and_then(|class| class.base.name.borrow())
            .map_or(&b""[..], |id| id.spelling_cstr().to_bytes());
        ShapeCategory { identity, spelling }
    }

    pub(super) fn is_standard(
        &self,
        rank: u32,
        category: &ShapeCategory<'_>,
    ) -> Result<bool, AnalyzerFailure> {
        let found = cpp_try!(self.analyzer.comparison_category(rank, self.location));
        Ok(match (found, category.identity) {
            (Some(a), Some(b)) => ptr::eq(a, b),
            (None, None) => true,
            _ => false,
        })
    }

    pub(super) fn value(
        &self,
        category: &ShapeCategory<'a>,
        name: &[u8],
    ) -> Result<ShapeExpr<'a>, AnalyzerFailure> {
        let Some(identity) = category.identity else {
            return Ok(ShapeExpr(None));
        };
        let expr =
            cpp_try!(
                self.analyzer
                    .comparison_value(identity, name, self.scope, self.location)
            );
        Ok(ShapeExpr(expr))
    }

    pub(super) fn choice(
        &self,
        op: TokenKind,
        reverse: bool,
        yes: ShapeExpr<'a>,
        no: ShapeExpr<'a>,
    ) -> Result<ShapeExpr<'a>, AnalyzerFailure> {
        let analyzer = self.analyzer;
        let (location, left, right) = (self.location, self.left, self.right);
        let mut compare = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<BinaryExpr>()
        );
        compare.set(|e| &e.base_.kind, ExprKind::Binary);
        compare.set(|e| &e.base_.location, location);
        compare.set(|e| &e.op, op);
        let lhs = cpp_try!(copy_subobject_use(
            analyzer,
            if reverse { right } else { left }
        ));
        let rhs = cpp_try!(copy_subobject_use(
            analyzer,
            if reverse { left } else { right }
        ));
        compare.set_child(|e| &e.left, Some(lhs));
        compare.set_child(|e| &e.right, Some(rhs));
        let compare_node = compare.publish_derived().upcast();
        let mut condition = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<ConditionalExpr>()
        );
        condition.set(|e| &e.base_.kind, ExprKind::Conditional);
        condition.set(|e| &e.base_.location, location);
        condition.set_child(|e| &e.condition, Some(compare_node));
        condition.set_child(|e| &e.then_expr, yes.0);
        condition.set_child(|e| &e.else_expr, no.0);
        Ok(ShapeExpr(Some(condition.publish_derived().upcast())))
    }

    pub(super) fn binary(&self) -> Result<ShapeExpr<'a>, AnalyzerFailure> {
        let expr = cpp_try!(binary_expr(
            self.analyzer,
            self.operator(),
            self.left,
            self.right,
            self.location,
        ));
        Ok(ShapeExpr(Some(expr)))
    }

    pub(super) fn probe(
        &self,
        eligible: &mut bool,
        nothrow: &mut bool,
    ) -> Result<Option<ShapeType<'a>>, AnalyzerFailure> {
        let analyzer = self.analyzer;
        let (function, ty, scope, location) =
            (self.function.as_ref(), self.ty, self.scope, self.location);
        let op0 = cpp_try!(analyzer.arena_.as_discard_arena().alloc_zeroed::<IdExpr>());
        let op1 = cpp_try!(analyzer.arena_.as_discard_arena().alloc_zeroed::<IdExpr>());
        let mut probe = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<BinaryExpr>()
        );
        probe.set(|e| &e.base_.kind, ExprKind::Binary);
        probe.set(|e| &e.base_.location, location);
        probe.set(|e| &e.op, function.operator_token.get());
        let mut operands: [Option<Node<'a, Expr>>; 2] = [None, None];
        for (i, mut operand) in [op0, op1].into_iter().enumerate() {
            operand.set(|e| &e.base_.kind, ExprKind::Id);
            operand.set(|e| &e.base_.location, location);
            let key = cpp_try!(analyzer.special_key_ref(c"__comparison_operand"));
            let name = cpp_try!(analyzer.implicit_name(Some(key), location));
            operand.set_ref(|e| &e.name, Some(name));
            let node = operand.publish_derived().upcast();
            let facts = cpp_try!(analyzer.new_facts_node(node, Some(ty), ValueCategory::LValue));
            facts.set_flags(kImplicit);
            operands[i] = Some(node);
        }
        probe.set_child(|e| &e.left, operands[0]);
        probe.set_child(|e| &e.right, operands[1]);
        let probe_node = probe.publish_derived().upcast();
        let mut result_type: Option<&'a Type> = None;
        {
            let substitution = SoftSubstitution::new(analyzer);
            let saved_throwing = analyzer.potentially_throwing_.get();
            analyzer
                .unevaluated_
                .set(analyzer.unevaluated_.get().wrapping_add(1));
            let result = cpp_try!(analyzer.typed(Some(probe_node), scope));
            analyzer
                .unevaluated_
                .set(analyzer.unevaluated_.get().wrapping_sub(1));
            analyzer.potentially_throwing_.set(saved_throwing);
            if let Some(result) = result
                && !substitution.failed()
            {
                result_type = result.r#type.get();
                if result.flags() & kOperatorCall != 0 {
                    let selected = result.entity.get_as::<FunctionEntity>().must();
                    *eligible = *eligible && selected.is_constexpr.get();
                    *nothrow = *nothrow && selected.nothrow.get();
                }
            }
        }
        Ok(result_type.map(ShapeType))
    }

    pub(super) fn cast(
        &self,
        operand: ShapeExpr<'a>,
        declared: ShapeType<'a>,
    ) -> Result<ShapeExpr<'a>, AnalyzerFailure> {
        let cast = cpp_try!(
            self.analyzer
                .comparison_cast(operand.0, declared.0, self.location)
        );
        Ok(ShapeExpr(Some(cast)))
    }

    pub(super) fn emit_spaceship(
        &mut self,
        comparison: ShapeExpr<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer;
        let (statements, location) = (&mut *self.statements, self.location);
        let mut spelling = cpp_try!(decimal::unsigned(statements.len() as u64));
        cpp_try!(spelling.insert_prefix(b"__comparison_result"));
        let name = cpp_try!(analyzer.identifiers_.intern_bytes(spelling.as_bytes()));
        let mut declaration = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<SimpleDecl>()
        );
        declaration.set(|d| &d.base_.kind, DeclKind::Simple);
        declaration.set(|d| &d.base_.location, location);
        let mut spec = DraftVal::<'a, DeclSpecifier>::zeroed();
        spec.update_tagged_head(
            |s| &s.head,
            |h| {
                h.kind = DeclSpecKind::Keyword;
                h.keyword = TokenKind::KW_AUTO;
            },
        );
        let spec_slice = cpp_try!(
            analyzer
                .arena_
                .alloc_draft_slice_with(1, |_| spec.draft_copy())
        );
        declaration.set_list(|d| &d.specifiers, spec_slice.publish());
        let mut init = DraftVal::<'a, InitDeclarator>::zeroed();
        let mut declarator = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<Declarator>()
        );
        declarator.set(|d| &d.location, location);
        let decl_name = cpp_try!(analyzer.implicit_name(Some(name), location));
        declarator.set_ref(|d| &d.name, Some(decl_name));
        init.set_ref(|i| &i.declarator, Some(declarator.publish_ref()));
        let mut initializer = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<Initializer>()
        );
        initializer.set(|i| &i.location, location);
        initializer.set(|i| &i.kind, InitializerKind::Assign);
        initializer.set_child(|i| &i.expression, comparison.0);
        init.set_ref(|i| &i.initializer, Some(initializer.publish_ref()));
        let init_slice = cpp_try!(
            analyzer
                .arena_
                .alloc_draft_slice_with(1, |_| init.draft_copy())
        );
        declaration.set_list(|d| &d.declarators, init_slice.publish());
        let mut statement = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<DeclarationStmt>()
        );
        statement.set(|s| &s.base_.kind, StmtKind::Declaration);
        statement.set(|s| &s.base_.location, location);
        statement.set_child(
            |s| &s.declaration,
            Some(declaration.publish_derived().upcast()),
        );
        cpp_try!(vector::push(
            statements,
            statement.publish_derived().upcast()
        ));
        let use_result = || -> Result<Node<'a, Expr>, AnalyzerFailure> {
            let mut result = cpp_try!(analyzer.arena_.as_discard_arena().alloc_zeroed::<IdExpr>());
            result.set(|e| &e.base_.kind, ExprKind::Id);
            result.set(|e| &e.base_.location, location);
            let id_name = cpp_try!(analyzer.implicit_name(Some(name), location));
            result.set_ref(|e| &e.name, Some(id_name));
            Ok(result.publish_derived().upcast())
        };
        let mut check = cpp_try!(analyzer.arena_.as_discard_arena().alloc_zeroed::<IfStmt>());
        check.set(|s| &s.base_.kind, StmtKind::If);
        check.set(|s| &s.base_.location, location);
        let int = analyzer.types_.fundamental_ref(FundamentalType::Int).must();
        let zero = cpp_try!(analyzer.implicit_constant(int, 0, location));
        zero.facts.get().must().or_flags(kNullLiteral);
        let check_value = cpp_try!(use_result());
        let cond_expr = cpp_try!(binary_expr(
            analyzer,
            TokenKind::OP_NE,
            check_value,
            zero,
            location,
        ));
        check
            .sub_mut(|s| &s.condition)
            .set_child(|c| &c.expression, Some(cond_expr));
        let mut result = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<ValueStmt>()
        );
        result.set(|s| &s.base_.kind, StmtKind::Return);
        result.set(|s| &s.base_.location, location);
        result.set_child(|s| &s.value, Some(cpp_try!(use_result())));
        check.set_child(|s| &s.then_branch, Some(result.publish_derived().upcast()));
        cpp_try!(vector::push(statements, check.publish_derived().upcast()));
        Ok(())
    }

    pub(super) fn emit_equality(
        &mut self,
        comparison: ShapeExpr<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer;
        let (statements, location) = (&mut *self.statements, self.location);
        let mut unequal = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<UnaryExpr>()
        );
        unequal.set(|e| &e.base_.kind, ExprKind::Unary);
        unequal.set(|e| &e.base_.location, location);
        unequal.set(|e| &e.op, TokenKind::OP_LNOT);
        unequal.set_child(|e| &e.operand, comparison.0);
        let mut check = cpp_try!(analyzer.arena_.as_discard_arena().alloc_zeroed::<IfStmt>());
        check.set(|s| &s.base_.kind, StmtKind::If);
        check.set(|s| &s.base_.location, location);
        check
            .sub_mut(|s| &s.condition)
            .set_child(|c| &c.expression, Some(unequal.publish_derived().upcast()));
        let mut result = cpp_try!(
            analyzer
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<ValueStmt>()
        );
        result.set(|s| &s.base_.kind, StmtKind::Return);
        result.set(|s| &s.base_.location, location);
        let boolean = analyzer
            .types_
            .fundamental_ref(FundamentalType::Bool)
            .must();
        let zero = cpp_try!(analyzer.implicit_constant(boolean, 0, location));
        result.set_child(|s| &s.value, Some(zero));
        check.set_child(|s| &s.then_branch, Some(result.publish_derived().upcast()));
        cpp_try!(vector::push(statements, check.publish_derived().upcast()));
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn comparison_scalar(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        ty: &'a Type,
        (left, right): (Node<'a, Expr>, Node<'a, Expr>),
        (scope, statements): (ArenaNode<'a, Scope>, &mut Vec<Node<'a, Stmt>>),
        location: u32,
        (category, eligible, nothrow): (&mut u8, &mut bool, &mut bool),
    ) -> Result<(), AnalyzerFailure> {
        let mut shape = ComparisonShape {
            analyzer: self,
            function,
            ty,
            left,
            right,
            scope,
            statements,
            location,
        };
        super::default_comparison_shapes_cpp::comparison_scalar(
            &mut shape, category, eligible, nothrow,
        )
    }
}
