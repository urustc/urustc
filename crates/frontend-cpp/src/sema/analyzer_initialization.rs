#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_initialization.cpp.
use super::aggregates_h::{
    InitializesSubaggregate, IsAggregateClass, IsSubaggregate, ListUnionMemberRef, PartList,
    UnionListMemberRef,
};
use super::analysis_records_h::{BodyContext, Candidate, Resolution};
use super::analyzer_h::{Analyzer, AnalyzerFailure, CLegacyInitializer, Message};
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind, NewExpr, ParenExpr};
use super::ast_types_h::{Initializer, InitializerKind, ParameterClause};
use super::conversions_h::{
    ClassOfRef, ConversionRules, IsFloating, IsIntegralOrUnscopedEnum, IsVoid,
};
use super::entity_records_h::{ClassEntity, DataMember, EntityKind, EnumEntity, VariableEntity};
use super::expression_facts_h::{
    Conversion, ConversionDraft, ConversionForm, ConversionRank, ConversionView, DemandList,
    ExprFacts, ValueCategory, ValueConversion, kBitField, kUserLiteral,
};
use super::function_records_h::{FunctionEntity, head_ref};
use super::fundamental_type_h::{FloatingRank, FloatingRepresentation, FundamentalType};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf, IsSignedConstant, Representable};
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Constant, RefQualifier, Type, TypeKind, kConst, kVolatile};
use super::small_list_h::SmallList;
use super::template_records_h::TypeList;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::{Link, SameArenaLink};
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::byte_string::BorrowedCStr;
use crate::compat::derived::GraphRef;
use crate::compat::long_double::LongDouble;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, DraftView, Node, OptChild, RefNode};
use crate::compat::vector;
use std::cell::Cell;
use std::ffi::CStr;
use std::ptr;

struct DesignatedList<'a> {
    elements: ArenaSlice<'a, OptChild<Expr>>,
    union_member: Option<&'a DataMember>,
}

