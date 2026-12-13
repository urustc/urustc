//! Translation of dev/src/sema/analyzer_constexpr.cpp.
#![forbid(unsafe_code)]

use super::aggregates_h::{IsAggregateClass, MemberInitialized};
use super::analysis_records_h::BodyContext;
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_declarations_h::{AliasDecl, Decl, DeclKind, SimpleDecl};
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CallExpr, CastExpr, ConditionalExpr, Expr, ExprKind,
    FunctionalCastExpr, KeywordLiteralExpr, MemberExpr, ParenExpr, SubscriptExpr, UnaryExpr,
};
use super::ast_statements_h::{CompoundStmt, DeclarationStmt, ExpressionStmt, StmtKind};
use super::ast_types_h::{DeclSpecKind, DeclSpecifier, Initializer, InitializerKind};
use super::constant_interpreter_h::ConstantInterpreter;
use super::constant_values_h::{ConstValue, ConstValueDraft};
use super::conversions_cpp::{IsIntegralOrUnscopedEnum, IsScalar};
use super::conversions_h::IsVoid;
use super::entity_records_h::{
    CConstexprSubobjects, ClassEntity, EntityKind, SubobjectMutability, SubobjectValues,
    VariableEntity,
};
use super::expression_facts_h::{ExprFacts, kImmediateValue, kImplicitThis, kUserConverted};
use super::function_records_h::{CopyKind, FunctionEntity, SubobjectInit};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kAtomic, kRestrict, kVolatile};
use super::token_kind_h::{IsComparisonOperatorToken, TokenKind};
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::arena_h::ArenaNode;
use crate::compat::cpp_try;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use std::ptr;

fn UserProvidedMember(function: &FunctionEntity) -> bool {
    !function.implicit.get() && !function.defaulted.get() && !function.deleted.get()
}

fn DefinesType(specifier: &DeclSpecifier) -> bool {
    specifier.kind == DeclSpecKind::Class
        || (specifier.kind == DeclSpecKind::Enum
            && specifier.enum_specifier().is_some_and(|spec| spec.has_body))
}

fn Cxx11ConstexprDeclaration(decl: Node<'_, Decl>) -> bool {
    match decl.kind {
        DeclKind::StaticAssert | DeclKind::UsingDeclaration | DeclKind::UsingDirective => true,
        DeclKind::Alias => {
            let alias = decl.cast::<AliasDecl>();
            let ty = alias.r#type.get().must();
            for specifier in ty.specifiers.iter() {
                if DefinesType(specifier) {
                    return false;
                }
            }
            true
        }
        DeclKind::Simple => {
            let mut is_typedef = false;
            let simple = decl.cast::<SimpleDecl>();
            for specifier in simple.specifiers.iter() {
                if DefinesType(specifier) {
                    return false;
                }
                is_typedef |= specifier.kind == DeclSpecKind::Keyword
                    && specifier.keyword == TokenKind::KW_TYPEDEF;
            }
            is_typedef
        }
        _ => false,
    }
}

fn Cxx11ConstexprHardRequirement(kind: StmtKind) -> bool {
    kind == StmtKind::Switch
        || kind == StmtKind::While
        || kind == StmtKind::Do
        || kind == StmtKind::For
        || kind == StmtKind::RangeFor
}

fn PlanInitializes(init: &SubobjectInit) -> bool {
    if !init.mem_initializer.is_null() || !init.default_initializer.is_null() {
        return true;
    }
    for inner in init.inner_slice() {
        if PlanInitializes(inner) {
            return true;
        }
    }
    false
}

fn ObjectType(mut ty: &Type) -> &Type {
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ty
}

fn ImplicitThis(facts: Option<&ExprFacts>) -> bool {
    let Some(facts) = facts else {
        return false;
    };
    facts.flags() & kImmediateValue == 0
        && (facts.flags() & kImplicitThis != 0
            || (facts.flags() & kUserConverted != 0
                && facts
                    .original()
                    .is_some_and(|original| original.flags() & kImplicitThis != 0)))
}