fn BitFieldRangeFits(facts: &ExprFacts, source: IntegralKind, target: IntegralKind) -> bool {
    if facts.flags() & kBitField == 0 {
        return false;
    }
    let Some(variable) = facts.entity.get_as::<VariableEntity>() else {
        return false;
    };
    let Some(member) = variable.data_member.get() else {
        return false;
    };
    if !member.bit_field.get()
        || member.width.get() >= u64::from(source.bits)
        || (source.is_signed && !target.is_signed)
    {
        return false;
    }
    u64::from(target.bits) > member.width.get()
        || (u64::from(target.bits) == member.width.get() && target.is_signed == source.is_signed)
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn implicit_constructor(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        if let Some(default_ctor) = entity.default_constructor.get() {
            if entity.member_initializer_active.get()
                && !crate::compat::cpp_try!(
                    self.check_member_initializer_constructor(Some(default_ctor), 0)
                )
            {
                return Ok(None);
            }
            let ctor_node = self
                .types_
                .class_node(entity.base.r#type.get().must())
                .must()
                .get_same_link(|c| &c.default_constructor)
                .must();
            return Ok(Some(ctor_node));
        }
        let mut found: Option<&'a FunctionEntity> = None;
        let mut found_node: Option<ArenaNode<'a, FunctionEntity>> = None;
        if let Some(scope) = entity.scope.get() {
            let entry = self.names_.find(scope, self.constructor_key_.get().must());
            let mut node_in = entry.and_then(|entry| entry.functions);
            while let Some(current_in) = node_in {
                let func_node = current_in
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                let function = func_node.as_ref();
                let ty = function.base.r#type.get().must().canonical_type();
                let mut matches = true;
                let mut i = 0;
                while matches && i < ty.param_count() {
                    matches = function
                        .default_arguments_slice()
                        .is_some_and(|defaults| !defaults[i as usize].is_null());
                    i += 1;
                }
                if !matches || function.templated.get() {
                    node_in = current_in.get_same_link(|n| &n.next);
                    continue;
                }
                if found.is_some() {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        0,
                        Message::new(c"ambiguous default constructor"),
                        false,
                    ));
                    return Ok(None);
                }
                found = Some(function);
                found_node = Some(func_node);
                node_in = current_in.get_same_link(|n| &n.next);
            }
            if let Some(entry) = entry
                && found.is_none()
            {
                let mut candidates = SmallList::<Candidate<'a>, 4>::new();
                let mut node = entry.functions;
                while let Some(current) = node {
                    let function_node = current
                        .get_same_link(|n| &n.binding)
                        .must()
                        .get_same_link(|b| &b.entity)
                        .must()
                        .cast::<FunctionEntity>();
                    let function = function_node.as_ref();
                    let ty = function.base.r#type.get().must().canonical_type();
                    let head = head_ref(function);
                    let mut matches = function.templated.get() && head.is_some();
                    let mut i = 0;
                    while matches && i < ty.param_count() {
                        matches = function
                            .default_arguments_slice()
                            .is_some_and(|defaults| !defaults[i as usize].is_null())
                            || (i + 1 == ty.param_count()
                                && ty.param_list()[i as usize].kind == TypeKind::Expansion);
                        i += 1;
                    }
                    let mut arguments = TypeList::new();
                    let empty_type: Option<&'a Type> = None;
                    crate::compat::cpp_try!(arguments.try_resize(
                        if matches {
                            head.must().parameter_count() as usize
                        } else {
                            0
                        },
                        empty_type,
                    ));
                    let specialization = if matches {
                        crate::compat::cpp_try!(self.deduced_specialization(
                            function_node,
                            &mut arguments,
                            None,
                        ))
                    } else {
                        None
                    };
                    if let Some(specialization) = specialization {
                        crate::compat::cpp_try!(candidates.push(Candidate {
                            function: Some(specialization),
                            first: 0,
                            from_template: true,
                            comparison: 0,
                            incompatible_pointer: false,
                        }));
                    }
                    node = current.get_same_link(|n| &n.next);
                }
                let mut chosen = Candidate::zeroed();
                if crate::compat::cpp_try!(self.select_candidate(
                    candidates.as_slice(),
                    0,
                    false,
                    &mut chosen,
                )) == Resolution::Ambiguous
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        0,
                        Message::new(c"ambiguous default constructor"),
                        false,
                    ));
                    return Ok(None);
                }
                found_node = chosen.function;
                found = found_node.map(ArenaNode::as_ref);
            }
        }
        if let Some(found_ref) = found {
            if entity.member_initializer_active.get()
                && !crate::compat::cpp_try!(
                    self.check_member_initializer_constructor(Some(found_ref), 0)
                )
            {
                return Ok(None);
            }
            let found_node = found_node.must();
            let entity_node = found_node
                .get_same_link(|f| &f.base.owner)
                .and_then(|s| s.get_same_link(|s| &s.entity))
                .and_then(|e| e.downcast::<ClassEntity>())
                .filter(|c| ptr::eq(c.as_ref(), entity))
                .unwrap_or_else(|| {
                    self.types_
                        .class_node(entity.base.r#type.get().must())
                        .must()
                });
            entity_node.set_same_link(|c| &c.default_constructor, Some(found_node));
            if found_ref.defaulted.get() && found_ref.inits.is_null() && self.semantic() {
                crate::compat::cpp_try!(
                    self.implicit_default_facts(entity, found_node.as_in_arena())
                );
            }
            return Ok(Some(found_node));
        }
        if entity.user_declared_constructor.get() {
            return Ok(None);
        }
        if entity.member_initializer_active.get()
            && !crate::compat::cpp_try!(self.check_member_initializer_constructor(None, 0))
        {
            return Ok(None);
        }
        let label = if let Some(name) = entity.base.name.borrow() {
            Some(BorrowedCStr::new(name.spelling_cstr()))
        } else if let Some(local) = entity.local_label.as_cstr() {
            Some(BorrowedCStr::new(local))
        } else {
            entity.label.as_cstr().map(BorrowedCStr::new)
        };
        let void = self.types_.fundamental_ref(FundamentalType::Void).must();
        let ty =
            crate::compat::cpp_try!(
                self.types_
                    .function(void, &[], false, 0, RefQualifier::None,)
            );
        let entity_node = self
            .types_
            .class_node(entity.base.r#type.get().must())
            .must();
        let function = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            self.constructor_key_.get(),
            entity_node.get_same_link(|c| &c.scope),
            Some(ty),
        ));
        function.set_cstr_link(|f| &f.label, label);
        function.set_link_ref(|f| &f.signature, Some(ty));
        function.member.set(true);
        function.constructor.set(true);
        function.implicit.set(true);
        function.defined.set(true);
        function.is_inline.set(true);
        function.inline_member.set(true);
        function
            .deleted
            .set(self.graph_.closure_call(ptr::from_ref(entity)).is_some());
        entity_node.set_same_link(|c| &c.default_constructor, Some(function));
        if self.semantic() && !function.deleted.get() {
            crate::compat::cpp_try!(self.implicit_default_facts(entity, function.as_in_arena()));
        }
        Ok(Some(function))
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn queried_default_constructor(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<Option<&'a FunctionEntity>, AnalyzerFailure> {
        if let Some(default_ctor) = entity.default_constructor.get() {
            if entity.member_initializer_active.get() {
                let _soft = super::instantiation_context_h::SoftSubstitution::new(self);
                let usable = crate::compat::cpp_try!(
                    self.check_member_initializer_constructor(Some(default_ctor), 0)
                );
                if !usable {
                    return Ok(None);
                }
            }
            return Ok(Some(default_ctor));
        }
        let _soft = super::instantiation_context_h::SoftSubstitution::new(self);
        Ok(crate::compat::cpp_try!(self.implicit_constructor(entity)).map(ArenaNode::as_ref))
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn nontrivial_destruction(mut ty: &Type) -> bool {
        if ty.is_reference() {
            return false;
        }
        while let Some(element) = ty.array_element() {
            ty = element;
        }
        ty.unqualified_type()
            .class_entity()
            .is_some_and(|entity| entity.destructor.get().is_some_and(|d| !d.trivial.get()))
    }

    pub(super) fn default_initialize(
        &self,
        variable: &'a VariableEntity,
        ty: &'a Type,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if self.c_source_.get() {
            return Ok(());
        }
        let mut object = ty;
        while let Some(element) = object.array_element() {
            object = element;
        }
        if object.unqualified_type().kind == TypeKind::Class {
            let entity = ClassOfRef(object).must();
            let scope = self.expression_scope_.get();
            let Some(constructor_node) = crate::compat::cpp_try!(self.implicit_constructor(entity))
            else {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"no default constructor for the class"),
                ));
            };
            let constructor = constructor_node.as_ref();
            crate::compat::cpp_try!(self.check_not_deleted(constructor, location));
            crate::compat::cpp_try!(Self::check_special_access(
                self,
                Some(constructor),
                Some(entity),
                scope.map(ArenaNode::as_ref),
                location,
                None,
            ));
            if object.cv & kConst != 0 {
                crate::compat::cpp_try!(self.check_const_default(
                    entity,
                    Some(constructor),
                    location,
                ));
            }
            if self.unevaluated_.get() == 0 && constructor.temporary_reference_initializer.get() {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"object construction binds a reference subobject to a temporary (CWG1696)",
                    ),
                ));
            }
            self.arena_
                .own_ref(variable)
                .set_link(|v| &v.constructor, Some(constructor_node));
            if ty.kind != TypeKind::Array {
                crate::compat::cpp_try!(self.odr_use_node(constructor_node, true, None));
            }
            return Ok(());
        }
        if object.cv & kConst != 0 && !variable.is_extern.get() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"const object without an initializer"),
            ));
        }
        if ty.is_reference() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"reference without an initializer"),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_const_default(
        &self,
        entity: &'a ClassEntity,
        constructor: Option<&'a FunctionEntity>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        self.check_const_default_ref(entity, constructor, location)
    }

    fn check_const_default_ref(
        &self,
        entity: &'a ClassEntity,
        constructor: Option<&'a FunctionEntity>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if entity.const_default_constructible.get()
            || constructor.is_some_and(|constructor| {
                !constructor.implicit.get()
                    && !constructor.defaulted.get()
                    && !constructor.deleted.get()
            })
        {
            return Ok(());
        }
        crate::compat::cpp_try!(Self::check_stack(self, location));
        let mut base = entity.bases.get();
        while let Some(current) = base {
            let cls = current.class();
            let constructor =
                crate::compat::cpp_try!(self.implicit_constructor(cls)).map(ArenaNode::as_ref);
            crate::compat::cpp_try!(self.check_const_default_ref(cls, constructor, location));
            base = current.next.get();
        }
        let is_union = entity.key.get() == TokenKind::KW_UNION;
        let (mut members, mut initialized) = (0u32, 0u32);
        let mut member = entity.members.get();
        while let Some(current) = member {
            let Some(variable) = current.variable.get_as::<VariableEntity>() else {
                member = current.next.get();
                continue;
            };
            if current.bit_field.get() && variable.base.name.is_null() {
                member = current.next.get();
                continue;
            }
            members = members.wrapping_add(1);
            if !variable.member_initializer.is_null() {
                initialized = initialized.wrapping_add(1);
                member = current.next.get();
                continue;
            }
            if is_union {
                member = current.next.get();
                continue;
            }
            let mut object = variable.base.r#type.get().must();
            while let Some(element) = object.array_element() {
                object = element;
            }
            let Some(cls) = ClassOfRef(object) else {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"a const object leaves a member uninitialized"),
                ));
            };
            let constructor = if cls.anonymous.get() {
                None
            } else {
                crate::compat::cpp_try!(self.implicit_constructor(cls)).map(ArenaNode::as_ref)
            };
            crate::compat::cpp_try!(self.check_const_default_ref(cls, constructor, location));
            member = current.next.get();
        }
        if is_union && members != 0 && initialized != 1 {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a const union object initializes no member"),
            ));
        }
        entity.const_default_constructible.set(true);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn initialize_variable(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        ty: &'a Type,
        initializer: &'a Initializer,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let saved_initializing = self.initializing_.get();
        let result = self.with_body_context_if_null(
            || {
                self.initializing_.set(Some(RefNode::from_ref(initializer)));
                let mut context = BodyContext::zeroed();
                if variable.base.owner.get().must().kind == ScopeKind::Class
                    && let Some(templ) = variable.templ.get()
                    && !templ.pattern.is_null()
                {
                    context.closure_context = Some(variable.as_graph_ref().upcast());
                }
                context
            },
            || -> Result<(), AnalyzerFailure> {
                let saved_flexible = self.flexible_list_.get();
                let saved_class = self.flexible_class_.get();
                let saved_given = self.flexible_given_.get();
                let saved_static = self.c_static_initializer_.get();
                let saved_constexpr = self.c_constexpr_initializer_.get();
                let saved_legacy = self.c_legacy_initializer_.get();
                self.flexible_list_.set(None);
                self.flexible_class_.set(None);
                self.flexible_given_.set(false);
                if self.c_source_.get() {
                    self.c_static_initializer_.set(
                        variable.base.owner.get().must().kind == ScopeKind::Namespace
                            || variable.is_static.get()
                            || variable.is_thread_local().get(),
                    );
                    self.c_constexpr_initializer_
                        .set(variable.is_constexpr.get());
                }
                self.c_legacy_initializer_.set(CLegacyInitializer::None);
                let expression = initializer.expression.get();
                if self.c_before_c99_.get()
                    && self.c_pedantic_.get()
                    && !initializer.explicit_c_extension
                {
                    if self.c_static_initializer_.get() {
                        self.c_legacy_initializer_.set(CLegacyInitializer::Static);
                    } else if expression.is_some_and(|e| e.kind == ExprKind::BracedInit)
                        && (ty.kind == TypeKind::Array || ClassOfRef(ty).is_some())
                    {
                        self.c_legacy_initializer_
                            .set(CLegacyInitializer::AutomaticAggregate);
                    }
                }
                if self.hosted_.get()
                    && ty.kind != TypeKind::Array
                    && let Some(cls) = ClassOfRef(ty)
                    && (variable.base.owner.get().must().kind == ScopeKind::Namespace
                        || variable.is_static.get()
                        || variable.is_thread_local().get())
                    && (initializer.kind == InitializerKind::Braced
                        || (initializer.kind == InitializerKind::Assign
                            && expression.must().kind == ExprKind::BracedInit))
                {
                    self.flexible_list_
                        .set(expression.and_then(Node::downcast::<BracedInitList>));
                    self.flexible_class_.set(Some(cls));
                }
                let saved_extensions = self.c_explicit_extension_.get();
                self.c_explicit_extension_
                    .set(self.c_explicit_extension_.get() | initializer.explicit_c_extension);
                let constructor = crate::compat::cpp_try!(self.initialize_object_view(
                    ty,
                    DraftView::from_ref(initializer),
                    scope,
                    location,
                ));
                variable.set_link(|v| &v.constructor, constructor);
                self.c_explicit_extension_.set(saved_extensions);
                if (self.c_constexpr_initializer_.get()
                    || self.c_static_initializer_.get()
                    || self.c_legacy_initializer_.get() == CLegacyInitializer::AutomaticAggregate)
                    && !self.failed()
                    && let Some(expression) = expression
                {
                    let constexpr_type = if self.c_constexpr_initializer_.get() {
                        Some(ty)
                    } else {
                        None
                    };
                    self.check_c_static_initializer(expression, constexpr_type, None, false)?;
                }
                self.c_static_initializer_.set(saved_static);
                self.c_constexpr_initializer_.set(saved_constexpr);
                self.c_legacy_initializer_.set(saved_legacy);
                self.flexible_list_.set(saved_flexible);
                self.flexible_class_.set(saved_class);
                self.flexible_given_.set(saved_given);
                Ok(())
            },
        );
        crate::compat::cpp_try!(result);
        self.initializing_.set(saved_initializing);
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn check_character_array(
        &self,
        ty: &'a Type,
        single: Node<'a, Expr>,
        facts: &'a ExprFacts,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let mut inner = single;
        while let Some(paren) = inner.downcast::<ParenExpr>() {
            inner = paren.get().inner.get();
        }
        if inner.kind != ExprKind::Literal
            || facts.flags() & kUserLiteral != 0
            || facts.r#type.get().must().kind != TypeKind::Array
            || !InitializesCharacterArray(
                facts.r#type.get().must().element_type().must(),
                ty.element_type().must(),
                self.c_source_.get(),
            )
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"array initialized from an expression"),
            ));
        }
        if ty.has_array_bound()
            && facts.r#type.get().must().bound
                > ty.bound.wrapping_add(u64::from(self.c_source_.get()))
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"string literal too long for the array"),
            ));
        }
        Ok(())
    }

    pub(super) fn braced_argument(
        &self,
        list: Node<'a, BracedInitList>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(self.new_facts_node(list.upcast(), None, ValueCategory::PRValue,));
        for slot in list.get().elements.as_slice() {
            let element = slot.get().must();
            if let Some(nested) = element.downcast::<BracedInitList>() {
                crate::compat::cpp_try!(self.braced_argument(nested, scope));
            } else {
                crate::compat::cpp_try!(self.typed(Some(element), scope));
            }
            if self.failed() {
                return Ok(());
            }
        }
        Ok(())
    }
}

fn InitializesCharacterArray(mut literal: &Type, element: &Type, c_source: bool) -> bool {
    literal = literal.unqualified_type();
    super::string_literals_h::IsCharacterArrayElement(element)
        && (ptr::eq(literal, element.unqualified_type())
            || (literal.fundamental == FundamentalType::Char8T
                && element.unqualified_type().kind == TypeKind::Fundamental
                && (element.unqualified_type().fundamental == FundamentalType::Char
                    || element.unqualified_type().fundamental == FundamentalType::UnsignedChar))
            || ((literal.fundamental == FundamentalType::Char
                || (c_source && literal.fundamental == FundamentalType::UnsignedChar))
                && element.unqualified_type().kind == TypeKind::Fundamental
                && (element.unqualified_type().fundamental == FundamentalType::Char
                    || element.unqualified_type().fundamental == FundamentalType::SignedChar
                    || element.unqualified_type().fundamental == FundamentalType::UnsignedChar)))
}

fn CharacterArrayLiteral<'a>(
    list: Node<'a, BracedInitList>,
    element: &Type,
) -> Option<Node<'a, Expr>> {
    let list_ref = list.get();
    if list_ref.elements.len() != 1 || !super::string_literals_h::IsCharacterArrayElement(element) {
        return None;
    }
    let original = list_ref.elements.as_slice()[0].get().must();
    let mut literal = original;
    while let Some(paren) = literal.downcast::<ParenExpr>() {
        literal = paren.get().inner.get();
    }
    if literal.kind == ExprKind::Literal {
        Some(original)
    } else {
        None
    }
}

fn AnonymousMemberClass(member: &DataMember) -> Option<&ClassEntity> {
    let variable = member.variable.get().must();
    let cls = if variable.name.is_null() && !member.bit_field.get() {
        ClassOfRef(variable.r#type.get().must())
    } else {
        None
    };
    cls.filter(|cls| cls.anonymous.get())
}

fn AnonymousHolds(cls: &ClassEntity, name: &Identifier) -> bool {
    let mut member = cls.members.get();
    while let Some(current) = member {
        let nested = AnonymousMemberClass(current);
        if current
            .variable
            .get()
            .must()
            .name
            .borrow()
            .is_some_and(|n| ptr::eq(n, name))
            || nested.is_some_and(|nested| AnonymousHolds(nested, name))
        {
            return true;
        }
        member = current.next.get();
    }
    false
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn list_sequence(
        &self,
        list: Option<Node<'a, BracedInitList>>,
        parameter: &'a Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let list = list.must();
        let reference = parameter.is_reference();
        if let Some(bound_element) =
            crate::compat::cpp_try!(self.reference_list_element(list, parameter, None))
        {
            return self.implicit_sequence(bound_element, parameter, out);
        }
        let target = if reference {
            parameter.element_type().must()
        } else {
            parameter
        };
        if let Some(element) = self.initializer_list_element(Some(target)) {
            return self.initializer_list_sequence(list, parameter, element, out);
        }
        let list_ref = list.get();
        if list_ref.elements.len() == 1 {
            let first = list_ref.elements.as_slice()[0].get().must();
            if let Some(facts) = first.get().facts.get()
                && let Some(ty) = facts.r#type.get()
                && first.kind != ExprKind::BracedInit
            {
                let destination = ClassOfRef(target);
                let source = ClassOfRef(ty);
                if let (Some(destination), Some(source)) = (destination, source)
                    && (ptr::eq(destination, source)
                        || crate::compat::cpp_try!(
                            self.conversions()
                                .is_base_of(Some(destination), Some(source))
                        ))
                {
                    return self.implicit_sequence(first, parameter, out);
                }
            }
        }
        let mut qualified = target;
        while let Some(element) = qualified.array_element() {
            qualified = element;
        }
        if reference
            && parameter.kind == TypeKind::LValueReference
            && qualified.cv & (kConst | kVolatile) != kConst
        {
            return Ok(false);
        }
        let mut sequence = ConversionDraft::zeroed();
        sequence.form = ConversionForm::Standard;
        sequence.rank = ConversionRank::Exact;
        if IsVoid(target) {
            return Ok(false);
        }
        if target.kind == TypeKind::Array {
            if !target.has_array_bound() || u64::from(list_ref.elements.len()) > target.bound {
                return Ok(false);
            }
            let element_type = target.element_type().must();
            let literal = CharacterArrayLiteral(list, element_type);
            let string = literal.and_then(|literal| Self::facts_of_ref(literal.get()));
            let string_array = string.is_some_and(|facts| {
                facts.r#type.get().must().kind == TypeKind::Array
                    && facts.flags() & kUserLiteral == 0
            });
            if string_array
                && !InitializesCharacterArray(
                    string.must().r#type.get().must().element_type().must(),
                    element_type,
                    self.c_source_.get(),
                )
            {
                return Ok(false);
            }
            let elements = if string_array {
                0
            } else {
                list_ref.elements.len()
            };
            for i in 0..elements {
                let element = list_ref.elements.as_slice()[i as usize].get().must();
                let mut step = ConversionDraft::zeroed();
                if if let Some(braced) = element.downcast::<BracedInitList>() {
                    !crate::compat::cpp_try!(self.list_sequence(
                        Some(braced),
                        element_type,
                        &mut step,
                    ))
                } else {
                    !crate::compat::cpp_try!(self.implicit_sequence(
                        element,
                        element_type,
                        &mut step,
                    ))
                } {
                    return Ok(false);
                }
                let ambiguous = sequence.ambiguous || step.ambiguous;
                if crate::compat::cpp_try!(self.conversions().compare(&step, &sequence)) < 0 {
                    sequence = step;
                }
                sequence.ambiguous = ambiguous;
            }
            sequence.form = ConversionForm::Standard;
            sequence.result = Some(target);
            sequence.target = Some(parameter);
            sequence.array_list = true;
            if reference {
                sequence.form = ConversionForm::Reference;
                sequence.rvalue_reference = parameter.kind == TypeKind::RValueReference;
                sequence.temporary = true;
            }
            *out = sequence;
            return Ok(true);
        }
        if let Some(class) = ClassOfRef(target) {
            if !crate::compat::cpp_try!(self.require_complete(Some(class))) || class.scope.is_null()
            {
                return Ok(false);
            }
            sequence.rank = ConversionRank::UserDefined;
            if IsAggregateClass(class) {
                if !list_ref.items.has_designators() && list_ref.elements.len() == 1 {
                    let first = list_ref.elements.as_slice()[0].get().must();
                    if first.kind != ExprKind::BracedInit
                        && crate::compat::cpp_try!(self.same_class_source(class, first))
                    {
                        return self.implicit_sequence(first, parameter, out);
                    }
                }
                if !crate::compat::cpp_try!(self.aggregate_accepts(list, class)) {
                    return Ok(false);
                }
            } else {
                sequence.constructor = crate::compat::cpp_try!(self.list_constructor(list, class));
                let Some(ctor) = sequence.constructor else {
                    return Ok(false);
                };
                if !self.initializer_list_constructor(ctor.as_ref()) && list_ref.elements.len() == 1
                {
                    let first = list_ref.elements.as_slice()[0].get().must();
                    if first.kind != ExprKind::BracedInit
                        && crate::compat::cpp_try!(self.same_class_source(class, first))
                    {
                        sequence.rank =
                            if ClassOfRef(first.get().facts.get().must().r#type.get().must())
                                .is_some_and(|c| ptr::eq(c, class))
                            {
                                ConversionRank::Exact
                            } else {
                                ConversionRank::Conversion
                            };
                    }
                }
            }
            sequence.result = Some(target.unqualified_type());
        } else if PartList(target, Some(list)) {
            let part = target.unqualified_type().element_type().must();
            for i in 0..list_ref.elements.len() {
                let element = list_ref.elements.as_slice()[i as usize].get().must();
                let mut step = ConversionDraft::zeroed();
                if if let Some(braced) = element.downcast::<BracedInitList>() {
                    !crate::compat::cpp_try!(self.list_sequence(Some(braced), part, &mut step))
                } else {
                    !crate::compat::cpp_try!(self.implicit_sequence(element, part, &mut step))
                } {
                    return Ok(false);
                }
                let ambiguous = sequence.ambiguous || step.ambiguous;
                if crate::compat::cpp_try!(self.conversions().compare(&step, &sequence)) < 0 {
                    sequence = step;
                }
                sequence.ambiguous = ambiguous;
            }
            if sequence.rank == ConversionRank::UserDefined {
                let ambiguous = sequence.ambiguous;
                sequence = ConversionDraft::zeroed();
                sequence.rank = ConversionRank::UserDefined;
                sequence.ambiguous = ambiguous;
            }
            sequence.form = ConversionForm::Standard;
            sequence.result = Some(target.unqualified_type());
        } else {
            if list_ref.elements.len() > 1 {
                return Ok(false);
            }
            if list_ref.elements.len() == 1 {
                let first = list_ref.elements.as_slice()[0].get().must();
                if first.kind == ExprKind::BracedInit
                    || !crate::compat::cpp_try!(self.implicit_sequence(
                        first,
                        target.unqualified_type(),
                        &mut sequence,
                    ))
                {
                    return Ok(false);
                }
            }
            sequence.result = Some(target.unqualified_type());
        }
        sequence.target = Some(parameter);
        if reference {
            sequence.form = ConversionForm::Reference;
            sequence.rvalue_reference = parameter.kind == TypeKind::RValueReference;
            sequence.temporary = true;
            sequence.result = Some(target);
        }
        *out = sequence;
        Ok(true)
    }

    fn reference_list_element(
        &self,
        list: Node<'a, BracedInitList>,
        ty: &'a Type,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<Node<'a, Expr>>, AnalyzerFailure> {
        let list_ref = list.get();
        if !ty.is_reference() || list_ref.elements.len() != 1 {
            return Ok(None);
        }
        let element = list_ref.elements.as_slice()[0].get().must();
        if element.kind == ExprKind::BracedInit {
            return Ok(None);
        }
        let mut facts = element.get().facts.get();
        if facts.is_none()
            && let Some(scope) = scope
        {
            facts = crate::compat::cpp_try!(self.typed(Some(element), scope));
        }
        Ok(
            if let Some(source_type) = facts.and_then(|facts| facts.r#type.get())
                && crate::compat::cpp_try!(
                    self.conversions()
                        .reference_related(ty.element_type().must(), source_type,)
                )
            {
                Some(element)
            } else {
                None
            },
        )
    }

    pub(super) fn direct_enum_list(
        &self,
        list: Node<'a, BracedInitList>,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let bare = ty.unqualified_type();
        let list_ref = list.get();
        if !self.cxx17_.get() || bare.kind != TypeKind::Enum || list_ref.elements.len() != 1 {
            return Ok(false);
        }
        let enumeration = bare.entity.get_as::<EnumEntity>().must();
        if !enumeration.fixed.get() {
            return Ok(false);
        }
        let element = list_ref.elements.as_slice()[0].get().must();
        let Some(source) = crate::compat::cpp_try!(self.typed_value(Some(element), scope)) else {
            return Ok(true);
        };
        let unqualified = source.r#type.get().must().unqualified_type();
        if !super::conversions_h::IsScalar(unqualified) || ptr::eq(unqualified, bare) {
            return Ok(false);
        }
        let underlying = enumeration.underlying.get().must();
        let conversion =
            crate::compat::cpp_try!(self.convert_node(element, underlying, false, false));
        if conversion.is_some()
            && crate::compat::cpp_try!(self.check_narrowing(element, conversion, underlying, scope))
        {
            crate::compat::cpp_try!(self.new_facts_node(
                list.upcast(),
                Some(ty),
                ValueCategory::LValue,
            ));
        }
        Ok(true)
    }

    pub(super) fn aggregate_accepts(
        &self,
        list: Node<'a, BracedInitList>,
        cls: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let mut next = 0;
        let list_ref = list.get();
        if list_ref.items.has_designators() {
            let Some(ordered) = crate::compat::cpp_try!(self.designated_list(list, cls, None))
            else {
                return Ok(false);
            };
            return Ok(crate::compat::cpp_try!(self.members_accept(
                ordered.elements.as_slice(),
                ordered.union_member,
                &mut next,
                cls,
            )) && next == ordered.elements.len());
        }
        Ok(crate::compat::cpp_try!(self.members_accept(
            list_ref.elements.as_slice(),
            list_ref.union_member.get(),
            &mut next,
            cls,
        )) && next == list_ref.elements.len())
    }

    #[inline(never)]
    fn designated_list(
        &self,
        list: Node<'a, BracedInitList>,
        cls: &'a ClassEntity,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<DesignatedList<'a>>, AnalyzerFailure> {
        let list_ref = list.get();
        let designators = list_ref.items.designators_slice().must();
        let list_elements = list_ref.elements.as_slice();
        let mut elements: Vec<Node<'a, Expr>> = Vec::new();
        let mut union_member: Option<&'a DataMember> = None;
        let mut member = cls.members.get();
        let mut i = 0u32;
        while i < list_ref.elements.len() {
            let designator = designators[i as usize].get();
            let mut problem: Option<&'static CStr> = if designator.is_none() {
                Some(c"a designated list with an element without a designator")
            } else if cls.key.get() == TokenKind::KW_UNION && i != 0 {
                Some(c"a designated list of a union with several elements")
            } else {
                None
            };
            let mut found = member;
            let mut anonymous: Option<&'a ClassEntity> = None;
            while let Some(current) = found.filter(|_| problem.is_none()) {
                let target_name = designator.must();
                if current
                    .variable
                    .get()
                    .must()
                    .name
                    .borrow()
                    .is_some_and(|n| ptr::eq(n, target_name))
                {
                    break;
                }
                anonymous = AnonymousMemberClass(current);
                if anonymous.is_some_and(|anon| AnonymousHolds(anon, target_name)) {
                    break;
                }
                anonymous = None;
                found = current.next.get();
            }
            if problem.is_none() && found.is_none() {
                problem = Some(
                    c"a designator that names no later direct non-static data member (declaration order)",
                );
            }
            if let Some(problem) = problem {
                if scope.is_some() {
                    return Err(Self::error(
                        self,
                        list_elements[i as usize].get().must().location,
                        Message::new(problem),
                    ));
                }
                return Ok(None);
            }
            let found = found.must();
            let current_location = list_elements[i as usize].get().must().location;
            while cls.key.get() != TokenKind::KW_UNION && !member.is_some_and(|m| ptr::eq(m, found))
            {
                let current = member.must();
                if !(current.bit_field.get() && current.variable.get().must().name.is_null()) {
                    let mut empty = DraftVal::<'a, BracedInitList>::zeroed();
                    empty
                        .sub_mut(|b| &b.base_)
                        .set(|e| &e.kind, ExprKind::BracedInit);
                    empty
                        .sub_mut(|b| &b.base_)
                        .set(|e| &e.location, current_location);
                    let empty =
                        crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_draft(empty))
                            .publish_derived();
                    crate::compat::cpp_try!(vector::push(&mut elements, empty.upcast()));
                }
                member = current.next.get();
            }
            let mut element = list_elements[i as usize].get().must();
            let ty = found.variable.get().must().r#type.get().must();
            if let Some(anonymous) = anonymous {
                let mut end = i.wrapping_add(1);
                while end < list_ref.elements.len()
                    && designators[end as usize]
                        .get()
                        .is_some_and(|name| AnonymousHolds(anonymous, name))
                {
                    end = end.wrapping_add(1);
                }
                let mut own = DraftVal::<'a, BracedInitList>::zeroed();
                own.sub_mut(|b| &b.base_)
                    .set(|e| &e.kind, ExprKind::BracedInit);
                own.sub_mut(|b| &b.base_)
                    .set(|e| &e.location, element.location);
                own.set_paired(
                    |b| &b.items,
                    ArenaSlice::from_slice(&list_elements[i as usize..end as usize]),
                    Some(ArenaSlice::from_slice(
                        &designators[i as usize..end as usize],
                    )),
                );
                let own = crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_draft(own))
                    .publish_derived();
                element = own.upcast();
                i = end.wrapping_sub(1);
            } else if element.kind != ExprKind::BracedInit
                && IsSubaggregate(ty)
                && (if let Some(scope) = scope {
                    crate::compat::cpp_try!(self.typed(Some(element), scope)).is_some()
                } else {
                    !element.facts.is_null()
                })
                && !InitializesSubaggregate(ty, element)
            {
                let mut conversion = ConversionDraft::zeroed();
                if scope.is_none()
                    || !crate::compat::cpp_try!(self.subaggregate_conversion(
                        ty,
                        element,
                        &mut conversion,
                    ))
                {
                    let mut braced = DraftVal::<'a, BracedInitList>::zeroed();
                    braced
                        .sub_mut(|b| &b.base_)
                        .set(|e| &e.kind, ExprKind::BracedInit);
                    braced
                        .sub_mut(|b| &b.base_)
                        .set(|e| &e.location, element.location);
                    braced.set_paired(
                        |b| &b.items,
                        ArenaSlice::from_slice(&list_elements[i as usize..i as usize + 1]),
                        None,
                    );
                    let braced =
                        crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_draft(braced))
                            .publish_derived();
                    element = braced.upcast();
                }
            }
            if scope.is_some() && self.failed() {
                return Ok(None);
            }
            crate::compat::cpp_try!(vector::push(&mut elements, element));
            if cls.key.get() == TokenKind::KW_UNION {
                union_member = Some(found);
            }
            member = found.next.get();
            i = i.wrapping_add(1);
        }
        let copied = if elements.is_empty() {
            ArenaSlice::empty()
        } else {
            crate::compat::cpp_try!(self.arena_.alloc_draft_slice_with::<OptChild<Expr>>(
                elements.len(),
                |idx| {
                    let mut slot = DraftVal::<'a, OptChild<Expr>>::zeroed();
                    slot.set_opt_child(|c| c, Some(elements[idx]));
                    slot
                },
            ))
            .publish()
        };
        Ok(Some(DesignatedList {
            elements: copied,
            union_member,
        }))
    }

    fn members_accept(
        &self,
        elements: &'a [OptChild<Expr>],
        union_member: Option<&'a DataMember>,
        next: &mut u32,
        cls: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let len = elements.len() as u32;
        let mut base = cls.bases.get();
        while let Some(current) = base
            && *next < len
        {
            if !crate::compat::cpp_try!(self.element_accepts(
                elements,
                union_member,
                next,
                current.entity().r#type.get().must(),
            )) {
                return Ok(false);
            }
            base = current.next.get();
        }
        let selected = if cls.key.get() == TokenKind::KW_UNION {
            if let Some(member) = union_member
                && member.variable.get().must().owner.ptr() == cls.scope.ptr()
            {
                Some(member)
            } else {
                UnionListMemberRef(cls, *next >= len)
            }
        } else {
            None
        };
        let mut member = cls.members.get();
        while let Some(current) = member
            && *next < len
        {
            let variable = current.variable.get().must();
            if !((variable.name.is_null() && current.bit_field.get())
                || selected.is_some_and(|selected| !ptr::eq(current, selected)))
            {
                if !crate::compat::cpp_try!(self.element_accepts(
                    elements,
                    union_member,
                    next,
                    variable.r#type.get().must(),
                )) {
                    return Ok(false);
                }
                if cls.key.get() == TokenKind::KW_UNION {
                    break;
                }
            }
            member = current.next.get();
        }
        Ok(true)
    }

    fn elements_accept(
        &self,
        elements: &'a [OptChild<Expr>],
        union_member: Option<&'a DataMember>,
        next: &mut u32,
        array: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let len = elements.len() as u32;
        let element_type = array.element_type().must();
        let mut i = 0u64;
        while i < array.bound && *next < len {
            if !crate::compat::cpp_try!(self.element_accepts(
                elements,
                union_member,
                next,
                element_type,
            )) {
                return Ok(false);
            }
            i = i.wrapping_add(1);
        }
        Ok(true)
    }

    fn element_accepts(
        &self,
        elements: &'a [OptChild<Expr>],
        union_member: Option<&'a DataMember>,
        next: &mut u32,
        ty: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let element = elements[*next as usize].get().must();
        let mut ignored = ConversionDraft::zeroed();
        if let Some(own) = element.downcast::<BracedInitList>() {
            *next = (*next).wrapping_add(1);
            if ty.kind != TypeKind::Array {
                return self.list_sequence(Some(own), ty, &mut ignored);
            }
            let own_ref = own.get();
            if own_ref.elements.len() == 1 {
                let first = own_ref.elements.as_slice()[0].get().must();
                if first.kind != ExprKind::BracedInit && InitializesSubaggregate(ty, first) {
                    return Ok(true);
                }
            }
            let mut inner = 0;
            return Ok(crate::compat::cpp_try!(self.elements_accept(
                own_ref.elements.as_slice(),
                own_ref.union_member.get(),
                &mut inner,
                ty,
            )) && inner == own_ref.elements.len());
        }
        if IsSubaggregate(ty) && !InitializesSubaggregate(ty, element) {
            if !crate::compat::cpp_try!(self.subaggregate_conversion(ty, element, &mut ignored)) {
                return if ty.kind == TypeKind::Array {
                    self.elements_accept(elements, union_member, next, ty)
                } else {
                    self.members_accept(elements, union_member, next, ClassOfRef(ty).must())
                };
            }
            *next = (*next).wrapping_add(1);
            return Ok(true);
        }
        *next = (*next).wrapping_add(1);
        Ok(ty.kind == TypeKind::Array
            || crate::compat::cpp_try!(self.implicit_sequence(element, ty, &mut ignored)))
    }

    pub(super) fn list_constructor(
        &self,
        list: Node<'a, BracedInitList>,
        cls: &'a ClassEntity,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let list_ref = list.get();
        if list_ref.elements.is_empty()
            && crate::compat::cpp_try!(self.implicit_constructor(cls)).is_some()
        {
            return self.implicit_constructor(cls);
        }
        let mut set = Vec::new();
        let mut saved_candidates = Vec::new();
        let mut saved_sequences = Vec::new();
        self.candidates_.swap(&mut saved_candidates);
        self.sequences_.swap(&mut saved_sequences);
        let mut chosen = Candidate::zeroed();
        let mut found = crate::compat::cpp_try!(self.list_constructor_phase(
            Some(cls),
            list,
            &mut set,
            &mut chosen,
        ));
        if found.is_none() {
            set.clear();
            let arguments = list_ref.elements.as_nodes();
            crate::compat::cpp_try!(self.constructor_candidates(
                Some(cls),
                arguments,
                super::declaration_records_h::ConstructionKind::CopyList,
                &mut set,
            ));
            if !set.is_empty()
                && crate::compat::cpp_try!(self.resolve_nodes(
                    arguments,
                    &set,
                    None,
                    &mut chosen,
                    Some(cls),
                    true,
                )) == Resolution::Selected
            {
                found = chosen.function;
            }
        }
        self.candidates_.swap(&mut saved_candidates);
        self.sequences_.swap(&mut saved_sequences);
        Ok(found)
    }
}

fn ExactlyFloating(value: &Constant<'_>, floating: &Type) -> bool {
    let mut magnitude = value.bits;
    if IsSignedConstant(value) && (value.bits as i64) < 0 {
        magnitude = 0u64.wrapping_sub(magnitude);
    }
    while magnitude != 0 && magnitude & 1 == 0 {
        magnitude >>= 1;
    }
    let mut width = 0;
    while magnitude != 0 {
        width += 1;
        magnitude >>= 1;
    }
    let kind = FloatingRepresentation(floating.fundamental);
    width
        <= if kind == FundamentalType::Float16 {
            11
        } else if kind == FundamentalType::BFloat16 {
            8
        } else if kind == FundamentalType::Float {
            24
        } else if kind == FundamentalType::Double {
            53
        } else if kind == FundamentalType::LongDouble {
            64
        } else {
            113
        }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn list_initialize(
        &self,
        list: Node<'a, BracedInitList>,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        direct: bool,
    ) -> Result<(), AnalyzerFailure> {
        let list_ref = list.get();
        if self.c_source_.get() {
            if ty.runtime_array() {
                self.new_facts_node(list.upcast(), Some(ty), ValueCategory::LValue)?;
                return Ok(());
            }
            let static_flexible = self
                .flexible_list_
                .get()
                .is_some_and(|fl| ptr::eq(list.as_ptr(), fl.as_ptr()));
            let element = if self.c_static_initializer_.get() && ty.kind == TypeKind::Array {
                Self::ObjectClassOf(ty)
            } else {
                None
            };
            let constexpr_aggregate = self.c_constexpr_initializer_.get()
                && (ClassOfRef(ty).is_some()
                    || (ty.kind == TypeKind::Array
                        && CharacterArrayLiteral(list, ty.element_type().must()).is_none()));
            if list_ref.has_c_designators.get()
                || constexpr_aggregate
                || (static_flexible
                    && self
                        .flexible_class_
                        .get()
                        .must()
                        .c_contains_nested_flexible_array
                        .get())
                || element.is_some_and(|element| {
                    element.c_contains_flexible_array.get()
                        || element.c_contains_nested_flexible_array.get()
                })
            {
                return self.c_designated_list(list, ty, scope, static_flexible);
            }
        }
        if list_ref.items.has_designators()
            && ClassOfRef(if ty.is_reference() {
                ty.element_type().must()
            } else {
                ty
            })
            .is_none()
        {
            return Err(Self::error(
                self,
                list_ref.base_.location,
                Message::new(c"designated initializers of no class"),
            ));
        }
        if ty.is_reference() {
            return self.list_argument(list, ty, scope, list_ref.base_.location);
        }
        if ty.unqualified_type().kind == TypeKind::Vector {
            if list_ref.elements.len() == 1 {
                let element = list_ref.elements.as_slice()[0].get().must();
                if element.kind != ExprKind::BracedInit
                    && element.facts.is_null()
                    && crate::compat::cpp_try!(self.typed(Some(element), scope)).is_none()
                {
                    return Ok(());
                }
            }
            if !super::aggregates_h::LaneList(ty, Some(list)) {
                let first = list_ref.elements.as_slice()[0].get().must();
                crate::compat::cpp_try!(self.initialize_element(first, ty, scope, false));
                if !self.failed() {
                    crate::compat::cpp_try!(self.new_facts_node(
                        list.upcast(),
                        Some(ty),
                        ValueCategory::LValue,
                    ));
                }
                return Ok(());
            }
            if u64::from(list_ref.elements.len()) > ty.unqualified_type().bound {
                return Err(Self::error(
                    self,
                    list_ref.base_.location,
                    Message::new(c"more initializers than the vector has lanes"),
                ));
            }
            let lane_type = ty.unqualified_type().element_type().must();
            for slot in list_ref.elements.as_slice() {
                let element = slot.get().must();
                if element.kind == ExprKind::BracedInit {
                    return Err(Self::error(
                        self,
                        element.location,
                        Message::new(c"a braced vector lane initializer"),
                    ));
                }
                crate::compat::cpp_try!(self.initialize_element(element, lane_type, scope, false));
                if self.failed() {
                    return Ok(());
                }
            }
            crate::compat::cpp_try!(self.new_facts_node(
                list.upcast(),
                Some(ty),
                ValueCategory::LValue,
            ));
            return Ok(());
        }
        if PartList(ty, Some(list)) {
            let part_type = ty.unqualified_type().element_type().must();
            for slot in list_ref.elements.as_slice() {
                let element = slot.get().must();
                if let Some(braced) = element.downcast::<BracedInitList>() {
                    crate::compat::cpp_try!(self.list_initialize(braced, part_type, scope, false));
                    if self.failed() {
                        return Ok(());
                    }
                    Self::facts_of_ref(element.get())
                        .must()
                        .set_category(ValueCategory::PRValue);
                    continue;
                }
                if (element.facts.is_null()
                    && crate::compat::cpp_try!(self.typed(Some(element), scope)).is_none())
                    || crate::compat::cpp_try!(self.convert_node(element, part_type, false, false))
                        .is_none()
                {
                    return Ok(());
                }
            }
            crate::compat::cpp_try!(self.new_facts_node(
                list.upcast(),
                Some(ty),
                ValueCategory::LValue,
            ));
            return Ok(());
        }
        self.list_initialize_object(list, list_ref, ty, scope, direct)
    }

    fn list_initialize_object(
        &self,
        list: Node<'a, BracedInitList>,
        list_ref: &'a BracedInitList,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        direct: bool,
    ) -> Result<(), AnalyzerFailure> {
        if ty.kind == TypeKind::Array {
            let element_type = ty.element_type().must();
            if let Some(literal) = CharacterArrayLiteral(list, element_type) {
                let Some(facts) = crate::compat::cpp_try!(self.typed(Some(literal), scope)) else {
                    return Ok(());
                };
                if facts.r#type.get().must().kind == TypeKind::Array
                    && facts.flags() & kUserLiteral == 0
                {
                    if !InitializesCharacterArray(
                        facts.r#type.get().must().element_type().must(),
                        element_type,
                        self.c_source_.get(),
                    ) {
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            list_ref.base_.location,
                            Message::new(
                                c"array initialized from a string literal of another kind",
                            ),
                            false,
                        ));
                        return Ok(());
                    }
                    if ty.has_array_bound()
                        && facts.r#type.get().must().bound
                            > ty.bound.wrapping_add(u64::from(self.c_source_.get()))
                    {
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            list_ref.base_.location,
                            Message::new(c"string literal too long for the array"),
                            false,
                        ));
                        return Ok(());
                    }
                    let array = if !ty.has_array_bound() {
                        crate::compat::cpp_try!(self.types_.array(
                            element_type,
                            facts.r#type.get().must().bound,
                            None,
                        ))
                    } else {
                        ty
                    };
                    crate::compat::cpp_try!(self.new_facts_node(
                        list.upcast(),
                        Some(array),
                        ValueCategory::LValue,
                    ));
                    return Ok(());
                }
            }
            crate::compat::cpp_try!(self.braced_list(list, Some(ty), scope));
            return Ok(());
        }
        if ty.unqualified_type().kind == TypeKind::Class {
            let cls = ClassOfRef(ty);
            let mut view = DraftVal::<'a, Initializer>::zeroed();
            view.set(|i| &i.kind, InitializerKind::Assign);
            view.set_child(|i| &i.expression, Some(list.upcast()));
            view.set(|i| &i.location, list_ref.base_.location);
            crate::compat::cpp_try!(self.initialize_class_view(
                cls,
                Some(ty),
                view.as_view(),
                Some(scope),
                list_ref.base_.location,
                true,
            ));
            return Ok(());
        }
        if list_ref.elements.len() > 1 {
            return Err(Self::error(
                self,
                list_ref.base_.location,
                Message::new(c"list-initialization of a scalar from several values"),
            ));
        }
        if list_ref.elements.is_empty() {
            crate::compat::cpp_try!(self.new_facts_node(
                list.upcast(),
                Some(ty),
                ValueCategory::LValue,
            ));
            return Ok(());
        }
        let e = list_ref.elements.as_slice()[0].get().must();
        if e.kind == ExprKind::BracedInit {
            return Err(Self::error(
                self,
                e.location,
                Message::new(c"unsupported nested braced initializer"),
            ));
        }
        crate::compat::cpp_try!(self.initialize_element(e, ty, scope, direct));
        crate::compat::cpp_try!(self.new_facts_node(
            list.upcast(),
            Some(ty),
            ValueCategory::LValue,
        ));
        Ok(())
    }

    pub(super) fn aggregate_initialize(
        &self,
        list: Node<'a, BracedInitList>,
        entity: Option<&'a ClassEntity>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let list_ref = list.get();
        if !crate::compat::cpp_try!(self.require_complete(entity))
            || !entity.is_some_and(IsAggregateClass)
        {
            return Err(Self::error(
                self,
                list_ref.base_.location,
                Message::new(c"list-initialization of a class that is not an aggregate"),
            ));
        }
        let entity = entity.must();
        if list_ref.items.has_designators() {
            let ordered = crate::compat::cpp_try!(self.designated_list(list, entity, Some(scope)));
            if self.failed() {
                return Ok(());
            }
            let ordered = ordered.must();
            self.arena_
                .set_ast_paired(list, |b| &b.items, ordered.elements, None);
            self.arena_
                .set_ast_link(list, |b| &b.union_member, ordered.union_member);
        }
        self.empty_list_epoch_
            .set(self.empty_list_epoch_.get().wrapping_add(1));
        let mut next = 0;
        crate::compat::cpp_try!(self.aggregate_members(Some(list), &mut next, entity, scope));
        if next < list_ref.elements.len() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                list_ref.elements.as_slice()[next as usize]
                    .get()
                    .must()
                    .location,
                Message::new(c"too many initializers for the aggregate"),
                false,
            ));
        }
        Ok(())
    }

    pub(super) fn check_c_flexible_initializer(
        &self,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let message = c"initializing a flexible array member is a GNU C extension";
        if let Some(positions) = self.positions_.get()
            && !positions.allow_gnu_c_extension(location, message)?
        {
            return Err(self.error(location, Message::new(message)));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn aggregate_members(
        &self,
        list: Option<Node<'a, BracedInitList>>,
        next: &mut u32,
        entity_ref: &'a ClassEntity,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let mut base = entity_ref.bases.get();
        while let Some(current) = base {
            crate::compat::cpp_try!(self.aggregate_element(
                list,
                next,
                current.entity().r#type.get().must(),
                Some(scope),
                false,
            ));
            base = current.next.get();
        }
        let len = list.map_or(0, |l| l.elements.len());
        if entity_ref.key.get() == TokenKind::KW_UNION {
            let member = ListUnionMemberRef(entity_ref, list, *next);
            if let Some(member) = member
                && (*next < len || !crate::compat::cpp_try!(self.aggregate_default_member(member)))
            {
                crate::compat::cpp_try!(self.aggregate_element(
                    list,
                    next,
                    member.variable.get().must().r#type.get().must(),
                    Some(scope),
                    true,
                ));
            }
            return Ok(());
        }
        let mut member = entity_ref.members.get();
        while let Some(current) = member {
            let variable = current.variable.get().must();
            if current.bit_field.get() && variable.name.is_null() {
                member = current.next.get();
                continue;
            }
            if *next >= len && crate::compat::cpp_try!(self.aggregate_default_member(current)) {
                member = current.next.get();
                continue;
            }
            let ty = variable.r#type.get().must();
            if *next < len
                && self.hosted_.get()
                && ty.kind == TypeKind::Array
                && !ty.has_array_bound()
                && ty.owner.is_null()
                && self.template_depth_.get() == 0
            {
                let list_node = list.must();
                let e = list_node.get().elements.as_slice()[*next as usize]
                    .get()
                    .must();
                let empty_braced = e
                    .downcast::<BracedInitList>()
                    .is_some_and(|braced| braced.elements.is_empty());
                if !empty_braced {
                    let is_flexible_list = self
                        .flexible_list_
                        .get()
                        .is_some_and(|fl| ptr::eq(list_node.as_ptr(), fl.as_ptr()));
                    let is_flexible_class = self
                        .flexible_class_
                        .get()
                        .is_some_and(|fc| ptr::eq(entity_ref, fc));
                    if !current.next.is_null() || !is_flexible_list || !is_flexible_class {
                        return Err(Self::error(
                            self,
                            e.location,
                            Message::new(
                                c"a flexible array member initialized outside the initializer of an object of static storage duration",
                            ),
                        ));
                    }
                    if self.c_source_.get() {
                        Self::check_c_flexible_initializer(self, e.location)?;
                    }
                    self.flexible_given_.set(true);
                }
            }
            crate::compat::cpp_try!(self.aggregate_element(list, next, ty, Some(scope), true,));
            member = current.next.get();
        }
        Ok(())
    }

    fn aggregate_default_member(&self, member: &'a DataMember) -> Result<bool, AnalyzerFailure> {
        let Some(var_handle) = member
            .variable
            .handle()
            .and_then(|e| e.downcast::<VariableEntity>())
        else {
            return Ok(false);
        };
        let variable = var_handle.get();
        if variable.member_initializer.is_null() {
            return Ok(false);
        }
        if variable.initializer_pending().get() {
            crate::compat::cpp_try!(
                self.instantiate_member_initializer(self.arena_.own_graph(var_handle))
            );
        }
        variable.initializer_used().set(true);
        if variable.throwing_initializer().get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        Ok(true)
    }

    pub(super) fn subaggregate_conversion(
        &self,
        ty: &'a Type,
        element: Node<'a, Expr>,
        conversion: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(cls) = ClassOfRef(ty) else {
            return Ok(false);
        };
        Ok(
            crate::compat::cpp_try!(self.same_class_source(cls, element))
                || crate::compat::cpp_try!(self.user_conversion(
                    DraftView::from_ref(element.get().facts.get().must()),
                    ty,
                    conversion,
                    false,
                ))
                || conversion.ambiguous,
        )
    }

    #[inline(never)]
    pub(super) fn aggregate_element(
        &self,
        list: Option<Node<'a, BracedInitList>>,
        next: &mut u32,
        ty: &'a Type,
        scope: Option<ArenaNode<'a, Scope>>,
        complete_object: bool,
    ) -> Result<(), AnalyzerFailure> {
        let len = list.map_or(0, |l| l.elements.len());
        let location = list.map_or(0, |l| l.base_.location);
        if *next >= len {
            if !ty.is_reference() {
                let mut object = ty;
                while let Some(element) = object.array_element() {
                    object = element;
                }
                if let Some(cls) = ClassOfRef(object) {
                    if !IsAggregateClass(cls) {
                        crate::compat::cpp_try!(self.value_initialize(cls, location));
                    } else if cls.empty_list_mark.get() != self.empty_list_epoch_.get() {
                        cls.empty_list_mark.set(self.empty_list_epoch_.get());
                        let mut none = 0;
                        crate::compat::cpp_try!(self.aggregate_members(
                            None,
                            &mut none,
                            cls,
                            scope.must(),
                        ));
                    }
                }
            }
            if ty.is_reference() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"a reference member without an initializer"),
                    false,
                ));
            }
            return Ok(());
        }
        let list = list.must();
        let e = list.get().elements.as_slice()[*next as usize].get().must();
        if let Some(braced) = e.downcast::<BracedInitList>() {
            *next = (*next).wrapping_add(1);
            if !complete_object && ty.unqualified_type().kind == TypeKind::Class {
                let mut initializer = DraftVal::<'a, Initializer>::zeroed();
                initializer.set(|i| &i.kind, InitializerKind::Assign);
                initializer.set_child(|i| &i.expression, Some(e));
                crate::compat::cpp_try!(self.initialize_class_view(
                    ClassOfRef(ty),
                    Some(ty),
                    initializer.as_view(),
                    scope,
                    e.location,
                    false,
                ));
            } else {
                crate::compat::cpp_try!(self.list_initialize(braced, ty, scope.must(), false,));
            }
            return Ok(());
        }
        if e.facts.is_null() && crate::compat::cpp_try!(self.typed(Some(e), scope.must())).is_none()
        {
            *next = (*next).wrapping_add(1);
            return Ok(());
        }
        let mut conversion = ConversionDraft::zeroed();
        if IsSubaggregate(ty)
            && !InitializesSubaggregate(ty, e)
            && !crate::compat::cpp_try!(self.subaggregate_conversion(ty, e, &mut conversion))
        {
            if ty.kind == TypeKind::Array {
                let element_type = ty.element_type().must();
                let mut i = 0;
                while !self.failed() && i < ty.bound && *next < len {
                    crate::compat::cpp_try!(self.aggregate_element(
                        Some(list),
                        next,
                        element_type,
                        scope,
                        true,
                    ));
                    i += 1;
                }
                if !self.failed() && i < ty.bound {
                    crate::compat::cpp_try!(self.aggregate_element(
                        Some(list),
                        next,
                        element_type,
                        scope,
                        true,
                    ));
                }
            } else {
                let first = *next;
                crate::compat::cpp_try!(self.aggregate_members(
                    Some(list),
                    next,
                    ClassOfRef(ty).must(),
                    scope.must(),
                ));
                if *next == first && !self.failed() {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        e.location,
                        Message::new(c"brace elision of an aggregate with no elements"),
                        false,
                    ));
                }
            }
            return Ok(());
        }
        *next = (*next).wrapping_add(1);
        let object = if ty.is_reference() { None } else { Some(ty) };
        if let Some(object) = object
            && object.kind == TypeKind::Array
        {
            crate::compat::cpp_try!(self.check_character_array(
                object,
                e,
                e.get().facts.get().must(),
                e.location,
            ));
            return Ok(());
        }
        if let Some(object) = object
            && let Some(cls) = ClassOfRef(object)
        {
            if !crate::compat::cpp_try!(self.check_resolved(e)) {
                return Ok(());
            }
            if crate::compat::cpp_try!(self.same_class_source(cls, e)) {
                crate::compat::cpp_try!(self.record_copy(
                    cls,
                    (object, e),
                    e.location,
                    false,
                    None,
                    complete_object,
                ));
                return Ok(());
            }
            if conversion.ambiguous {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    e.location,
                    Message::new(c"ambiguous conversion to the member's class"),
                    false,
                ));
                return Ok(());
            }
            let e_facts = DraftView::from_ref(e.get().facts.get().must());
            if conversion.constructor.is_none()
                && !crate::compat::cpp_try!(self.user_conversion(
                    e_facts,
                    object,
                    &mut conversion,
                    false,
                ))
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    e.location,
                    Message::new(c"no conversion to the member's class"),
                    false,
                ));
                return Ok(());
            }
            self.expression_scope_.set(scope);
            crate::compat::cpp_try!(self.apply_user_conversion(
                e_facts,
                &mut conversion,
                e.location,
            ));
            if conversion.constructor.must().is_consteval().get() {
                crate::compat::cpp_try!(self.check_immediate_conversion(e, &conversion));
            }
            crate::compat::cpp_try!(
                self.record_conversion(Self::facts_of_ref(e.get()).must(), &conversion,)
            );
            return Ok(());
        }
        let converted = crate::compat::cpp_try!(self.convert_node(e, ty, false, false));
        if !self
            .aggregate_arguments_
            .get()
            .is_some_and(|args| ptr::eq(list.as_ptr(), args.as_ptr()))
        {
            crate::compat::cpp_try!(self.check_narrowing(e, converted, ty, scope.must(),));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn array_new_list(
        &self,
        expr: Node<'a, NewExpr>,
        list: Node<'a, BracedInitList>,
        element: &'a Type,
        trailing: &mut bool,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut facts: Option<&'a ExprFacts> = None;
        let list_ref = list.get();
        if let Some(literal) = CharacterArrayLiteral(list, element) {
            let Some(string) = crate::compat::cpp_try!(self.typed(Some(literal), scope.must()))
            else {
                return Ok(false);
            };
            if string.r#type.get().must().kind == TypeKind::Array
                && string.flags() & kUserLiteral == 0
            {
                if !InitializesCharacterArray(
                    string.r#type.get().must().element_type().must(),
                    element,
                    self.c_source_.get(),
                ) {
                    return Err(Self::error(
                        self,
                        list_ref.base_.location,
                        Message::new(c"array initialized from a string literal of another kind"),
                    ));
                }
                let array = crate::compat::cpp_try!(self.types_.array(
                    element,
                    string.r#type.get().must().bound,
                    None,
                ));
                facts = Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        list.upcast(),
                        Some(array),
                        ValueCategory::LValue,
                    ))
                    .as_ref(),
                );
            }
        }
        if facts.is_none() {
            let array = crate::compat::cpp_try!(self.types_.array(element, 0, None));
            facts = crate::compat::cpp_try!(self.braced_list(list, Some(array), scope.must(),));
        }
        if self.failed() {
            return Ok(false);
        }
        let Some(facts) = facts else {
            return Ok(false);
        };
        let listed = facts.r#type.get().must().bound;
        *trailing = true;
        let mut bound = Constant::zero();
        if crate::compat::cpp_try!(self.constant_value(
            expr.get().count.node(),
            scope,
            &mut bound,
            false,
        )) {
            let mut kind = IntegralKind::new(0, false, false, false);
            let negative = IntegralKindOf(bound.r#type.must(), &mut kind)
                && kind.is_signed
                && (bound.bits as i64) < 0;
            if !negative && bound.bits < listed {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    list_ref.base_.location,
                    Message::new(c"more initializers than the array new-expression's elements"),
                    false,
                ));
                return Ok(false);
            }
            *trailing = negative || bound.bits > listed;
            let cls = if bound.bits == 0 && listed == 0 {
                ClassOfRef(element)
            } else {
                None
            };
            let constructor = if let Some(cls) = cls {
                crate::compat::cpp_try!(self.implicit_constructor(cls))
            } else {
                None
            };
            *trailing = *trailing || constructor.is_some_and(|c| !c.deleted.get());
        }
        Ok(true)
    }

    pub(super) fn initialize_element(
        &self,
        e: Node<'a, Expr>,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        direct: bool,
    ) -> Result<(), AnalyzerFailure> {
        if e.facts.is_null() && crate::compat::cpp_try!(self.typed(Some(e), scope)).is_none() {
            return Ok(());
        }
        let conversion = crate::compat::cpp_try!(self.convert_node(e, ty, direct, false));
        crate::compat::cpp_try!(self.check_narrowing(e, conversion, ty, scope));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_narrowing(
        &self,
        e: Node<'a, Expr>,
        conversion: Option<&'a Conversion>,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::constant_floating_h::{Binary128Fits, ConvertBinary128};
        use super::constant_interpreter_h::ConstantInterpreter;
        use super::constant_values_h::{Binary128Type, ConstValueDraft, ValueKind};

        if self.c_source_.get() {
            return Ok(true);
        }
        let Some(conversion) = conversion else {
            return Ok(true);
        };
        let facts = e.get().facts.get().must();
        let target = if ty.is_reference() {
            ty.element_type().must().unqualified_type()
        } else {
            ty.unqualified_type()
        };
        let mut source = facts.r#type.get().must().unqualified_type();
        let mut second = conversion.second;
        let mut before: Option<ConversionView<'a>> = None;
        if let Some(ctor) = conversion.constructor.borrow() {
            if ctor.constructor.get() || conversion.after.is_null() {
                return Ok(true);
            }
            let returned = ctor
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            source = (if returned.is_reference() {
                returned.element_type().must()
            } else {
                returned
            })
            .unqualified_type();
            second = conversion.after.borrow().must().second;
            before = Some(conversion.as_view_before_after());
        }
        let mut narrowing = false;
        if second == ValueConversion::FloatingIntegral {
            if !IsFloating(source) && Binary128Type(target) {
                let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
                let mut original = ConstValueDraft::zero();
                let known = if before.is_some() {
                    crate::compat::cpp_try!(interpreter.evaluate_after(e, before, &mut original,))
                } else {
                    crate::compat::cpp_try!(interpreter.evaluate(e, false, &mut original))
                };
                let mut converted = original;
                narrowing = !known
                    || original.kind != ValueKind::Integer
                    || !crate::compat::cpp_try!(ConvertBinary128(&mut converted, target))
                    || !crate::compat::cpp_try!(ConvertBinary128(&mut converted, source))
                    || converted.bits() != original.bits()
                    || converted.high_bits() != original.high_bits();
            } else {
                let mut value = Constant::zero();
                narrowing = IsFloating(source)
                    || !crate::compat::cpp_try!(self.narrowing_constant(
                        e,
                        before,
                        scope,
                        Some(&mut value),
                        None,
                    ))
                    || !ExactlyFloating(&value, target);
            }
        } else if second == ValueConversion::FloatingConversion
            && !(FloatingRank(target.fundamental) > FloatingRank(source.fundamental)
                || FloatingRepresentation(target.fundamental)
                    == FloatingRepresentation(source.fundamental))
        {
            if Binary128Type(source) {
                let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
                let mut value = ConstValueDraft::zero();
                let known = if before.is_some() {
                    crate::compat::cpp_try!(interpreter.evaluate_after(e, before, &mut value,))
                } else {
                    crate::compat::cpp_try!(interpreter.evaluate(e, false, &mut value))
                };
                narrowing = !known || !crate::compat::cpp_try!(Binary128Fits(&value, target));
            } else {
                let mut value = LongDouble::from_unsigned(0);
                let representation = FloatingRepresentation(target.fundamental);
                narrowing = !crate::compat::cpp_try!(self.narrowing_constant(
                    e,
                    before,
                    scope,
                    None,
                    Some(&mut value),
                )) || if representation == FundamentalType::Float {
                    value.to_float().is_infinite()
                } else if representation == FundamentalType::Float16 {
                    matches!(
                        value.abs().compare(LongDouble::from_unsigned(65520)),
                        Some(std::cmp::Ordering::Equal | std::cmp::Ordering::Greater)
                    )
                } else if representation == FundamentalType::BFloat16 {
                    matches!(
                        value
                            .abs()
                            .compare(LongDouble::from_words(511u64 << 55, 16383 + 127)),
                        Some(std::cmp::Ordering::Equal | std::cmp::Ordering::Greater)
                    )
                } else {
                    value.to_double().is_infinite()
                };
            }
        } else if second == ValueConversion::PointerBoolean
            && (source.kind != TypeKind::Fundamental
                || source.fundamental != FundamentalType::NullptrT)
            || second == ValueConversion::Boolean && IsFloating(source)
        {
            narrowing = true;
        } else if second == ValueConversion::IntegralConversion
            || (second == ValueConversion::Boolean && IsIntegralOrUnscopedEnum(source))
        {
            let mut to = IntegralKind::new(0, false, false, false);
            let mut from = to;
            if !IntegralKindOf(target, &mut to) || !IntegralKindOf(source, &mut from) {
                return Ok(true);
            }
            if source.kind == TypeKind::Enum {
                let enumeration = source.entity.get_as::<EnumEntity>().must();
                if !enumeration.fixed.get() && !enumeration.negative.get() && from.is_signed {
                    from.is_signed = false;
                    from.bits = from.bits.wrapping_sub(1);
                }
            }
            if (to.bits < from.bits
                || (to.bits == from.bits && to.is_signed != from.is_signed)
                || (!to.is_signed && from.is_signed))
                && (before.is_some() || !BitFieldRangeFits(facts, from, to))
            {
                let mut value = Constant::zero();
                narrowing = !crate::compat::cpp_try!(self.narrowing_constant(
                    e,
                    before,
                    scope,
                    Some(&mut value),
                    None,
                )) || !Representable(&value, to);
            }
        }
        if narrowing && (!self.ignore_narrowing_.get() || self.soft_substitution_.get() != 0) {
            return Self::substitution_error(
                self,
                e.location,
                Message::new(c"narrowing conversion in list-initialization"),
                false,
            );
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn narrowing_constant(
        &self,
        e: Node<'a, Expr>,
        before: Option<ConversionView<'a>>,
        scope: ArenaNode<'a, Scope>,
        integer: Option<&mut Constant<'a>>,
        floating: Option<&mut LongDouble>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::constant_interpreter_h::ConstantInterpreter;
        use super::constant_values_h::{ConstValueDraft, HeldAsConstant, ValueKind};

        if before.is_none() {
            return if let Some(integer) = integer {
                self.constant_value(Some(e), Some(scope), integer, false)
            } else {
                self.floating_constant(Some(e), None, floating.must())
            };
        }
        let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
        let mut result = ConstValueDraft::zero();
        if !crate::compat::cpp_try!(interpreter.evaluate_after(e, before, &mut result)) {
            return Ok(false);
        }
        if let Some(integer) = integer
            && result.kind == ValueKind::Integer
            && HeldAsConstant(&result)
        {
            *integer = Constant {
                bits: result.bits(),
                r#type: result.r#type(),
            };
        } else if let Some(floating) = floating
            && result.kind == ValueKind::Floating
        {
            *floating = result.floating().value;
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn record_default_arguments(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        clause: &'a ParameterClause,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let function_ref = function.as_ref();
        let ty = function_ref.base.r#type.get().must().canonical_type();
        let count = ty.param_count();
        if clause.parameters.len() != count {
            return Ok(());
        }
        for i in 0..count {
            let parameter = clause.parameters.as_slice()[i as usize].get().must();
            let Some(initializer) = parameter.get().default_argument.get() else {
                continue;
            };
            if function_ref.default_arguments.is_null() {
                let slice = crate::compat::cpp_try!(
                    self.arena_
                        .alloc_zeroed_cell_slice::<Link<Expr>>(count as usize)
                );
                function.set_packed_cell_slice(|f| &f.default_arguments, slice);
            } else if !function_ref.default_arguments_slice().must()[i as usize].is_null() {
                return Err(Self::error(
                    self,
                    parameter.location,
                    Message::new(c"default argument redefined"),
                ));
            }
            let Some(expr) = initializer.get().expression.get() else {
                return Err(Self::error(
                    self,
                    parameter.location,
                    Message::new(c"a default argument without an expression"),
                ));
            };
            let defaults = function_ref.default_arguments_slice().must();
            self.arena_
                .own_ref(&defaults[i as usize])
                .set_link_node(|l| l, Some(expr));
        }
        if Self::instance_class(function_ref.base.owner.get()) {
        } else if function_ref.member.get() && self.class_depth_.get() != 0 {
            let mut deferred = super::declaration_records_h::DeferredBody::empty();
            deferred.function = Some(function);
            deferred.r#type = Some(ty);
            deferred.parameters = Some(RefNode::from_ref(clause));
            deferred.parent = Some(scope);
            crate::compat::cpp_try!(self.deferred_.push(deferred));
        } else {
            crate::compat::cpp_try!(self.type_default_arguments(
                function,
                RefNode::from_ref(clause),
                Some(scope),
            ));
        }
        if let Some(defaults) = function_ref.default_arguments_slice() {
            let mut seen = false;
            for i in 0..count {
                if !defaults[i as usize].is_null() {
                    seen = true;
                } else if seen {
                    return Err(Self::error(
                        self,
                        clause.location,
                        Message::new(c"missing default argument after a parameter with one"),
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn record_template_default_arguments(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        clause: RefNode<'a, ParameterClause>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let function_ref = function.as_ref();
        let count = function_ref
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count();
        let clause_ref = clause.get();
        if clause_ref.parameters.len() != count {
            return Ok(());
        }
        for i in 0..count {
            let p = clause_ref.parameters.as_slice()[i as usize].get().must();
            let Some(expr) = p
                .get()
                .default_argument
                .get()
                .and_then(|initializer| initializer.get().expression.get())
            else {
                continue;
            };
            if function_ref.default_arguments.is_null() {
                let slice = crate::compat::cpp_try!(
                    self.arena_
                        .alloc_zeroed_cell_slice::<Link<Expr>>(count as usize)
                );
                function.set_packed_cell_slice(|f| &f.default_arguments, slice);
            } else if !function_ref.default_arguments_slice().must()[i as usize].is_null() {
                return Err(Self::error(
                    self,
                    p.location,
                    Message::new(c"default argument redefined"),
                ));
            }
            let defaults = function_ref.default_arguments_slice().must();
            self.arena_
                .own_ref(&defaults[i as usize])
                .set_link_node(|l| l, Some(expr));
            let head = head_ref(function_ref).must();
            self.arena_
                .own_ref(head)
                .set_same_link(|h| &h.argument_defaults, Some(scope));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn list_argument(
        &self,
        list: Node<'a, BracedInitList>,
        parameter: &'a Type,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if let Some(element) =
            crate::compat::cpp_try!(self.reference_list_element(list, parameter, Some(scope)))
        {
            crate::compat::cpp_try!(self.initialize_element(element, parameter, scope, false));
            crate::compat::cpp_try!(self.new_facts_node(
                list.upcast(),
                Some(parameter),
                ValueCategory::LValue,
            ));
            return Ok(());
        }
        if self.failed() {
            return Ok(());
        }
        let target = if parameter.is_reference() {
            parameter.element_type().must()
        } else {
            parameter
        };
        let list_ref = list.get();
        if parameter.is_reference() && list_ref.elements.len() == 1 {
            let element = list_ref.elements.as_slice()[0].get().must();
            if element.kind != ExprKind::BracedInit {
                let source = if let Some(facts) = element.get().facts.get() {
                    Some(facts)
                } else {
                    crate::compat::cpp_try!(self.typed(Some(element), scope))
                };
                if let Some(source) = source
                    && let Some(source_type) = source.r#type.get()
                    && crate::compat::cpp_try!(
                        self.conversions().reference_related(target, source_type)
                    )
                {
                    crate::compat::cpp_try!(
                        self.initialize_element(element, parameter, scope, false,)
                    );
                    let facts = crate::compat::cpp_try!(self.new_facts_node(
                        list.upcast(),
                        Some(source_type),
                        source.category(),
                    ));
                    facts.set_identity_link(
                        |f| &f.conversion,
                        element.get().facts.get().must().conversion.borrow(),
                    );
                    self.arena_
                        .set_ast_link_node(list, |b| &b.result_source, Some(element));
                    return Ok(());
                }
            }
        }
        let mut qualified = target;
        while let Some(element) = qualified.array_element() {
            qualified = element;
        }
        if parameter.kind == TypeKind::LValueReference
            && qualified.cv & (kConst | kVolatile) != kConst
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(
                    c"an lvalue reference to a type that is not const bound to a list's temporary",
                ),
                false,
            ));
            return Ok(());
        }
        if self.initializer_list_element(Some(target)).is_some() {
            crate::compat::cpp_try!(self.initializer_list_object(list, target, scope));
            return Ok(());
        }
        if target.kind == TypeKind::Array {
            crate::compat::cpp_try!(self.list_initialize(list, target, scope, false));
            if !self.failed() {
                Self::facts_of_ref(&list_ref.base_)
                    .must()
                    .set_category(ValueCategory::PRValue);
            }
            return Ok(());
        }
        if let Some(cls) = ClassOfRef(target) {
            if !crate::compat::cpp_try!(self.require_complete(Some(cls))) || cls.scope.is_null() {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"initialization of an incomplete class object"),
                ));
            }
            if !crate::compat::cpp_try!(self.check_abstract_object(Some(target), location)) {
                return Ok(());
            }
            let mut view = DraftVal::<'a, Initializer>::zeroed();
            view.set(|i| &i.kind, InitializerKind::Assign);
            view.set_child(|i| &i.expression, Some(list.upcast()));
            view.set(|i| &i.location, location);
            crate::compat::cpp_try!(self.initialize_class_view(
                Some(cls),
                Some(target),
                view.as_view(),
                Some(scope),
                location,
                true,
            ));
            if let Some(facts) = Self::facts_of_ref(&list_ref.base_) {
                self.arena_
                    .own_ref(facts)
                    .set_link_ref(|f| &f.r#type, Some(target));
            }
            return Ok(());
        }
        crate::compat::cpp_try!(self.list_initialize(
            list,
            target.unqualified_type(),
            scope,
            false
        ));
        Self::facts_of_ref(&list_ref.base_)
            .must()
            .set_category(ValueCategory::PRValue);
        Ok(())
    }

    pub(super) fn default_argument_scope(
        &self,
        expression: Node<'_, Expr>,
        fallback: Option<ArenaNode<'a, Scope>>,
    ) -> Option<ArenaNode<'a, Scope>> {
        let index = self
            .default_argument_scope_index_
            .find(expression.as_ptr().cast());
        if index != super::pointer_map_h::PointerMap::kMissing {
            Some(self.default_argument_scopes_.at(index as usize))
        } else {
            fallback
        }
    }

    #[inline(never)]
    pub(super) fn type_default_arguments(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        clause: RefNode<'a, ParameterClause>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        let clause_ref = clause.get();
        if self.template_depth_.get() != 0 {
            for slot in clause_ref.parameters.as_slice() {
                let p = slot.get().must().get();
                if let Some(default_arg) = p.default_argument.get()
                    && let Some(expr) = default_arg.get().expression.get()
                {
                    let default_scope = self.default_argument_scope(expr, scope);
                    crate::compat::cpp_try!(self.expression_walk(
                        Some(expr),
                        default_scope.must(),
                        false,
                    ));
                }
            }
            return Ok(());
        }
        let saved_defaults = self.default_argument_scope_.get();
        self.with_isolated_body_context(BodyContext::zeroed(), || -> Result<(), AnalyzerFailure> {
            let ty = function.as_ref().base.r#type.get().must().canonical_type();
            for i in 0..ty.param_count() {
                let Some(initializer) = clause_ref.parameters.as_slice()[i as usize]
                    .get()
                    .must()
                    .get()
                    .default_argument
                    .get()
                else {
                    continue;
                };
                let expr = initializer.get().expression.get().must();
                let parameters = self.default_argument_scope(expr, scope);
                let typed =
                    self.with_default_argument_demand(expr, || -> Result<bool, AnalyzerFailure> {
                        self.default_argument_scope_
                            .set(parameters.map(ArenaNode::as_ref));
                        self.update_body(|context| {
                            context.closure_context = Some(function.as_graph_ref().upcast());
                            context.default_argument = i;
                            context.default_argument_parent = scope;
                        });
                        let parameter = ty.param_list()[i as usize];
                        if let Some(braced) = expr.downcast::<BracedInitList>() {
                            crate::compat::cpp_try!(self.list_argument(
                                braced,
                                parameter,
                                parameters.must(),
                                expr.location,
                            ));
                            return Ok(false);
                        }
                        crate::compat::cpp_try!(self.typed(Some(expr), parameters.must(),));
                        if self.deferred_reserved_call() {
                            return Ok(true);
                        }
                        crate::compat::cpp_try!(self.convert_node(expr, parameter, false, false));
                        let cls = if parameter.is_reference() {
                            None
                        } else {
                            ClassOfRef(parameter)
                        };
                        if let Some(cls) = cls
                            && crate::compat::cpp_try!(self.same_class_source(cls, expr))
                        {
                            self.expression_scope_.set(parameters);
                            crate::compat::cpp_try!(self.record_copy(
                                cls,
                                (parameter, expr),
                                expr.location,
                                false,
                                None,
                                true,
                            ));
                        }
                        Ok(false)
                    });
                if crate::compat::cpp_try!(typed) {
                    break;
                }
            }
            self.default_argument_scope_.set(saved_defaults);
            Ok(())
        })
    }

    pub(super) fn defer_default_function(
        &self,
        function: &'a FunctionEntity,
        call: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if self.default_argument_demand_.is_null() {
            return Ok(false);
        }
        let node = crate::compat::cpp_try!(self.arena_.alloc_node(DemandList {
            function: Link::null(),
            call: Cell::new(call),
            next: SameArenaLink::null(),
        }));
        node.set_link_ref(|d| &d.function, Some(function));
        self.default_argument_demand_.with_top_mut(|demands| {
            if let Some(tail) = demands.tail {
                tail.set_same_link(|d| &d.next, Some(node));
            } else {
                demands.head = Some(node);
            }
            demands.tail = Some(node);
        });
        Ok(true)
    }

    pub(super) fn use_default_argument(
        &self,
        expression: Node<'a, Expr>,
    ) -> Result<(), AnalyzerFailure> {
        let index = self
            .default_argument_demand_index_
            .find(expression.as_ptr().cast());
        if index == super::pointer_map_h::PointerMap::kMissing {
            return Ok(());
        }
        let mut demand = self
            .default_argument_demands_
            .at(index as usize)
            .map(ArenaNode::as_ref);
        while let Some(current) = demand {
            if let Some(function) = current.function.get() {
                crate::compat::cpp_try!(self.odr_use_ref(function, current.call.get(), None));
            }
            demand = current.next.get();
        }
        Ok(())
    }

    pub(super) fn name_local_type(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        if !self.semantic() || !entity.local_label.is_null() {
            return Ok(());
        }
        let mut buffer = [0u8; 40];
        let prefix = b"__local_type";
        buffer[..prefix.len()].copy_from_slice(prefix);
        let number = self.graph_.local_types.get().wrapping_add(1);
        self.graph_.local_types.set(number);
        let mut digits = [0u8; 10];
        let mut n = number;
        let mut count = 0usize;
        loop {
            digits[count] = b'0' + (n % 10) as u8;
            count += 1;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let mut length = prefix.len();
        while count > 0 {
            count -= 1;
            buffer[length] = digits[count];
            length += 1;
        }
        let label = crate::compat::cpp_try!(self.copy_label_bytes(&buffer[..length]));
        entity.set_cstr_link(|e| &e.local_label, Some(label));
        Ok(())
    }
}