fn UsesObject(expr: Node<'_, Expr>, depth: u32) -> bool {
    let mut e = expr;
    while e.kind == ExprKind::Paren {
        e = e.cast::<ParenExpr>().get().inner.get();
    }
    if depth > 64 || ImplicitThis(e.facts.get()) {
        return true;
    }
    match e.kind {
        ExprKind::Id
        | ExprKind::Literal
        | ExprKind::Sizeof
        | ExprKind::SizeofPack
        | ExprKind::TypeTrait
        | ExprKind::BuiltinTrait => false,
        ExprKind::KeywordLiteral => e.cast::<KeywordLiteralExpr>().keyword == TokenKind::KW_THIS,
        ExprKind::Binary | ExprKind::Assign => {
            let b = e.cast::<BinaryExpr>().get();
            UsesObject(b.left.get().must(), depth + 1)
                || UsesObject(b.right.get().must(), depth + 1)
        }
        ExprKind::Unary | ExprKind::Postfix => {
            UsesObject(e.cast::<UnaryExpr>().get().operand.get().must(), depth + 1)
        }
        ExprKind::Conditional => {
            let c = e.cast::<ConditionalExpr>().get();
            UsesObject(c.condition.get().must(), depth + 1)
                || UsesObject(c.then_expr.get().must(), depth + 1)
                || UsesObject(c.else_expr.get().must(), depth + 1)
        }
        ExprKind::Subscript => {
            let s = e.cast::<SubscriptExpr>().get();
            UsesObject(s.base.get().must(), depth + 1)
                || UsesObject(s.index.get().must(), depth + 1)
        }
        ExprKind::Member => UsesObject(e.cast::<MemberExpr>().get().base.node().must(), depth + 1),
        ExprKind::Cast => UsesObject(e.cast::<CastExpr>().get().operand.get().must(), depth + 1),
        ExprKind::Call => {
            let c = e.cast::<CallExpr>().get();
            let mut uses = UsesObject(c.callee.node().must(), depth + 1);
            for arg in c.arguments.as_slice() {
                if uses {
                    break;
                }
                uses = UsesObject(arg.get().must(), depth + 1);
            }
            uses
        }
        ExprKind::FunctionalCast | ExprKind::BracedInit => {
            let operands = if e.kind == ExprKind::BracedInit {
                e.cast::<BracedInitList>().get().elements.as_slice()
            } else {
                let c = e.cast::<FunctionalCastExpr>().get();
                if let Some(braced) = c.braced.get() {
                    braced.get().elements.as_slice()
                } else {
                    c.arguments.as_slice()
                }
            };
            let mut uses = false;
            for operand in operands {
                if uses {
                    break;
                }
                uses = UsesObject(operand.get().must(), depth + 1);
            }
            uses
        }
        _ => true,
    }
}

// C++'s automatic guard retains the original owner, including on exceptions.
struct ConstexprQuery<'s, 'a> {
    analyzer: &'s Analyzer<'a>,
}
impl<'s, 'a> ConstexprQuery<'s, 'a> {
    fn new(owner: &'s Analyzer<'a>) -> Self {
        owner
            .constexpr_queries_
            .set(owner.constexpr_queries_.get().wrapping_add(1));
        Self { analyzer: owner }
    }
}
impl Drop for ConstexprQuery<'_, '_> {
    fn drop(&mut self) {
        let next = self.analyzer.constexpr_queries_.get().wrapping_sub(1);
        self.analyzer.constexpr_queries_.set(next);
        if next == 0 {
            self.analyzer.constexpr_members_.clear();
        }
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn literal_type(&self, ty: &'a Type) -> Result<bool, AnalyzerFailure> {
        if ty.is_reference() {
            return Ok(true);
        }
        let mut candidate = ty;
        while let Some(element) = candidate.array_element() {
            candidate = element;
        }
        if self.template_depth_.get() != 0 && self.dependent_type(candidate) {
            return Ok(true);
        }
        if IsVoid(candidate) {
            return Ok(false);
        }
        if IsScalar(candidate) {
            return Ok(true);
        }
        let Some(class) = candidate.unqualified_type().class_entity() else {
            return Ok(true);
        };
        if class.literal_state.get() == 1 || class.literal_state.get() == 3 {
            return Ok(true);
        }
        if class.literal_state.get() == 2 {
            return Ok(false);
        }
        if !cpp_try!(self.require_complete(Some(class))) || class.scope.is_null() {
            return Ok(false);
        }
        class.literal_state.set(3);
        let mut literal = if self.cxx20_.get() {
            cpp_try!(self.constexpr_destructor(Some(class), 0))
        } else {
            class
                .destructor
                .get()
                .is_none_or(|destructor| destructor.trivial.get())
        };
        let mut base = class.bases.get();
        while literal && let Some(current) = base {
            literal = !current.is_virtual.get()
                && cpp_try!(self.literal_type(current.entity().r#type.get().must()));
            base = current.next.get();
        }
        let is_union = class.key.get() == TokenKind::KW_UNION;
        let mut literal_variant = false;
        let mut has_variant = false;
        let mut next_member = class.members.get();
        while literal && let Some(member) = next_member {
            let variable = member.variable.get().must();
            if variable.kind() == EntityKind::Variable {
                let ty = variable.r#type.get().must();
                let eligible = cpp_try!(self.literal_type(ty))
                    && (ty.is_reference() || ObjectType(ty).cv & kVolatile == 0);
                if !is_union {
                    literal = eligible;
                } else {
                    has_variant = true;
                    literal_variant |= eligible;
                    if literal_variant {
                        break;
                    }
                }
            }
            next_member = member.next.get();
        }
        literal = literal && (!is_union || !has_variant || literal_variant);
        if literal
            && !IsAggregateClass(class)
            && !(self.cxx17_.get() && self.graph_.closure_facts_ref(class).is_some())
        {
            let mut has_constexpr = false;
            let entry = self
                .names_
                .find(class.scope.get().must(), self.constructor_key_.get().must());
            let mut node = entry.and_then(|entry| entry.functions).map(|f| f.as_ref());
            while !has_constexpr && let Some(current) = node {
                let constructor = current
                    .binding
                    .get()
                    .must()
                    .entity
                    .get_as::<FunctionEntity>()
                    .must();
                has_constexpr = constructor.copy_kind.get() == CopyKind::None
                    && (constructor.is_constexpr.get()
                        || (!constructor.inherited.is_null()
                            && cpp_try!(self.constexpr_constructor(Some(constructor), 0)))
                        || (constructor.defaulted.get() && {
                            let queried = cpp_try!(self.queried_default_constructor(class));
                            cpp_try!(self.constexpr_constructor(queried, 0))
                        }));
                node = current.next.get();
            }
            if !has_constexpr && !class.user_declared_constructor.get() {
                let queried = cpp_try!(self.queried_default_constructor(class));
                has_constexpr = cpp_try!(self.constexpr_constructor(queried, 0));
            }
            literal = has_constexpr;
        }
        class.literal_state.set(if literal { 1 } else { 2 });
        Ok(literal)
    }

    pub(super) fn present_mutable_subobjects(
        &self,
        mut ty: &'a Type,
        depth: u32,
    ) -> Result<SubobjectMutability, AnalyzerFailure> {
        if ty.is_reference() {
            return Ok(SubobjectMutability::None);
        }
        while ty.kind == TypeKind::Array {
            if ty.bound == 0 {
                return Ok(SubobjectMutability::None);
            }
            ty = ty.element_type().must();
        }
        let Some(cls) = ty.unqualified_type().class_entity() else {
            return Ok(SubobjectMutability::None);
        };
        if cls.mutable_subobject_presence.get() != SubobjectMutability::Unknown {
            return Ok(cls.mutable_subobject_presence.get());
        }
        if depth > Self::kInstantiationDepthLimit || !cpp_try!(self.require_complete(Some(cls))) {
            return Ok(SubobjectMutability::Unknown);
        }
        let mut result = SubobjectMutability::None;
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base
            && result == SubobjectMutability::None
        {
            result = cpp_try!(self.present_mutable_subobjects(
                base.entity().r#type.get().must(),
                depth.wrapping_add(1),
            ));
            next_base = base.next.get();
        }
        let mut next_member = cls.members.get();
        while let Some(member) = next_member
            && result == SubobjectMutability::None
        {
            if let Some(variable) = member.variable.get_as::<VariableEntity>()
                && (!member.bit_field.get() || !variable.base.name.is_null())
            {
                result = if variable.is_mutable.get() {
                    SubobjectMutability::Mutable
                } else {
                    cpp_try!(self.present_mutable_subobjects(
                        variable.base.r#type.get().must(),
                        depth.wrapping_add(1),
                    ))
                };
            }
            next_member = member.next.get();
        }
        if result != SubobjectMutability::Unknown {
            cls.mutable_subobject_presence.set(result);
        }
        Ok(result)
    }

    pub(super) fn mutable_subobjects(
        &self,
        mut ty: &'a Type,
        depth: u32,
    ) -> Result<SubobjectMutability, AnalyzerFailure> {
        if ty.is_reference() {
            return Ok(SubobjectMutability::None);
        }
        while ty.kind == TypeKind::Array {
            if ty.bound == 0 {
                return Ok(SubobjectMutability::None);
            }
            ty = ty.element_type().must();
        }
        let Some(cls) = ty.unqualified_type().class_entity() else {
            return Ok(SubobjectMutability::None);
        };
        if cls.subobject_mutability.get() != SubobjectMutability::Unknown {
            return Ok(cls.subobject_mutability.get());
        }
        if depth > Self::kInstantiationDepthLimit || !cpp_try!(self.require_complete(Some(cls))) {
            return Ok(SubobjectMutability::Unknown);
        }
        let mut result = SubobjectMutability::None;
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base
            && result == SubobjectMutability::None
        {
            result = cpp_try!(
                self.mutable_subobjects(base.entity().r#type.get().must(), depth.wrapping_add(1),)
            );
            next_base = base.next.get();
        }
        let mut next_member = cls.members.get();
        while let Some(member) = next_member
            && result == SubobjectMutability::None
        {
            if let Some(variable) = member.variable.get_as::<VariableEntity>()
                && (!member.bit_field.get() || !variable.base.name.is_null())
            {
                let member_type = variable.base.r#type.get().must();
                if variable.is_mutable.get() {
                    let values =
                        cpp_try!(self.copied_subobject_values(member_type, depth.wrapping_add(1)));
                    if values != SubobjectValues::None {
                        result = if values == SubobjectValues::Unknown {
                            SubobjectMutability::Unknown
                        } else {
                            SubobjectMutability::Mutable
                        };
                    }
                } else {
                    result = cpp_try!(self.mutable_subobjects(member_type, depth.wrapping_add(1)));
                }
            }
            next_member = member.next.get();
        }
        if result != SubobjectMutability::Unknown {
            cls.subobject_mutability.set(result);
        }
        Ok(result)
    }

    pub(super) fn copied_subobject_values(
        &self,
        mut ty: &'a Type,
        depth: u32,
    ) -> Result<SubobjectValues, AnalyzerFailure> {
        if ty.is_reference() {
            return Ok(SubobjectValues::Present);
        }
        while ty.kind == TypeKind::Array {
            if ty.bound == 0 {
                return Ok(SubobjectValues::None);
            }
            ty = ty.element_type().must();
        }
        let Some(cls) = ty.unqualified_type().class_entity() else {
            return Ok(SubobjectValues::Present);
        };
        if cls.subobject_values.get() != SubobjectValues::Unknown {
            return Ok(cls.subobject_values.get());
        }
        if depth > Self::kInstantiationDepthLimit || !cpp_try!(self.require_complete(Some(cls))) {
            return Ok(SubobjectValues::Unknown);
        }
        let mut result = if cls.dynamic.get()
            || (cls.key.get() == TokenKind::KW_UNION && !cls.members.is_null())
        {
            SubobjectValues::Present
        } else {
            SubobjectValues::None
        };
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base
            && result == SubobjectValues::None
        {
            result =
                cpp_try!(self.copied_subobject_values(
                    base.entity().r#type.get().must(),
                    depth.wrapping_add(1),
                ));
            next_base = base.next.get();
        }
        let mut next_member = cls.members.get();
        while let Some(member) = next_member
            && result == SubobjectValues::None
        {
            let entity = member.variable.get().must();
            if entity.kind() == EntityKind::Variable
                && (!member.bit_field.get() || !entity.name.is_null())
            {
                result = cpp_try!(self.copied_subobject_values(
                    entity.r#type.get().must(),
                    depth.wrapping_add(1),
                ));
            }
            next_member = member.next.get();
        }
        if result != SubobjectValues::Unknown {
            cls.subobject_values.set(result);
        }
        Ok(result)
    }

    pub(super) fn constexpr_destructor(
        &self,
        cls: Option<&'a ClassEntity>,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(cls) = cls else {
            return Ok(true);
        };
        if depth > Self::kInstantiationDepthLimit || !cpp_try!(self.require_complete(Some(cls))) {
            return Ok(false);
        }
        let Some(destructor) = cls.destructor.get() else {
            return Ok(true);
        };
        if destructor.trivial.get() {
            return Ok(true);
        }
        if destructor.deleted.get()
            || !(destructor.is_constexpr.get()
                || destructor.implicit.get()
                || destructor.defaulted.get())
            || VirtualBaseCount(cls) != 0
        {
            return Ok(false);
        }
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base {
            if base.is_virtual.get()
                || !cpp_try!(self.constexpr_destructor(Some(base.class()), depth + 1))
            {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        let mut next_member = cls.members.get();
        while let Some(member) = next_member {
            if !cpp_try!(self.constexpr_destructor(
                Self::ObjectClassOf(member.variable.get().must().r#type.get().must(),),
                depth + 1,
            )) {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn constexpr_constructor(
        &self,
        constructor: Option<&'a FunctionEntity>,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(constructor) = constructor else {
            return Ok(false);
        };
        if constructor.deleted.get() {
            return Ok(false);
        }
        if UserProvidedMember(constructor) {
            return Ok(constructor.is_constexpr.get());
        }
        if !constructor.inherited.is_null() {
            return self.constexpr_inheriting(constructor, depth);
        }
        if constructor.copy_kind.get() != CopyKind::None {
            self.constexpr_copy(constructor, depth)
        } else {
            self.constexpr_default(constructor, depth)
        }
    }

    pub(super) fn remember_constexpr(
        &self,
        function: &'a FunctionEntity,
        result: bool,
    ) -> Result<bool, AnalyzerFailure> {
        cpp_try!(
            self.constexpr_members_
                .set(ptr::from_ref(function).cast(), u32::from(result))
        );
        if result
            && function.constructor.get()
            && function.copy_kind.get() == CopyKind::None
            && function
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must()
                .complete
                .get()
            && cpp_try!(
                self.settled_constructor_inits(
                    function.init_slice(),
                    !function.inherited.is_null(),
                )
            )
        {
            cpp_try!(
                self.constexpr_constructor_facts_
                    .set(ptr::from_ref(function).cast(), 1)
            );
        }
        Ok(result)
    }

    pub(super) fn settled_constructor_inits(
        &self,
        inits: &[SubobjectInit],
        initializers: bool,
    ) -> Result<bool, AnalyzerFailure> {
        for init in inits {
            if let Some(inners) = init.inner.as_opt_slice() {
                if !cpp_try!(self.settled_constructor_inits(inners, initializers)) {
                    return Ok(false);
                }
                continue;
            }
            if !init.default_initializer.is_null() {
                if !initializers {
                    continue;
                }
                if !init
                    .member
                    .get()
                    .must()
                    .variable
                    .get_as::<VariableEntity>()
                    .must()
                    .initializer_typed()
                    .get()
                {
                    return Ok(false);
                }
            }
            if let Some(selected) = init.constructor.get()
                && !(if UserProvidedMember(selected) {
                    selected.is_constexpr.get()
                } else {
                    self.constexpr_constructor_facts_
                        .find(ptr::from_ref(selected).cast())
                        != PointerMap::kMissing
                })
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn constexpr_default(
        &self,
        constructor: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !constructor.deleted.get()
            && self
                .constexpr_constructor_facts_
                .find(ptr::from_ref(constructor).cast())
                != PointerMap::kMissing
        {
            return Ok(true);
        }
        let _query = ConstexprQuery::new(self);
        let known = self
            .constexpr_members_
            .find(ptr::from_ref(constructor).cast());
        if known != PointerMap::kMissing {
            Ok(known != 0)
        } else {
            let result = cpp_try!(self.constexpr_default_plan(constructor, depth));
            self.remember_constexpr(constructor, result)
        }
    }

    pub(super) fn constexpr_inheriting(
        &self,
        constructor: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !constructor.deleted.get()
            && self
                .constexpr_constructor_facts_
                .find(ptr::from_ref(constructor).cast())
                != PointerMap::kMissing
        {
            return Ok(true);
        }
        let _query = ConstexprQuery::new(self);
        let known = self
            .constexpr_members_
            .find(ptr::from_ref(constructor).cast());
        if known != PointerMap::kMissing {
            Ok(known != 0)
        } else {
            let result = cpp_try!(self.constexpr_inheriting_plan(constructor, depth));
            self.remember_constexpr(constructor, result)
        }
    }

    pub(super) fn constexpr_copy(
        &self,
        constructor: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let _query = ConstexprQuery::new(self);
        let known = self
            .constexpr_members_
            .find(ptr::from_ref(constructor).cast());
        if known != PointerMap::kMissing {
            Ok(known != 0)
        } else {
            let result = cpp_try!(self.constexpr_copy_plan(constructor, depth));
            self.remember_constexpr(constructor, result)
        }
    }

    pub(super) fn constexpr_assignment(
        &self,
        assignment: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let _query = ConstexprQuery::new(self);
        let known = self
            .constexpr_members_
            .find(ptr::from_ref(assignment).cast());
        if known != PointerMap::kMissing {
            Ok(known != 0)
        } else {
            let result = cpp_try!(self.constexpr_assignment_plan(assignment, depth));
            self.remember_constexpr(assignment, result)
        }
    }

    pub(super) fn constexpr_default_plan(
        &self,
        constructor: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if constructor.deleted.get() || depth > Self::kInstantiationDepthLimit {
            return Ok(false);
        }
        let cls = constructor
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base {
            if base.is_virtual.get() {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        let is_union = cls.key.get() == TokenKind::KW_UNION;
        let mut initialized = 0;
        for init in constructor.init_slice() {
            if !cpp_try!(self.constexpr_default_subobject(init, is_union, &mut initialized, depth,))
            {
                return Ok(false);
            }
        }
        Ok(!is_union || cls.members.is_null() || initialized == 1)
    }

    pub(super) fn constexpr_default_subobject(
        &self,
        init: &'a SubobjectInit,
        variant: bool,
        initialized: &mut u32,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(inners) = init.inner.as_opt_slice() {
            if variant && !MemberInitialized(init.member.get().must()) {
                return Ok(true);
            }
            let anonymous = Self::ObjectClassOf(
                init.member
                    .get()
                    .must()
                    .variable
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            );
            let is_union = anonymous.is_some_and(|cls| cls.key.get() == TokenKind::KW_UNION);
            let mut inner_initialized = 0;
            for inner in inners {
                if !cpp_try!(self.constexpr_default_subobject(
                    inner,
                    is_union || variant,
                    &mut inner_initialized,
                    depth,
                )) {
                    return Ok(false);
                }
            }
            if is_union && !inners.is_empty() && inner_initialized != 1 {
                return Ok(false);
            }
            *initialized = (*initialized).wrapping_add(u32::from(inner_initialized != 0));
            return Ok(true);
        }
        if init.base.is_null()
            && init.member.get().is_none_or(|member| {
                let variable = member.variable.get().must();
                variable.kind() != EntityKind::Variable || variable.name.is_null()
            })
        {
            return Ok(true);
        }
        if !init.default_initializer.is_null() {
            *initialized = (*initialized).wrapping_add(1);
            return Ok(true);
        }
        if variant {
            return Ok(true);
        }
        let ty = if let Some(base) = init.base.get() {
            base.entity().r#type.get().must()
        } else {
            init.member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
        };
        if ty.is_reference() {
            return Ok(false);
        }
        if Self::ObjectClassOf(ty).is_none() {
            return Ok(true);
        }
        *initialized = (*initialized).wrapping_add(1);
        self.constexpr_constructor(init.constructor.get(), depth + 1)
    }

    pub(super) fn constexpr_inheriting_plan(
        &self,
        constructor: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if constructor.deleted.get() || depth > Self::kInstantiationDepthLimit {
            return Ok(false);
        }
        Ok(cpp_try!(self.constexpr_default_plan(constructor, depth))
            && cpp_try!(self.constant_member_initializers(constructor.init_slice(), depth)))
    }

    pub(super) fn constant_member_initializers(
        &self,
        inits: &'a [SubobjectInit],
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        for init in inits {
            if let Some(inners) = init.inner.as_opt_slice() {
                if !cpp_try!(self.constant_member_initializers(inners, depth)) {
                    return Ok(false);
                }
                continue;
            }
            let Some(initializer) = init.default_initializer.get() else {
                continue;
            };
            let Some(member) = init.member.get().must().variable.get_as::<VariableEntity>() else {
                continue;
            };
            if let Some(constructor) = init.constructor.get()
                && !constructor.trivial.get()
                && !cpp_try!(self.constexpr_constructor(Some(constructor), depth + 1))
            {
                return Ok(false);
            }
            if !member.initializer_typed().get() {
                continue;
            }
            let Some(expression) = initializer.expression.get() else {
                continue;
            };
            if UsesObject(expression, 0) {
                continue;
            }
            let mut interpreter = cpp_try!(ConstantInterpreter::new(self));
            let mut value: Option<&'a ConstValue> = None;
            if !cpp_try!(
                interpreter.initialize(member, Some(initializer), &mut value, true, false,)
            ) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn constexpr_copy_plan(
        &self,
        constructor: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if constructor.deleted.get() || depth > Self::kInstantiationDepthLimit {
            return Ok(false);
        }
        if constructor.trivial.get() {
            return Ok(true);
        }
        let cls = constructor
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base {
            if base.is_virtual.get() {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        for init in constructor.init_slice() {
            if let Some(selected) = init.constructor.get()
                && !cpp_try!(self.constexpr_constructor(Some(selected), depth + 1))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn constexpr_assignment_plan(
        &self,
        assignment: &'a FunctionEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !self.cxx14_.get() || assignment.deleted.get() || depth > Self::kInstantiationDepthLimit
        {
            return Ok(false);
        }
        let cls = assignment
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        if !cpp_try!(self.literal_type(cls.base.r#type.get().must())) {
            return Ok(false);
        }
        for init in assignment.init_slice() {
            let Some(selected) = init.constructor.get() else {
                continue;
            };
            let implicit = selected.implicit.get()
                || (selected.defaulted.get() && !selected.is_constexpr.get());
            if if implicit {
                !(selected.trivial.get()
                    || cpp_try!(self.constexpr_assignment(selected, depth + 1)))
            } else {
                !selected.is_constexpr.get()
            } {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn ObjectClassOf(mut ty: &Type) -> Option<&ClassEntity> {
        while let Some(element) = ty.array_element() {
            ty = element;
        }
        ty.unqualified_type().class_entity()
    }

    fn check_cxx11_constexpr_body(
        &self,
        body: Node<'_, CompoundStmt>,
        constructor: bool,
    ) -> Result<(), AnalyzerFailure> {
        let mut returned = false;
        let mut relaxed = false;
        let message = c"a relaxed constexpr function body requires C++14";
        for statement in body.get().items.iter() {
            match statement.kind {
                StmtKind::Return => {
                    let first = !constructor && !returned;
                    returned = true;
                    if first {
                        continue;
                    }
                }
                StmtKind::Expression => {
                    if statement.cast::<ExpressionStmt>().expression.is_null() {
                        continue;
                    }
                }
                StmtKind::Declaration
                    if Cxx11ConstexprDeclaration(
                        statement
                            .cast::<DeclarationStmt>()
                            .get()
                            .declaration
                            .get()
                            .must(),
                    ) =>
                {
                    continue;
                }
                _ => {}
            }
            relaxed = true;
            let suppressible = !Cxx11ConstexprHardRequirement(statement.kind);
            let location = statement.location;
            let allowed = if let Some(positions) = self.source_positions() {
                positions.allow_cxx_extension(location, 14, message, suppressible)?
            } else {
                false
            };
            if !allowed {
                return Err(self.error(location, Message::new(message)));
            }
        }
        if !constructor && !returned && !relaxed {
            return Err(self.error(
                body.base_.location,
                Message::new(c"a C++11 constexpr function requires a return statement"),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_constexpr_function(
        &self,
        function: &'a FunctionEntity,
        ty: &'a Type,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if self.cxx17_.get()
            && self
                .with_body_ref(|body| {
                    body.lambda.is_some()
                        && body
                            .function
                            .is_some_and(|current| ptr::eq(current, function))
                })
                .unwrap_or(false)
        {
            return Ok(());
        }
        if !function.is_constexpr.get()
            || function.instantiated.get()
            || function.deleted.get()
            || function.templated.get()
            || function.base.owner.get().is_some_and(|owner| {
                owner.kind == ScopeKind::Class
                    && (Self::templated_class(Some(owner)) || Self::WithinInstance(Some(owner)))
            })
        {
            return Ok(());
        }
        if self.strict_cxx11_.get()
            && !function.defaulted.get()
            && let Some(body) = function.body.borrow().and_then(|body| body.body.get())
        {
            self.check_cxx11_constexpr_body(body, function.constructor.get())?;
        }
        if self.cxx20_.get() && function.destructor.get() {
            if !cpp_try!(
                self.constexpr_destructor(
                    function
                        .base
                        .owner
                        .get()
                        .must()
                        .entity
                        .get_as::<ClassEntity>(),
                    0,
                )
            ) {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a constexpr destructor requires constexpr subobject destruction",
                    ),
                ));
            }
            return Ok(());
        }
        let canonical = ty.canonical_type();
        if !function.constructor.get() {
            let return_type = canonical.element_type().must();
            if !cpp_try!(self.literal_type(return_type))
                && !(self.cxx14_.get() && IsVoid(return_type))
            {
                return Err(self.error(
                    location,
                    Message::new(c"a constexpr function's return type is not a literal type"),
                ));
            }
        }
        for &param in canonical.param_list() {
            if !cpp_try!(self.literal_type(param)) {
                return Err(self.error(
                    location,
                    Message::new(c"a constexpr function's parameter type is not a literal type"),
                ));
            }
        }
        Ok(())
    }

    pub(super) fn finish_constexpr_lambda(
        &self,
        function: &'a FunctionEntity,
        body: &BodyContext<'a>,
        explicit_constexpr: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let ty = function.base.r#type.get().must().canonical_type();
        let return_type = ty.element_type().must();
        let mut eligible = !body.constexpr_lambda_ineligible
            && !body.undeduced
            && (IsVoid(return_type) || cpp_try!(self.literal_type(return_type)));
        for &param in ty.param_list() {
            if !eligible {
                break;
            }
            eligible = cpp_try!(self.literal_type(param));
        }
        if explicit_constexpr
            && !eligible
            && !function.instantiated.get()
            && !function.templated.get()
        {
            return Err(self.error(
                location,
                Message::new(
                    c"a constexpr lambda does not satisfy the constexpr function requirements",
                ),
            ));
        }
        function.is_constexpr.set(eligible);
        Ok(())
    }

    pub(super) fn constexpr_lambda_local(
        &self,
        variable: &'a VariableEntity,
        initializer: Option<&Initializer>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if variable.is_extern.get() {
            return Ok(());
        }
        let mut initialized = initializer.is_some();
        if !initialized && let Some(constructor) = variable.constructor.get() {
            initialized = !constructor.trivial.get()
                || cpp_try!(self.constexpr_constructor(Some(constructor), location));
        }
        if !self
            .body_field(|body| &body.constexpr_lambda_ineligible)
            .must()
        {
            let ineligible = variable.is_static.get()
                || variable.is_thread_local().get()
                || !cpp_try!(self.literal_type(variable.base.r#type.get().must()))
                || !initialized;
            if ineligible {
                self.update_body(|body| body.constexpr_lambda_ineligible |= true);
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_constexpr_constructor(
        &self,
        constructor: &'a FunctionEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if !constructor.is_constexpr.get()
            || constructor.instantiated.get()
            || constructor.deleted.get()
            || constructor.implicit.get()
            || constructor.defaulted.get()
        {
            return Ok(());
        }
        if !constructor.delegation.is_null() {
            if let Some(delegate) = constructor.delegate.get()
                && !cpp_try!(self.constexpr_constructor(Some(delegate), 0))
            {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a constexpr constructor delegates to a constructor that is not constexpr",
                    ),
                ));
            }
            return Ok(());
        }
        let cls = constructor
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base {
            if base.is_virtual.get() {
                return Err(self.error(
                    location,
                    Message::new(c"a constexpr constructor of a class with a virtual base"),
                ));
            }
            next_base = base.next.get();
        }
        let is_union = cls.key.get() == TokenKind::KW_UNION;
        let mut initialized = 0u32;
        for init in constructor.init_slice() {
            let initializes = PlanInitializes(init);
            if is_union && initializes {
                initialized = initialized.wrapping_add(1);
            }
            if !is_union || initializes {
                cpp_try!(self.check_constexpr_subobject(init, is_union, location));
            }
        }
        if is_union && initialized == 0 && !cls.members.is_null() {
            return Err(self.error(
                location,
                Message::new(c"a constexpr constructor of a union initializes no member"),
            ));
        }
        Ok(())
    }

    pub(super) fn check_constexpr_subobject(
        &self,
        init: &'a SubobjectInit,
        variant: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let written = init.mem_initializer.get();
        let value_initialized = written.is_some_and(|written| {
            written.arguments.is_empty()
                && written
                    .list
                    .get()
                    .is_none_or(|list| list.elements.is_empty())
        });
        if let Some(constructor) = init.constructor.get()
            && !constructor.deleted.get()
            && !(value_initialized && constructor.trivial.get())
            && !cpp_try!(self.constexpr_constructor(Some(constructor), 0))
        {
            return Err(self.error(
                location,
                Message::new(
                    c"a constexpr constructor initializes a subobject by a constructor that is not constexpr",
                ),
            ));
        }
        if !init.base.is_null() || init.member.is_null() {
            return Ok(());
        }
        if init.mem_initializer.is_null() && !init.default_initializer.is_null() {
            cpp_try!(self.check_constexpr_member_initializer(init, location));
        }
        if let Some(inners) = init.inner.as_opt_slice() {
            if variant && !PlanInitializes(init) {
                return Ok(());
            }
            let anonymous = Self::ObjectClassOf(
                init.member
                    .get()
                    .must()
                    .variable
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            );
            let is_union = anonymous.is_some_and(|cls| cls.key.get() == TokenKind::KW_UNION);
            let mut initialized = 0u32;
            for inner in inners {
                let initializes = PlanInitializes(inner);
                if is_union && initializes {
                    initialized = initialized.wrapping_add(1);
                }
                if !is_union || initializes {
                    cpp_try!(self.check_constexpr_subobject(inner, is_union || variant, location,));
                }
            }
            if is_union && initialized == 0 && !inners.is_empty() {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a constexpr constructor initializes no member of an anonymous union",
                    ),
                ));
            }
            return Ok(());
        }
        let member = init.member.get().must().variable.get().must();
        if member.kind() != EntityKind::Variable || member.name.is_null() || variant {
            return Ok(());
        }
        let ty = member.r#type.get().must();
        if !init.mem_initializer.is_null() || !init.default_initializer.is_null() {
            return Ok(());
        }
        if ty.is_reference() || (!self.cxx20_.get() && Self::ObjectClassOf(ty).is_none()) {
            return Err(self.error(
                location,
                Message::new(
                    c"a constexpr constructor leaves a non-static data member uninitialized",
                ),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_defaulted_constexpr(
        &self,
        function: &'a FunctionEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if !function.is_constexpr.get()
            || function.deleted.get()
            || (function.is_operator.get()
                && IsComparisonOperatorToken(function.operator_token.get()))
        {
            return Ok(());
        }
        let mut implicit_constexpr = false;
        if function.constructor.get() && function.copy_kind.get() != CopyKind::None {
            implicit_constexpr = cpp_try!(self.constexpr_copy(function, 0));
        } else if !function.constructor.get() && function.copy_kind.get() != CopyKind::None {
            implicit_constexpr = cpp_try!(self.constexpr_assignment(function, 0));
        } else if function.destructor.get() && self.cxx20_.get() {
            implicit_constexpr = cpp_try!(
                self.constexpr_destructor(
                    function
                        .base
                        .owner
                        .get()
                        .must()
                        .entity
                        .get_as::<ClassEntity>(),
                    0,
                )
            );
        } else if function.constructor.get() {
            if function.inits.is_null() {
                let owner = function
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get_as::<ClassEntity>()
                    .must();
                cpp_try!(self.implicit_default_facts_ref(owner, function));
            }
            implicit_constexpr = cpp_try!(self.constexpr_default(function, 0));
        }
        if !implicit_constexpr {
            return Err(self.error(
                location,
                Message::new(
                    c"an explicitly defaulted function declared constexpr whose implicit declaration would not be",
                ),
            ));
        }
        Ok(())
    }

    pub(super) fn check_defaulted_constexprs(&self) -> Result<(), AnalyzerFailure> {
        let count = self.defaulted_constexprs_.len();
        for i in 0..count {
            let pending = self.defaulted_constexprs_.at(i);
            cpp_try!(self.check_defaulted_constexpr(pending.function, pending.location));
        }
        self.defaulted_constexprs_.clear();
        Ok(())
    }

    pub(super) fn check_constexpr_member_initializer(
        &self,
        init: &'a SubobjectInit,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let initializer = init.default_initializer.get().must();
        let ty = init
            .member
            .get()
            .must()
            .variable
            .get()
            .must()
            .r#type
            .get()
            .must();
        if initializer.kind != InitializerKind::Assign {
            return Ok(());
        }
        let expression = initializer.expression.get().must();
        if expression.kind == ExprKind::BracedInit
            || ty.is_reference()
            || !IsScalar(ty)
            || UsesObject(expression, 0)
        {
            return Ok(());
        }
        let mut interpreter = cpp_try!(ConstantInterpreter::new(self));
        let mut value = ConstValueDraft::zero();
        if !cpp_try!(interpreter.evaluate(expression, true, &mut value)) {
            return Err(self.error(
                if interpreter.failure().is_some() {
                    interpreter.failure_location()
                } else {
                    location
                },
                Message::new(
                    c"a constexpr constructor leaves a member to a brace-or-equal-initializer that is not a constant expression",
                ),
            ));
        }
        Ok(())
    }

    pub(super) fn integral_constant_operand(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        target: Option<&'a Type>,
    ) -> Result<(), AnalyzerFailure> {
        cpp_try!(self.constant_operand(expr, scope, false));
        let Some(facts) = expr.get().facts.get() else {
            return Ok(());
        };
        let Some(facts_type) = facts.r#type.get() else {
            return Ok(());
        };
        let Some(cls) = facts_type.unqualified_type().class_entity() else {
            return Ok(());
        };
        self.with_body_context_if_null(BodyContext::zeroed, || {
            let saved_scope = self.expression_scope_.get();
            self.expression_scope_.set(Some(scope));
            if let Some(target) = target {
                cpp_try!(self.convert_to_scalar(expr, target, false));
            } else if let Some(converter) = cpp_try!(self.unique_conversion(
                cls,
                IsIntegralOrUnscopedEnum,
                Some(crate::compat::node::DraftView::from_ref(facts)),
            )) {
                cpp_try!(self.convert_class_operand(expr, converter));
            }
            self.expression_scope_.set(saved_scope);
            Ok(())
        })
    }

    pub(super) fn check_c_constexpr_type(
        &self,
        ty: &'a Type,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if !CConstexprObjectType(self, ty)? {
            return Err(self.error(
                location,
                Message::new(c"invalid object or subobject type for a C constexpr definition"),
            ));
        }
        Ok(())
    }

    pub(super) fn check_constexpr_variable(
        &self,
        variable: &'a VariableEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if self.c_source_.get() {
            return self.check_c_constexpr_type(variable.base.r#type.get().must(), location);
        }
        if variable.is_constexpr.get()
            && !cpp_try!(self.literal_type(variable.base.r#type.get().must()))
        {
            return Err(self.error(
                location,
                Message::new(c"a constexpr variable of a type that is not a literal type"),
            ));
        }
        Ok(())
    }
}

fn CConstexprObjectType<'a>(
    analyzer: &Analyzer<'a>,
    mut ty: &'a Type,
) -> Result<bool, AnalyzerFailure> {
    if ty.layout_flags.c_variably_modified() {
        return Ok(false);
    }
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    if ty.cv & (kAtomic | kRestrict | kVolatile) != 0 {
        return Ok(false);
    }
    let Some(record) = ty.unqualified_type().class_entity() else {
        return Ok(true);
    };
    if !analyzer.require_complete(Some(record))? {
        return Ok(false);
    }
    let state = record.c_constexpr_subobjects.get();
    if state != CConstexprSubobjects::Unchecked {
        return Ok(state == CConstexprSubobjects::Allowed);
    }
    record
        .c_constexpr_subobjects
        .set(CConstexprSubobjects::Forbidden);
    let mut next_member = record.members.get();
    while let Some(member) = next_member {
        if !CConstexprObjectType(analyzer, member.variable.get().must().r#type.get().must())? {
            return Ok(false);
        }
        next_member = member.next.get();
    }
    record
        .c_constexpr_subobjects
        .set(CConstexprSubobjects::Allowed);
    Ok(true)
}
