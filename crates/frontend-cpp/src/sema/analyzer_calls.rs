//! Lookup, ranking, template preparation, call dispatch and concrete consumers.
use super::analysis_records_h::{Candidate, Ordering, Resolution};
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CallExpr, Expr, ExprKind, IdExpr, LiteralExpr, MemberExpr,
    ParenExpr, UnaryExpr,
};
use super::ast_names_h::{Name, NameComponentKind};
use super::ast_types_h::{Initializer, InitializerKind, ParameterClause};
use super::conversions_h::{
    ClassOfRef, ConversionRules, IsIntegralOrUnscopedEnum, IsVoid, Operand,
};
use super::entity_records_h::{ClassEntity, DataMember, Entity, NamespaceEntity};
use super::expression_facts_h::{
    CArrayPointerExtension, Conversion, ConversionDraft, ConversionForm, ConversionRank, ExprFacts,
    LvalueTransform, ValueCategory, ValueConversion, kBoundMember, kDirectCall, kFolded,
    kImplicitThis, kOperatorCall, kOverloadSet, kPseudoDestructor, kUserConverted, kUserLiteral,
    kVirtualCall,
};
use super::function_records_h::{
    BuiltinFunction, CopyKind, DeductionGuideKind, FunctionEntity, IgnoredByOverloadResolution,
};
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::kGnuLibraryStringCompare;
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{ConvertIntegral, IntegralKind, IntegralKindOf, IsIntegralType};
use super::lookup_h::{LookupFilter, LookupResult, NameLookup};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, FunctionList, Scope, ScopeKind};
use super::semantic_types_h::{RefQualifier, Type, TypeKind, kConst, kVolatile};
use super::small_list_h::SmallList;
use super::string_literals_h::ReadStringCodeUnits;
use super::template_records_h::{TemplateRole, TypeList};
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::arena_h::{ArenaNode, InArena};
use crate::compat::byte_string::StringError;
use crate::compat::derived::GraphRef;
use crate::compat::node::{DraftVal, DraftView, Node};
use crate::compat::reentrant::Slot;
use crate::compat::{BadAlloc, vector};
use std::ptr;

#[cold]
#[inline(never)]
pub(super) fn missing_invariant() -> ! {
    panic!("missing sema invariant")
}

#[inline(always)]
fn req<T>(value: Option<T>) -> T {
    match value {
        Some(value) => value,
        None => missing_invariant(),
    }
}

#[inline(always)]
pub(super) fn view_operand<'a>(facts: &DraftView<'a, ExprFacts>) -> Operand<'a> {
    Operand {
        r#type: facts.link_ref(|f| &f.r#type),
        category: facts.get().category(),
        flags: facts.get().flags() as u16,
    }
}

struct RestoreVec<'s, T: Copy> {
    slot: &'s Slot<Vec<T>>,
    saved: Vec<T>,
}

impl<T: Copy> Drop for RestoreVec<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        self.slot.swap(&mut self.saved);
    }
}

#[derive(Clone, Copy)]
enum CallArgs<'s, 'a> {
    Nodes(&'s [Option<Node<'a, Expr>>]),
    Synthetic {
        r#type: &'a Type,
        category: ValueCategory,
    },
}

pub fn DeferredBuiltinName(name: &Name) -> bool {
    if name.global || name.components.len() != 1 {
        return false;
    }
    let last = name.last_component();
    if last.kind != NameComponentKind::Identifier || last.has_arguments {
        return false;
    }
    last.identifier()
        .is_some_and(|ident| ident.spelling_bytes().starts_with(b"__builtin_"))
}

fn IsStaticMemberFunction(facts: &ExprFacts) -> bool {
    (facts.flags() & kOverloadSet) == 0
        && facts
            .entity
            .handle()
            .and_then(|entity| entity.downcast::<FunctionEntity>())
            .is_some_and(|function| function.is_static.get())
}

fn StringArgument<'t>(expr: Node<'t, Expr>) -> Option<Node<'t, LiteralExpr>> {
    let expr = WithoutParentheses(expr);
    let mut kind = IntegralKind::new(0, false, false, false);
    let literal = expr.downcast::<LiteralExpr>()?;
    let facts = req(expr.get().facts.get());
    let ty = req(facts.r#type.get());
    if ty.kind == TypeKind::Array
        && facts.flags() & kUserLiteral == 0
        && IntegralKindOf(req(ty.element_type()), &mut kind)
        && kind.bits == 8
    {
        Some(literal)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn FoldStringComparison(
    expr: Node<'_, CallExpr>,
    function: &Type,
    result: &ExprFacts,
) -> Result<(), StringError> {
    let args = expr.get().arguments.as_slice();
    let Some(left) = StringArgument(req(args[0].get())) else {
        return Ok(());
    };
    let Some(right) = StringArgument(req(args[1].get())) else {
        return Ok(());
    };
    let mut limit = u64::MAX;
    if args.len() == 3 {
        let bound = WithoutParentheses(req(args[2].get()));
        let mut kind = IntegralKind::new(0, false, false, false);
        if bound.kind != ExprKind::Literal {
            return Ok(());
        }
        let bound_facts = req(bound.get().facts.get());
        if !IsIntegralType(req(bound_facts.r#type.get()))
            || !IntegralKindOf(function.param_list()[2], &mut kind)
        {
            return Ok(());
        }
        limit = ConvertIntegral(bound_facts.value(), kind);
    }

    let mut left_scratch = Vec::new();
    let mut right_scratch = Vec::new();
    let a = ReadStringCodeUnits(left, &mut left_scratch, None)?;
    let b = ReadStringCodeUnits(right, &mut right_scratch, None)?;
    if !a.has_units() || !b.has_units() {
        return Ok(());
    }
    let count = limit.min(a.size().min(b.size()) as u64);
    let mut sign = 0i32;
    for i in 0..count {
        let x = a.unit(i as usize) as u8;
        let y = b.unit(i as usize) as u8;
        if x != y || x == 0 {
            sign = if x < y { -1 } else { i32::from(x > y) };
            break;
        }
    }
    result.or_flags(kFolded);
    result.set_value(sign as u64);
    Ok(())
}

#[inline(always)]
fn QualifiedCalleeNode(e: Node<'_, Expr>) -> bool {
    if let Some(member) = e.downcast::<MemberExpr>() {
        return member.get().member.get().is_some_and(|m| m.qualified());
    }
    // Kind Id exactly, as the C++ tests: a concept-id shares IdExpr's record.
    e.kind == ExprKind::Id
        && e.downcast::<IdExpr>()
            .and_then(|id| id.get().name.get())
            .is_some_and(|n| n.qualified())
}

fn QualifiedCallee(callee: Node<'_, Expr>) -> bool {
    QualifiedCalleeNode(WithoutParentheses(callee))
}

fn DesignatingName<'t>(mut callee: Node<'t, Expr>, levels: &mut u32) -> Option<Node<'t, IdExpr>> {
    *levels = 0;
    callee = WithoutParentheses(callee);
    while let Some(unary) = callee.downcast::<UnaryExpr>() {
        let u = unary.get();
        if u.op != TokenKind::OP_AMP && u.op != TokenKind::OP_STAR {
            return None;
        }
        callee = WithoutParentheses(req(u.operand.get()));
        *levels = levels.wrapping_add(1);
    }
    // Kind Id exactly, as the C++ tests: a concept-id (kind Concept) shares
    // IdExpr's record and designates no function.
    if callee.kind != ExprKind::Id {
        return None;
    }
    callee.downcast::<IdExpr>()
}

impl<'a> Analyzer<'a> {
    pub(super) fn result_category<'t>(result: &'t Type, category: &mut ValueCategory) -> &'t Type {
        if result.kind == TypeKind::LValueReference
            || (result.kind == TypeKind::RValueReference
                && result
                    .referee()
                    .is_some_and(|referee| referee.kind == TypeKind::Function))
        {
            *category = ValueCategory::LValue;
            return req(result.element_type());
        }
        if result.kind == TypeKind::RValueReference {
            *category = ValueCategory::XValue;
            return req(result.element_type());
        }
        *category = ValueCategory::PRValue;
        if result.unqualified_type().kind == TypeKind::Class {
            result
        } else {
            result.unqualified_type()
        }
    }

    pub(super) fn NonstaticMemberName(facts: Option<&ExprFacts>) -> bool {
        let Some(facts) = facts else {
            return false;
        };
        (facts.flags() & kBoundMember) != 0
            && (facts.flags() & kOverloadSet) == 0
            && !IsStaticMemberFunction(facts)
    }

    pub(super) fn object_sequence(
        &self,
        object: &DraftView<'a, ExprFacts>,
        function: &'a FunctionEntity,
        ranking: bool,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let owner: &'a Type = if ranking {
            req(object.link_ref(|f| &f.r#type)).unqualified_type()
        } else {
            req(req(req(function.base.owner.get()).entity.get())
                .r#type
                .get())
        };
        let fn_type = req(function.base.r#type.get());
        let r#ref = fn_type.canonical_type().r#ref;
        let qualified = crate::compat::cpp_try!(self.types_.qualified(owner, fn_type.function_cv));
        let parameter = crate::compat::cpp_try!(
            self.types_
                .reference(qualified, r#ref == RefQualifier::RValue)
        );
        let mut operand = view_operand(object);
        if r#ref == RefQualifier::None {
            operand.category = ValueCategory::LValue;
        }
        if !crate::compat::cpp_try!(self.conversions().implicit(&operand, parameter, false, out)) {
            return Ok(false);
        }
        out.implicit_object = r#ref == RefQualifier::None;
        if r#ref == RefQualifier::None {
            out.rvalue_reference = false;
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn note_added_default_arguments(
        &self,
        function: &'a FunctionEntity,
        clause: &ParameterClause,
    ) -> Result<(), BadAlloc> {
        let count = req(function.base.r#type.get())
            .canonical_type()
            .param_count();
        if clause.parameters.len() != count {
            return Ok(());
        }
        let fn_key = ptr::from_ref(function).cast();
        let mut first = self.added_defaults_.find(fn_key);
        let params = clause.parameters.as_slice();
        let mut i = 0u32;
        while i < count {
            if req(params[i as usize].get()).default_argument.is_null() {
                i = i.wrapping_add(1);
                continue;
            }
            if first == PointerMap::kMissing {
                first = self.added_default_ordinals_.len() as u32;
                crate::compat::cpp_try!(self.added_defaults_.set(fn_key, first));
                let size = self.added_default_ordinals_.len() + count as usize;
                crate::compat::cpp_try!(self.added_default_ordinals_.resize(size, 0));
            }
            let at = first.wrapping_add(i) as usize;
            let point = self.definition_point();
            self.added_default_ordinals_.set_at(at, point);
            i = i.wrapping_add(1);
        }
        Ok(())
    }

    pub(super) fn default_argument_visible(&self, function: &FunctionEntity, index: u32) -> bool {
        if self.added_default_ordinals_.is_empty() || self.names_.limit() == NameLookup::kNoLimit {
            return true;
        }
        let first = self.added_defaults_.find(ptr::from_ref(function).cast());
        first == PointerMap::kMissing
            || self
                .added_default_ordinals_
                .at(first.wrapping_add(index) as usize)
                <= self.names_.limit()
    }

    pub(super) fn PerfectSequence(
        conversion: &ConversionDraft<'_>,
        argument: Option<&ExprFacts>,
    ) -> bool {
        let Some(argument) = argument else {
            return false;
        };
        let Some(arg_type) = argument.r#type.get() else {
            return false;
        };
        if argument.flags() & kOverloadSet != 0 {
            return false;
        }
        Self::perfect_sequence_value(conversion, arg_type, argument.category())
    }

    #[inline(always)]
    fn perfect_sequence_value(
        conversion: &ConversionDraft<'_>,
        arg_type: &Type,
        category: ValueCategory,
    ) -> bool {
        if conversion.rank != ConversionRank::Exact
            || conversion.second != ValueConversion::None
            || conversion.qualification
            || conversion.constructor.is_some()
            || conversion.initializer_list
        {
            return false;
        }
        if conversion.form == ConversionForm::Standard {
            return conversion.first == LvalueTransform::None
                || conversion.first == LvalueTransform::LvalueToRvalue;
        }
        if conversion.form != ConversionForm::Reference
            || conversion.temporary
            || conversion.function_lvalue
            || conversion.first != LvalueTransform::None
        {
            return false;
        }
        let Some(result) = conversion.result else {
            return false;
        };
        if !ptr::eq(result.unqualified_type(), arg_type.unqualified_type())
            || result.cv != arg_type.cv
        {
            return false;
        }
        conversion.rvalue_reference == (category != ValueCategory::LValue)
    }
}

impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    fn c_transparent_union_sequence(
        &self,
        argument: Node<'a, Expr>,
        ty: &'a Type,
        conversion: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if self.implicit_sequence(argument, ty, conversion)? {
            return Ok(true);
        }
        let facts = req(argument.get().facts.get());
        if facts.r#type.is_null() {
            return Ok(false);
        }
        let source = self.decayed(facts)?;
        let mut fallback: Option<&'a DataMember> = None;
        let mut pointer_conversion = ConversionDraft::zeroed();
        let record = req(ClassOfRef(ty));
        let mut members = record.members.get();
        while let Some(member) = members {
            let destination = req(req(member.variable.get()).r#type.get()).unqualified_type();
            if self
                .conversions()
                .c_type_compatible(source, destination, false)?
                && self.implicit_sequence(argument, destination, conversion)?
            {
                return Ok(true);
            }
            if fallback.is_none()
                && destination.kind == TypeKind::Pointer
                && self.implicit_sequence(argument, destination, &mut pointer_conversion)?
            {
                fallback = Some(member);
            }
            members = member.next.get();
        }
        if fallback.is_none() {
            return Ok(false);
        }
        *conversion = pointer_conversion;
        Ok(true)
    }

    pub(super) fn implicit_sequence(
        &self,
        argument: Node<'a, Expr>,
        parameter: &'a Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        self.implicit_sequence_for_overload(argument, parameter, out, false)
    }

    fn implicit_sequence_for_overload(
        &self,
        argument: Node<'a, Expr>,
        parameter: &'a Type,
        out: &mut ConversionDraft<'a>,
        c_overload: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(list) = argument.downcast::<BracedInitList>() {
            return self.list_sequence(Some(list), parameter, out);
        }
        let facts = argument.get().facts.get();
        if Self::NonstaticMemberName(facts) {
            return Ok(false);
        }
        let facts = req(facts);
        if facts.flags() & kOverloadSet != 0 {
            let selected = crate::compat::cpp_try!(self.select_overloaded(
                facts,
                parameter,
                argument.get().location,
                false,
            ));
            let Some(selected) = selected else {
                return Ok(false);
            };
            if facts.flags() & kBoundMember != 0 && !selected.is_static.get() {
                return Ok(false);
            }
            *out = ConversionDraft::zeroed();
            out.target = Some(parameter);
            out.result = Some(parameter);
            out.rank = ConversionRank::Exact;
            out.form = if parameter.is_reference() {
                ConversionForm::Reference
            } else {
                ConversionForm::Standard
            };
            out.function_lvalue = parameter.is_reference();
            out.rvalue_reference = parameter.kind == TypeKind::RValueReference;
            out.first = if parameter.is_reference() {
                LvalueTransform::None
            } else {
                LvalueTransform::FunctionToPointer
            };
            return Ok(true);
        }
        if IsVoid(req(facts.r#type.get())) {
            return Ok(false);
        }
        let admits_c_null = move || {
            parameter.kind == TypeKind::Pointer
                || (self.c23_.get()
                    && self
                        .types_
                        .fundamental_ref(FundamentalType::NullptrT)
                        .is_some_and(|nt| ptr::eq(parameter.unqualified_type(), nt)))
        };
        if c_overload {
            if admits_c_null() {
                self.note_c_null_constant(argument)?;
            }
            return self
                .conversions()
                .c_overload(&Self::operand_of(facts), parameter, out);
        }
        let operand = Self::operand_of(facts);
        if crate::compat::cpp_try!(self.conversions().implicit(&operand, parameter, false, out)) {
            return Ok(true);
        }
        if self.c_source_.get() && admits_c_null() && self.note_c_null_constant(argument)? {
            return self
                .conversions()
                .implicit(&Self::operand_of(facts), parameter, false, out);
        }
        if self.standard_only_.get() {
            return Ok(false);
        }
        let direct = self.direct_class_.get().is_some_and(|direct_class| {
            parameter.is_reference()
                && ptr::eq(
                    req(parameter.element_type()).unqualified_type(),
                    direct_class.base.r#type.ptr(),
                )
        });
        Ok(crate::compat::cpp_try!(self.user_conversion(
            DraftView::from_ref(facts),
            parameter,
            out,
            direct,
        )) || out.ambiguous)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn argument_dependent(
        &self,
        arguments: &[Option<Node<'a, Expr>>],
        name: &'a Identifier,
        bound: bool,
    ) -> Result<(), AnalyzerFailure> {
        self.adl_namespaces_.clear();
        self.adl_enclosing_.clear();
        self.adl_classes_.clear();
        self.association_epoch_
            .set(self.association_epoch_.get().wrapping_add(1));
        for &arg in arguments {
            let facts = req(req(arg).get().facts.get());
            if let Some(ty) = facts.r#type.get()
                && facts.flags() & kOverloadSet == 0
            {
                crate::compat::cpp_try!(self.associated(ty, 0));
            } else if facts.flags() & kOverloadSet != 0 {
                let mut node = facts.functions();
                while let Some(current) = node {
                    let function =
                        req(req(current.binding.get()).entity.get_as::<FunctionEntity>());
                    crate::compat::cpp_try!(self.associated(req(function.base.r#type.get()), 0));
                    node = current.next.get();
                }
            }
        }
        let epoch = self.association_epoch_.get();
        for i in 0..self.adl_enclosing_.len() {
            let cls = self.adl_enclosing_.at(i);
            if cls.association_mark.get() == epoch {
                continue;
            }
            cls.association_mark.set(epoch);
            crate::compat::cpp_try!(self.adl_classes_.push(cls));
        }
        let mut i = 0;
        while i < self.adl_namespaces_.len() {
            let scope = self.adl_namespaces_.at(i);
            let scope_ref = scope.get();
            let entity = req(scope_ref.entity.get_as::<NamespaceEntity>());
            let mut member = entity.inline_members.get();
            while let Some(m) = member {
                crate::compat::cpp_try!(self.associate(req(m.scope.handle())));
                member = m.next.get();
            }
            if entity.is_inline.get()
                && let Some(parent) = scope_ref.parent.handle()
            {
                crate::compat::cpp_try!(self.associate(parent));
            }
            if let Some(found) = self.names_.find_index(scope_ref, name) {
                let mut node = if bound {
                    crate::compat::cpp_try!(self.names_.functions(found))
                } else {
                    self.names_.entry_at(found).functions
                };
                while let Some(current) = node {
                    let func = req(
                        req(current.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity)
                    )
                    .cast::<FunctionEntity>();
                    crate::compat::cpp_try!(self.adl_functions_.push(func));
                    node = current.get_same_link(|n| &n.next);
                }
            }
            i += 1;
        }
        let limit = if bound {
            self.names_.limit()
        } else {
            NameLookup::kNoLimit
        };
        for i in 0..self.adl_classes_.len() {
            let cls = self.adl_classes_.at(i);
            let mut node = cls
                .scope
                .get()
                .and_then(|scope| self.names_.friends(scope, name));
            let instance = cls.templ.get().is_some_and(|templ| {
                templ.role.get() == TemplateRole::Specialization
                    || templ.role.get() == TemplateRole::MemberInstance
            });
            while let Some(current) = node
                && !instance
                && req(current.binding.get()).ordinal.get() > limit
            {
                node = current.get_same_link(|n| &n.next);
            }
            while let Some(current) = node {
                let func =
                    req(req(current.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity))
                        .cast::<FunctionEntity>();
                crate::compat::cpp_try!(self.adl_functions_.push(func));
                node = current.get_same_link(|n| &n.next);
            }
        }
        Ok(())
    }

    pub(super) fn argument_dependent_types(
        &self,
        types: &[&'a Type],
        name: &'a Identifier,
        bound: bool,
    ) -> Result<(), AnalyzerFailure> {
        self.adl_namespaces_.clear();
        self.adl_enclosing_.clear();
        self.adl_classes_.clear();
        self.association_epoch_
            .set(self.association_epoch_.get().wrapping_add(1));
        for &ty in types {
            crate::compat::cpp_try!(self.associated(ty, 0));
        }
        let epoch = self.association_epoch_.get();
        for i in 0..self.adl_enclosing_.len() {
            let cls = self.adl_enclosing_.at(i);
            if cls.association_mark.get() == epoch {
                continue;
            }
            cls.association_mark.set(epoch);
            crate::compat::cpp_try!(self.adl_classes_.push(cls));
        }
        let mut i = 0;
        while i < self.adl_namespaces_.len() {
            let scope = self.adl_namespaces_.at(i);
            let scope_ref = scope.get();
            let entity = req(scope_ref.entity.get_as::<NamespaceEntity>());
            let mut member = entity.inline_members.get();
            while let Some(m) = member {
                crate::compat::cpp_try!(self.associate(req(m.scope.handle())));
                member = m.next.get();
            }
            if entity.is_inline.get()
                && let Some(parent) = scope_ref.parent.handle()
            {
                crate::compat::cpp_try!(self.associate(parent));
            }
            if let Some(found) = self.names_.find_index(scope_ref, name) {
                let mut node = if bound {
                    crate::compat::cpp_try!(self.names_.functions(found))
                } else {
                    self.names_.entry_at(found).functions
                };
                while let Some(current) = node {
                    let func = req(
                        req(current.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity)
                    )
                    .cast::<FunctionEntity>();
                    crate::compat::cpp_try!(self.adl_functions_.push(func));
                    node = current.get_same_link(|n| &n.next);
                }
            }
            i += 1;
        }
        let limit = if bound {
            self.names_.limit()
        } else {
            NameLookup::kNoLimit
        };
        for i in 0..self.adl_classes_.len() {
            let cls = self.adl_classes_.at(i);
            let mut node = cls
                .scope
                .get()
                .and_then(|scope| self.names_.friends(scope, name));
            let instance = cls.templ.get().is_some_and(|templ| {
                templ.role.get() == TemplateRole::Specialization
                    || templ.role.get() == TemplateRole::MemberInstance
            });
            while let Some(current) = node
                && !instance
                && req(current.binding.get()).ordinal.get() > limit
            {
                node = current.get_same_link(|n| &n.next);
            }
            while let Some(current) = node {
                let func =
                    req(req(current.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity))
                        .cast::<FunctionEntity>();
                crate::compat::cpp_try!(self.adl_functions_.push(func));
                node = current.get_same_link(|n| &n.next);
            }
        }
        Ok(())
    }

    fn own_function_list(&self, list: &'a FunctionList) -> InArena<'a, FunctionList> {
        self.arena_.own_ref(list)
    }

    #[allow(clippy::too_many_arguments)]
    fn resolved_call_from_facts(
        &self,
        expr: Node<'a, CallExpr>,
        facts: &'a ExprFacts,
        cached: Option<ArenaNode<'a, FunctionList>>,
        object: Option<&DraftView<'a, ExprFacts>>,
        implicit_this: bool,
        naming: Option<&'a ClassEntity>,
        operator_object: bool,
        move_argument: Option<&'a ExprFacts>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let functions = facts.functions().map(|raw| match cached {
            Some(node) if ptr::eq(node.as_ref(), raw) => node.as_in_arena(),
            _ => self.own_function_list(raw),
        });
        self.resolved_call(
            expr,
            functions,
            object,
            implicit_this,
            naming,
            operator_object,
            move_argument,
        )
    }

    #[cold]
    #[inline(never)]
    fn update_unary_callee_facts(
        &self,
        mut node: Node<'a, Expr>,
        ty: &'a Type,
        selected: ArenaNode<'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        loop {
            let unary_node = node.downcast::<UnaryExpr>();
            let level = req(node.get().facts.get());
            let level_in = self.arena_.own_ref(level);
            level_in.set_link_ref(
                |f| &f.r#type,
                Some(
                    if unary_node.is_some_and(|u| u.get().op == TokenKind::OP_AMP) {
                        crate::compat::cpp_try!(self.types_.pointer(ty))
                    } else {
                        ty
                    },
                ),
            );
            level_in.set_link(|f| &f.entity, Some(selected.upcast()));
            level.set_flags(level.flags() & !kOverloadSet);
            let Some(u) = unary_node else {
                break;
            };
            node = WithoutParentheses(req(u.get().operand.get()));
        }
        Ok(())
    }

    #[inline(never)]
    fn explicit_receiver(
        &self,
        expr: Node<'a, CallExpr>,
        operator: bool,
    ) -> Result<Option<Node<'a, Expr>>, AnalyzerFailure> {
        let callee = req(expr.get().callee.node());
        if operator {
            return Ok(Some(callee));
        }
        let loc = expr.base_.location;
        let scope = req(self.expression_scope_.get());
        let pointer = if let Some(member) = WithoutParentheses(callee).downcast::<MemberExpr>() {
            let base = req(member.get().base.node());
            if member.op == TokenKind::OP_DOT {
                return Ok(Some(base));
            }
            base
        } else {
            let mut this = self
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<super::ast_expressions_h::KeywordLiteralExpr>()?;
            this.sub_mut(|t| &t.base_).set(|e| &e.location, loc);
            this.sub_mut(|t| &t.base_)
                .set(|e| &e.kind, ExprKind::KeywordLiteral);
            this.set(|t| &t.keyword, TokenKind::KW_THIS);
            this.publish_derived().upcast()
        };
        let mut dereference = self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>()?;
        dereference.sub_mut(|u| &u.base_).set(|e| &e.location, loc);
        dereference
            .sub_mut(|u| &u.base_)
            .set(|e| &e.kind, ExprKind::Unary);
        dereference.set(|u| &u.op, TokenKind::OP_STAR);
        dereference.set_child(|u| &u.operand, Some(pointer));
        let receiver = dereference.publish_derived().upcast();
        Ok(self.typed(Some(receiver), scope)?.map(|_| receiver))
    }

    // Rank the receiver in the same slot for ordinary and explicit
    // object members. Only a selected explicit receiver becomes a written
    // argument for conversion, constant evaluation and code generation.
    fn resolve_explicit_member(
        &self,
        expr: Node<'a, CallExpr>,
        operator: bool,
        object: &DraftView<'a, ExprFacts>,
        set: &[ArenaNode<'a, FunctionEntity>],
    ) -> Result<Candidate<'a>, AnalyzerFailure> {
        let mut chosen = Candidate::zeroed();
        let Some(receiver) = self.explicit_receiver(expr, operator)? else {
            return Ok(chosen);
        };
        let args = expr.get().arguments.as_nodes();
        let mut extended = super::small_list_h::SmallList::<Option<Node<'a, Expr>>, 8>::new();
        extended.push(Some(receiver))?;
        for &arg in args {
            extended.push(arg)?;
        }
        let resolution = self.resolve(
            (CallArgs::Nodes(args), Some(extended.as_slice())),
            set,
            Some(object),
            &mut chosen,
            None,
            false,
        )?;
        if resolution != Resolution::Selected {
            Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(if resolution == Resolution::Ambiguous {
                    c"ambiguous call to overloaded function"
                } else {
                    c"no viable function for the call"
                }),
                false,
            )?;
            return Ok(Candidate::zeroed());
        }
        if req(chosen.function).explicit_object().get() {
            let mut row = self
                .arena_
                .alloc_zeroed_draft_slice::<crate::compat::node::OptChild<Expr>>(extended.len())?;
            for (i, &arg) in extended.as_slice().iter().enumerate() {
                row.set_child(i, arg);
            }
            self.arena_
                .set_ast_opt_child_list_cell(expr, |c| &c.arguments, row.publish());
        }
        Ok(chosen)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolved_call(
        &self,
        expr: Node<'a, CallExpr>,
        mut functions: Option<InArena<'a, FunctionList>>,
        object: Option<&DraftView<'a, ExprFacts>>,
        implicit_this: bool,
        naming: Option<&'a ClassEntity>,
        operator_object: bool,
        move_argument: Option<&'a ExprFacts>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        self.overload_set_.clear();
        self.candidate_epoch_
            .set(self.candidate_epoch_.get().wrapping_add(1));
        let mark = self.candidate_epoch_.get();
        let list = functions.map(InArena::as_ref);
        while let Some(current) = functions {
            let binding = req(current.get_same_link(|n| &n.binding));
            let function_node = req(binding.get_same_link(|b| &b.entity)).cast::<FunctionEntity>();
            let function_ref = function_node.as_ref();
            if !Binding::invisible(binding.as_ref()) && function_ref.candidate_mark.get() != mark {
                function_ref.candidate_mark.set(mark);
                crate::compat::cpp_try!(self.overload_set_.push(function_node));
            }
            functions = current
                .get_same_link(|n| &n.next)
                .map(ArenaNode::as_in_arena);
        }
        crate::compat::cpp_try!(self.append_adl_candidates(mark));
        let callee_expr = req(expr.get().callee.node());
        if self.overload_set_.is_empty() {
            self.add_named_callee(callee_expr)?;
        }
        let call_args = expr.get().arguments.as_nodes();
        let location = expr.get().base_.location;
        let mut chosen = Candidate::zeroed();
        {
            let mut set = Vec::new();
            self.overload_set_.swap(&mut set);
            let guard = RestoreVec {
                slot: &self.overload_set_,
                saved: set,
            };
            let mut resolved = false;
            if self.cxx_edition_.get() >= 23
                && let Some(object) = object
                && guard.saved.iter().any(|f| f.explicit_object().get())
            {
                chosen =
                    self.resolve_explicit_member(expr, operator_object, object, &guard.saved)?;
                resolved = true;
            } else if let Some(move_argument) = move_argument {
                // A deleted or inaccessible rvalue winner still wins resolution.
                move_argument.set_category(ValueCategory::XValue);
                if crate::compat::cpp_try!(self.resolve_nodes(
                    call_args,
                    &guard.saved,
                    object,
                    &mut chosen,
                    None,
                    false,
                )) == Resolution::Selected
                {
                    resolved = true;
                } else {
                    move_argument.set_category(ValueCategory::LValue);
                }
            }
            if !resolved {
                chosen = crate::compat::cpp_try!(self.best_viable(
                    call_args,
                    location,
                    &guard.saved,
                    object,
                    true,
                    (None, false),
                ));
            }
        }
        let Some(selected) = chosen.function else {
            return Ok(None);
        };
        let selected_ref = selected.as_ref();
        crate::compat::cpp_try!(self.check_not_deleted(selected_ref, location));
        let object_class = object.and_then(|o| o.link_ref(|f| &f.r#type).and_then(ClassOfRef));
        if naming.is_some() {
            crate::compat::cpp_try!(Self::check_function_access(
                self,
                Some(selected_ref),
                list,
                naming,
                object_class,
                self.expression_scope_.get().map(ArenaNode::as_ref),
                location,
            ));
        }
        let nonstatic_member = selected_ref.member.get() && !selected_ref.is_static.get();
        let access = WithoutParentheses(callee_expr);
        if nonstatic_member {
            if let Some(object_class) = object_class
                && naming.is_some()
                && !crate::compat::cpp_try!(self.member_subobject(
                    if access.kind == ExprKind::Member {
                        access
                    } else {
                        expr.upcast()
                    },
                    selected.as_graph_ref().upcast(),
                    object_class,
                    naming,
                    location,
                ))
            {
                return Ok(None);
            }
            if object.is_none() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"non-static member function called without an object"),
                    false,
                ));
                return Ok(None);
            }
        }
        if !crate::compat::cpp_try!(self.require_deduced(selected_ref, location)) {
            return Ok(None);
        }
        if implicit_this && nonstatic_member && self.body_field(|b| &b.lambda).flatten().is_some() {
            crate::compat::cpp_try!(self.capture_this(location));
        }
        let ty: &'a Type = req(selected_ref.base.r#type.get()).canonical_type();
        let object_slot = object.is_some() && !selected_ref.explicit_object().get();
        let call_args = expr.get().arguments.as_nodes();
        if let Some(object) = object
            && nonstatic_member
        {
            let mut conversion = ConversionDraft::zeroed();
            crate::compat::cpp_try!(self.object_sequence(
                object,
                selected_ref,
                false,
                &mut conversion,
            ));
            crate::compat::cpp_try!(
                self.record_conversion(req(callee_expr.get().facts.get()), &conversion)
            );
        }
        crate::compat::cpp_try!(self.convert_arguments(
            call_args,
            ty,
            Some(&chosen),
            u32::from(object_slot),
        ));
        let mut i = call_args.len() as u32;
        while !selected_ref.default_arguments.is_null() && i < ty.param_count() {
            crate::compat::cpp_try!(self.instantiate_default_argument(selected, i));
            i = i.wrapping_add(1);
        }
        crate::compat::cpp_try!(self.odr_use_node(selected, true, None));
        let callee = if let Some(existing) = callee_expr.get().facts.get() {
            existing
        } else {
            let found = crate::compat::cpp_try!(self.new_facts_node(
                callee_expr,
                Some(ty),
                ValueCategory::LValue,
            ));
            found.set_link(|f| &f.entity, Some(selected.upcast()));
            found.as_ref()
        };
        if !operator_object
            && (callee.flags() & kOverloadSet != 0
                || callee
                    .entity
                    .get()
                    .is_none_or(|e| !ptr::eq(e, &selected_ref.base)))
        {
            if access.kind != ExprKind::Unary {
                let level = if ptr::eq(access.as_ptr(), callee_expr.as_ptr()) {
                    callee
                } else {
                    req(access.get().facts.get())
                };
                let level_in = self.arena_.own_ref(level);
                level_in.set_link_ref(|f| &f.r#type, Some(ty));
                level_in.set_link(|f| &f.entity, Some(selected.upcast()));
                level.set_flags(level.flags() & !kOverloadSet);
            } else {
                crate::compat::cpp_try!(self.update_unary_callee_facts(access, ty, selected));
            }
        }
        let mut category = ValueCategory::PRValue;
        let result = Self::result_category(req(ty.element_type()), &mut category);
        let facts_node =
            crate::compat::cpp_try!(self.new_facts_node(expr.upcast(), Some(result), category));
        facts_node.set_link(|f| &f.entity, Some(selected.upcast()));
        let facts = facts_node.as_ref();
        facts.or_flags(kDirectCall);
        if selected_ref.builtin.get() == BuiltinFunction::Library
            && selected_ref.builtin_variant.get() == kGnuLibraryStringCompare
            && call_args.len() >= 2
        {
            FoldStringComparison(expr, ty, facts)?;
        }
        if selected_ref.is_virtual.get() && (operator_object || !QualifiedCalleeNode(access)) {
            facts.or_flags(kVirtualCall);
        }
        if implicit_this {
            facts.or_flags(kImplicitThis);
            if let Some(current) = object_class
                && let Some(naming) = naming
                && !ptr::eq(naming, current)
                && selected_ref.member.get()
                && let Some(home) = selected_ref
                    .base
                    .owner
                    .get()
                    .and_then(|s| s.entity.get_as::<ClassEntity>())
                && !ptr::eq(naming, home)
                && QualifiedCalleeNode(access)
            {
                crate::compat::cpp_try!(
                    self.naming_index_
                        .set(expr.as_ptr().cast(), self.namings_.len() as u32,)
                );
                crate::compat::cpp_try!(self.namings_.push(naming));
            }
        }
        Ok(Some(facts))
    }

    fn add_named_callee(&self, callee_expr: Node<'a, Expr>) -> Result<(), AnalyzerFailure> {
        let mut levels = 0;
        let named = DesignatingName(callee_expr, &mut levels);
        let callee = if let Some(named) = named
            && let Some(named_facts) = named.get().base_.facts.get()
        {
            named_facts
        } else {
            req(callee_expr.get().facts.get())
        };
        if let Some(func) = callee.entity.get_as::<FunctionEntity>() {
            let node = self
                .last_callee_function_
                .get()
                .filter(|n| ptr::eq(n.as_ref(), func))
                .unwrap_or_else(|| self.function_node(func));
            crate::compat::cpp_try!(self.overload_set_.push(node));
        }
        Ok(())
    }

    fn append_adl_candidates(&self, mark: u32) -> Result<(), AnalyzerFailure> {
        if !self.adl_functions_.is_empty() {
            let mut adl = Vec::new();
            self.adl_functions_.swap(&mut adl);
            let mut push_err = Ok(());
            for &function in &adl {
                if function.candidate_mark.get() == mark {
                    continue;
                }
                function.candidate_mark.set(mark);
                if let Err(err) = self.overload_set_.push(function) {
                    push_err = Err(err);
                    break;
                }
            }
            adl.clear();
            self.adl_functions_.swap(&mut adl);
            crate::compat::cpp_try!(push_err);
        }

        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    fn template_callee(
        &self,
        named: Node<'a, IdExpr>,
        call: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        explicit_arguments: &mut TypeList<'a>,
        undeclared: &mut bool,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let name = req(named.get().name.get());
        let last = name.get().last_component();
        let operator_name = last.kind == NameComponentKind::Operator
            || last.kind == NameComponentKind::LiteralOperator;
        let result = if call.get().base_.adl_only.get() {
            LookupResult::default()
        } else if operator_name {
            crate::compat::cpp_try!(self.operator_function_lookup(name.get(), scope))
        } else if name.get().qualified() {
            crate::compat::cpp_try!(self.lookup_name(name.get(), scope, LookupFilter::Ordinary,))
        } else {
            crate::compat::cpp_try!(self.unqualified(
                scope,
                req(last.identifier()),
                LookupFilter::Ordinary,
            ))
        };
        *undeclared = false;
        let callee_expr = req(call.get().callee.node());
        if !self.failed()
            && !result.found()
            && ptr::eq(callee_expr.as_ptr(), named.upcast().as_ptr())
            && !name.get().qualified()
            && last.kind == NameComponentKind::Identifier
        {
            *undeclared = crate::compat::cpp_try!(self.template_arguments(
                last,
                scope,
                explicit_arguments,
                None,
                None,
            ));
            return Ok(None);
        }
        if self.failed()
            || !result
                .binding
                .is_some_and(|binding| binding.kind == BindingKind::Function)
        {
            return Ok(None);
        }
        if result.ambiguous {
            return Err(Self::error(
                self,
                named.get().base_.location,
                Message::new(c"ambiguous name"),
            ));
        }
        let prefix = self.last_prefix_.get();
        if !crate::compat::cpp_try!(self.template_arguments(
            last,
            scope,
            explicit_arguments,
            Self::SoleTemplateHead(result.functions.map(|f| f.as_ref())),
            None,
        )) {
            return Ok(None);
        }
        self.last_prefix_.set(prefix);
        let mut head: Option<ArenaNode<'a, FunctionList>> = None;
        let mut tail: Option<ArenaNode<'a, FunctionList>> = None;
        let mut node = result.functions;
        while let Some(current) = node {
            let binding = req(current.get_same_link(|f| &f.binding));
            if !req(binding.as_ref().entity.get_as::<FunctionEntity>())
                .templated
                .get()
            {
                node = current.get_same_link(|f| &f.next);
                continue;
            }
            let item = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
                crate::compat::arena_link::SameArenaLink::null(),
                crate::compat::arena_link::SameArenaLink::null(),
            )));
            item.set_same_link(|f| &f.binding, Some(binding));
            if let Some(prev) = tail {
                prev.set_same_link(|f| &f.next, Some(item));
            } else {
                head = Some(item);
            }
            tail = Some(item);
            node = current.get_same_link(|f| &f.next);
        }
        let Some(head) = head else {
            return Err(Self::error(
                self,
                named.get().base_.location,
                Message::new(c"template-id does not name a function template"),
            ));
        };
        let facts_node = crate::compat::cpp_try!(self.new_facts_node(
            named.upcast(),
            None,
            ValueCategory::LValue,
        ));
        let first_func = req(req(head.get_same_link(|h| &h.binding)).get_same_link(|b| &b.entity))
            .cast::<FunctionEntity>();
        facts_node.set_link(|f| &f.entity, Some(first_func.upcast()));
        facts_node.set_tagged_p0(|f| &f.data, Some(head.as_ref()));
        self.last_functions_.set(Some(head));
        self.last_callee_function_.set(Some(first_func));
        let facts = facts_node.as_ref();
        facts.or_flags(kOverloadSet);
        let mut node = callee_expr;
        while !ptr::eq(node.as_ptr(), named.upcast().as_ptr()) {
            self.arena_.set_ast_link(node, |e| &e.facts, Some(facts));
            node = node.cast::<ParenExpr>().get().inner.get();
        }
        Ok(Some(facts))
    }

    fn template_id_call(
        &self,
        expr: Node<'a, CallExpr>,
        callee: &'a ExprFacts,
        callee_functions: Option<ArenaNode<'a, FunctionList>>,
        explicit_arguments: TypeList<'a>,
        naming: Option<&'a ClassEntity>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        self.explicit_arguments_
            .with_frame(Some(explicit_arguments), || {
                let mut member = false;
                let mut node = callee.functions();
                while let Some(current) = node
                    && !member
                {
                    let candidate =
                        req(req(current.binding.get()).entity.get_as::<FunctionEntity>());
                    member = candidate.requires_receiver();
                    node = current.next.get();
                }
                let current = if member && let Some(this_type) = self.body_this_type() {
                    ClassOfRef(req(this_type.element_type()))
                } else {
                    None
                };
                let owner = req(callee.entity.get())
                    .owner
                    .get()
                    .filter(|home| home.kind == ScopeKind::Class)
                    .and_then(|home| home.entity.get_as::<ClassEntity>());
                if let Some(current) = current
                    && let Some(owner) = owner
                    && (ptr::eq(owner, current)
                        || crate::compat::cpp_try!(
                            self.conversions().is_base_of(Some(owner), Some(current))
                        ))
                {
                    let mut view = DraftVal::<'a, ExprFacts>::zeroed();
                    view.set_link_ref(|f| &f.r#type, req(self.body_this_type()).element_type());
                    view.set_category(ValueCategory::LValue);
                    callee.or_flags(kBoundMember | kImplicitThis);
                    return self.resolved_call_from_facts(
                        expr,
                        callee,
                        callee_functions,
                        Some(view.as_view()),
                        true,
                        naming,
                        false,
                        None,
                    );
                }
                self.resolved_call_from_facts(
                    expr,
                    callee,
                    callee_functions,
                    None,
                    false,
                    naming,
                    false,
                    None,
                )
            })
    }

    fn member_template_arguments(
        &self,
        access: Node<'a, MemberExpr>,
        callee: Option<&'a ExprFacts>,
        scope: ArenaNode<'a, Scope>,
        explicit_arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let prefix = self.last_prefix_.get();
        let naming = self.naming_class_.get();
        let callee_functions = self.last_functions_.get();
        let callee_function = self.last_callee_function_.get();
        crate::compat::cpp_try!(self.template_arguments(
            req(access.get().member.get()).get().last_component(),
            scope,
            explicit_arguments,
            callee.and_then(|callee| Self::SoleTemplateHead(callee.functions())),
            None,
        ));
        self.last_prefix_.set(prefix);
        self.naming_class_.set(naming);
        self.last_functions_.set(callee_functions);
        self.last_callee_function_.set(callee_function);
        Ok(!self.failed())
    }

    #[cold]
    #[inline(never)]
    fn c_unprototyped_call(
        &self,
        expr: Node<'a, CallExpr>,
        callee: &'a ExprFacts,
        function: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let return_ty = req(function.element_type());
        let promotions = crate::compat::cpp_try!(self.types_.function(
            return_ty,
            &[],
            true,
            0,
            RefQualifier::None,
        ));
        let call_args = expr.get().arguments.as_nodes();
        crate::compat::cpp_try!(self.convert_arguments(call_args, promotions, None, 0));
        if self.failed() {
            return Ok(None);
        }
        let mut parameters = SmallList::<&'a Type, 4>::new();
        for &argument in call_args {
            let facts = req(req(argument).get().facts.get());
            let ty = if let Some(conversion) = facts.conversion.borrow() {
                req(conversion.result.borrow())
            } else {
                req(facts.r#type.get())
            };
            crate::compat::cpp_try!(parameters.push(ty));
        }
        let callee_expr = req(expr.get().callee.node());
        if callee.flags() & kOverloadSet != 0 {
            let selected = req(req(req(callee.functions()).binding.get()).entity.handle())
                .cast::<FunctionEntity>();
            crate::compat::cpp_try!(self.resolve_overloaded(callee_expr, selected));
        }
        crate::compat::cpp_try!(self.potential_use(callee_expr, None, false));
        if let Some(function_entity) = callee.entity.get_as::<FunctionEntity>() {
            if let Some(node) = self
                .last_callee_function_
                .get()
                .filter(|n| ptr::eq(n.as_ref(), function_entity))
            {
                crate::compat::cpp_try!(self.odr_use_node(node, true, None));
            } else {
                crate::compat::cpp_try!(self.odr_use_ref(function_entity, true, None));
            }
        }
        let result = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(return_ty.unqualified_type()),
            ValueCategory::PRValue,
        ));
        let target = crate::compat::cpp_try!(self.types_.function(
            return_ty,
            parameters.as_slice(),
            false,
            0,
            RefQualifier::None,
        ));
        result.set_tagged_p2(|f| &f.data, Some(target));
        Ok(Some(result.as_ref()))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn indirect_call(
        &self,
        expr: Node<'a, CallExpr>,
        callee: &'a ExprFacts,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let callee_expr = req(expr.get().callee.node());
        if !crate::compat::cpp_try!(self.check_resolved(callee_expr)) {
            return Ok(None);
        }
        let callee_type = req(callee.r#type.get());
        let mut function: Option<&'a Type> = None;
        if callee_type.kind == TypeKind::Function {
            function = Some(callee_type);
        } else {
            let pointer = crate::compat::cpp_try!(self.decayed(callee));
            if (pointer.kind == TypeKind::Pointer || pointer.kind == TypeKind::BlockPointer)
                && req(pointer.element_type()).kind == TypeKind::Function
            {
                function = pointer.element_type();
                crate::compat::cpp_try!(self.convert_operand(callee_expr, pointer));
            }
        }
        let Some(function) = function else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"called object is not a function or pointer to function"),
                false,
            ));
            return Ok(None);
        };
        let count = expr.get().arguments.len();
        if count < function.param_count() || (count > function.param_count() && !function.variadic)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"wrong number of arguments in an indirect call"),
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_arguments(
            expr.get().arguments.as_nodes(),
            function,
            None,
            0,
        ));
        let mut category = ValueCategory::PRValue;
        let ty = Self::result_category(req(function.element_type()), &mut category);
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), category))
                .as_ref(),
        ))
    }

    #[cold]
    #[inline(never)]
    fn member_pointer_call(
        &self,
        expr: Node<'a, CallExpr>,
        callee: &'a ExprFacts,
        access: Node<'a, BinaryExpr>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let function = req(callee.r#type.get()).canonical_type();
        let left = req(req(access.get().left.get()).get().facts.get());
        let object = if access.get().op == TokenKind::OP_ARROWSTAR {
            req(crate::compat::cpp_try!(self.decayed(left)).element_type())
        } else {
            req(left.r#type.get())
        };
        let lvalue =
            access.get().op == TokenKind::OP_ARROWSTAR || left.category() == ValueCategory::LValue;
        let mut failure: Option<Message> = None;
        if object.cv & !function.function_cv & (kConst | kVolatile) != 0 {
            failure = Some(Message::new(
                c"a call through a pointer to member function drops the object's cv-qualifiers",
            ));
        } else if (function.r#ref == RefQualifier::LValue && !lvalue)
            || (function.r#ref == RefQualifier::RValue && lvalue)
        {
            failure = Some(Message::new(
                c"the object's value category does not suit the member function's ref-qualifier",
            ));
        }
        let count = expr.get().arguments.len();
        if failure.is_none()
            && (count < function.param_count()
                || (count > function.param_count() && !function.variadic))
        {
            failure = Some(Message::new(
                c"wrong number of arguments in a call through a pointer to member function",
            ));
        }
        if let Some(failure) = failure {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                failure,
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_arguments(
            expr.get().arguments.as_nodes(),
            function,
            None,
            0,
        ));
        let mut category = ValueCategory::PRValue;
        let ty = Self::result_category(req(function.element_type()), &mut category);
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), category))
                .as_ref(),
        ))
    }

    #[cold]
    #[inline(never)]
    fn call_operator(
        &self,
        expr: Node<'a, CallExpr>,
        callee: &'a ExprFacts,
        mut move_argument: Option<&'a ExprFacts>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let callee_expr = req(expr.get().callee.node());
        if !crate::compat::cpp_try!(self.check_resolved(callee_expr)) {
            return Ok(None);
        }
        let cls = ClassOfRef(req(callee.r#type.get()));
        if !crate::compat::cpp_try!(self.require_complete(cls))
            || cls.is_none_or(|c| c.scope.is_null())
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"call of an object of incomplete class type"),
                false,
            ));
            return Ok(None);
        }
        let cls = req(cls);
        let closure = self.graph_.closure_facts_ref(ptr::from_ref(cls));
        if WithoutParentheses(callee_expr).kind == ExprKind::Lambda
            && closure.is_some_and(|c| c.lambda.is_null())
        {
            crate::compat::cpp_try!(self.closure_conversion(cls, false));
        }
        let key = req(crate::compat::cpp_try!(
            self.operator_key(TokenKind::OP_LPAREN)
        ));
        let members = crate::compat::cpp_try!(self.names_.qualified(
            req(cls.scope.get()),
            key,
            LookupFilter::Ordinary,
        ));
        if members.ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"ambiguous member name"),
                false,
            ));
            return Ok(None);
        }
        let has_members = members
            .binding
            .is_some_and(|binding| binding.kind == BindingKind::Function);
        let mut view = DraftVal::<'a, ExprFacts>::copy_of(callee);
        if let Some(move_arg) = move_argument {
            move_arg.set_category(ValueCategory::XValue);
        }
        let call_args = expr.get().arguments.as_nodes();
        loop {
            if has_members {
                self.overload_set_.clear();
                let mut node = members.functions;
                while let Some(current) = node {
                    let func = req(
                        req(current.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity)
                    )
                    .cast::<FunctionEntity>();
                    crate::compat::cpp_try!(self.overload_set_.push(func));
                    node = current.get_same_link(|n| &n.next);
                }
                if self.cxx_edition_.get() >= 23
                    && (0..self.overload_set_.len())
                        .any(|i| self.overload_set_.at(i).explicit_object().get())
                {
                    break;
                }
                let mut chosen = Candidate::zeroed();
                let resolved = {
                    let mut set = Vec::new();
                    self.overload_set_.swap(&mut set);
                    let guard = RestoreVec {
                        slot: &self.overload_set_,
                        saved: set,
                    };
                    crate::compat::cpp_try!(self.resolve_nodes(
                        call_args,
                        &guard.saved,
                        Some(view.as_view()),
                        &mut chosen,
                        None,
                        false,
                    ))
                };
                if resolved == Resolution::Selected {
                    break;
                }
            }
            if crate::compat::cpp_try!(self.surrogate_call(expr, cls)) {
                return self.indirect_call(expr, req(callee_expr.get().facts.get()));
            }
            let Some(move_arg) = move_argument.take() else {
                break;
            };
            move_arg.set_category(ValueCategory::LValue);
        }
        if !has_members {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"called object is not a function or pointer to function"),
                false,
            ));
            return Ok(None);
        }
        let facts = crate::compat::cpp_try!(self.resolved_call(
            expr,
            members.functions.map(ArenaNode::as_in_arena),
            Some(view.as_view()),
            false,
            Some(cls),
            true,
            None,
        ));
        if let Some(facts) = facts {
            facts.or_flags(kOperatorCall);
        }
        Ok(facts)
    }

    fn surrogate_call(
        &self,
        expr: Node<'a, CallExpr>,
        cls: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let mut functions = Vec::new();
        crate::compat::cpp_try!(self.conversion_functions(cls, &mut functions, false));
        let mut best: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut best_sequences = Vec::new();
        let mut sequences = Vec::new();
        let mut ambiguous = false;
        let call_args = expr.get().arguments.as_slice();
        let arg_count = expr.get().arguments.len();
        for &function in &functions {
            let mut result = req(req(function.as_ref().base.r#type.get())
                .canonical_type()
                .element_type());
            if let Some(referee) = result.referee() {
                result = referee;
            }
            if let Some(pointee) = result.unqualified_type().pointee() {
                result = pointee;
            }
            if function.is_explicit.get() || result.kind != TypeKind::Function {
                continue;
            }
            if arg_count != result.param_count()
                && !(result.variadic && arg_count > result.param_count())
            {
                continue;
            }
            crate::compat::cpp_try!(vector::assign(
                &mut sequences,
                arg_count as usize,
                ConversionDraft::zeroed(),
            ));
            let mut viable = true;
            let mut j = 0u32;
            let result_params = result.param_list();
            while viable && j < result.param_count() {
                viable = crate::compat::cpp_try!(self.implicit_sequence(
                    req(call_args[j as usize].get()),
                    result_params[j as usize],
                    &mut sequences[j as usize],
                ));
                j = j.wrapping_add(1);
            }
            if !viable {
                continue;
            }
            let mut order = if best.is_none() { 1 } else { 0 };
            let mut j = 0u32;
            while best.is_some() && j < result.param_count() {
                let step = crate::compat::cpp_try!(
                    self.conversions()
                        .compare(&sequences[j as usize], &best_sequences[j as usize])
                );
                order = if step != 0 && (order == 0 || order == step) {
                    step
                } else if order == -step && step != 0 {
                    2
                } else {
                    order
                };
                j = j.wrapping_add(1);
            }
            if order == 1 {
                best = Some(function);
                crate::compat::cpp_try!(vector::assign_copy(&mut best_sequences, &sequences));
                ambiguous = false;
            } else if order != -1 {
                ambiguous = true;
            }
        }
        let Some(best) = best else {
            return Ok(false);
        };
        if ambiguous {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.convert_class_operand(req(expr.get().callee.node()), best));
        Ok(true)
    }
}

enum BareCallee<'a> {
    Finished(Option<&'a ExprFacts>),
    Undeclared,
    Bound {
        facts: Option<&'a ExprFacts>,
        dependent: bool,
    },
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn call(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        move_argument: Option<&'a ExprFacts>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if !self.cxx20_.get() {
            return self.call_form(expr, scope, None);
        }
        let facts = crate::compat::cpp_try!(self.call_form(expr, scope, move_argument));
        if let Some(facts) = facts
            && let Some(function) = facts.entity.get_as::<FunctionEntity>()
            && function.is_consteval().get()
        {
            crate::compat::cpp_try!(self.immediate_invocation(expr.upcast(), function));
        }
        Ok(facts)
    }

    fn call_form(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        move_argument: Option<&'a ExprFacts>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let callee_expr = req(expr.get().callee.node());
        let mut levels = 0;
        let named = DesignatingName(callee_expr, &mut levels);
        let access = WithoutParentheses(callee_expr);
        let bare = named.is_some_and(|n| ptr::eq(access.as_ptr(), n.upcast().as_ptr()));
        let kind = match named {
            Some(n) => req(n.get().name.get()).get().last_component().kind,
            None => NameComponentKind::Decltype,
        };
        let operator_name =
            kind == NameComponentKind::Operator || kind == NameComponentKind::LiteralOperator;
        let identifier = named.is_some_and(|n| {
            (kind == NameComponentKind::Identifier || operator_name)
                && !req(n.get().name.get()).get().last_component().has_arguments
        });
        let unqualified_name = callee_expr.kind == ExprKind::Id
            && identifier
            && !req(req(named).get().name.get()).get().qualified();
        let mut dependent = false;
        let mut undeclared = false;
        let mut callee: Option<&'a ExprFacts> = None;
        let mut explicit_arguments = TypeList::new();
        let callee_uses = self.names_.dependent_uses();
        let template_call = if bare
            && let Some(named_node) = named
            && (kind == NameComponentKind::Identifier || operator_name)
            && req(named_node.get().name.get())
                .get()
                .last_component()
                .has_arguments
        {
            callee = crate::compat::cpp_try!(self.template_callee(
                named_node,
                expr,
                scope,
                &mut explicit_arguments,
                &mut undeclared,
            ));
            callee.is_some()
        } else {
            false
        };
        let member_access = access.downcast::<MemberExpr>();
        let member_kind = match member_access {
            Some(m) => req(m.get().member.get()).get().last_component().kind,
            None => NameComponentKind::Decltype,
        };
        let member_template_call = member_access.is_some_and(|m| {
            req(m.get().member.get())
                .get()
                .last_component()
                .has_arguments
                && (member_kind == NameComponentKind::Identifier
                    || member_kind == NameComponentKind::Operator)
        });
        if self.failed() {
            return Ok(None);
        }
        if template_call {
            let named_node = req(named);
            let named_name = req(named_node.get().name.get()).get();
            let first = req(req(callee).entity.get_as::<FunctionEntity>());
            dependent = !named_name.qualified() && !first.member.get();
            self.naming_class_.set(if !first.member.get() {
                None
            } else if named_name.qualified()
                && let Some(prefix_scope) = self.last_prefix_.get().scope
                && prefix_scope.kind == ScopeKind::Class
            {
                prefix_scope.get().entity.get_as::<ClassEntity>()
            } else {
                Some(crate::compat::cpp_try!(self.naming_class(
                    req(req(first.base.owner.get()).entity.get_as::<ClassEntity>()),
                    Some(scope.as_ref()),
                )))
            });
        } else if bare && identifier {
            match crate::compat::cpp_try!(self.lookup_bare_callee(
                expr,
                scope,
                callee_expr,
                named,
                operator_name,
                unqualified_name
            )) {
                BareCallee::Finished(result) => return Ok(result),
                BareCallee::Undeclared => undeclared = true,
                BareCallee::Bound {
                    facts,
                    dependent: is_dependent,
                } => {
                    callee = facts;
                    dependent = is_dependent;
                }
            }
        } else if !undeclared {
            let saved = self.member_callee_.get();
            if member_template_call {
                self.member_callee_.set(Some(access));
            }
            callee = crate::compat::cpp_try!(self.typed(Some(callee_expr), scope));
            self.member_callee_.set(saved);
        }
        if self.failed() {
            return Ok(None);
        }
        let naming = self.naming_class_.get();
        let callee_functions = self.last_functions_.get();
        let callee_function = self.last_callee_function_.get();
        if member_template_call
            && !crate::compat::cpp_try!(self.member_template_arguments(
                req(member_access),
                callee,
                scope,
                &mut explicit_arguments,
            ))
        {
            return Ok(None);
        }
        let uses = self.names_.dependent_uses();
        let call_args = expr.get().arguments.as_nodes();
        for &argument in call_args {
            let argument = req(argument);
            if let Some(braced) = argument.downcast::<BracedInitList>() {
                crate::compat::cpp_try!(self.braced_argument(braced, scope));
            } else {
                crate::compat::cpp_try!(self.typed(Some(argument), scope));
            }
            if self.failed() {
                return Ok(None);
            }
        }
        self.last_callee_function_.set(callee_function);
        if self.c_source_.get()
            && let Some(callee_facts) = callee
            && let Some(callee_ty) = callee_facts.r#type.get()
        {
            let ty = callee_ty.unqualified_type();
            let function = if ty.kind == TypeKind::Pointer {
                req(ty.element_type())
            } else {
                ty
            };
            if function.c_unprototyped() {
                return self.c_unprototyped_call(expr, callee_facts, function);
            }
        }
        let bound = self.names_.dependent_uses() == if template_call { callee_uses } else { uses };
        self.expression_scope_.set(Some(scope));
        self.adl_functions_.clear();
        if let Some(callee_facts) = callee
            && let Some(callee_ty) = callee_facts.r#type.get()
            && callee_facts.flags() & (kOverloadSet | kBoundMember) == 0
            && callee_ty.kind != TypeKind::Function
            && ClassOfRef(callee_ty).is_some()
        {
            return self.call_operator(expr, callee_facts, move_argument);
        }
        if dependent || undeclared {
            let name = crate::compat::cpp_try!(
                self.name_key(req(req(named).get().name.get()).get().last_component())
            );
            crate::compat::cpp_try!(self.argument_dependent(call_args, name, bound));
        }
        if template_call {
            return self.template_id_call(
                expr,
                req(callee),
                callee_functions,
                explicit_arguments,
                naming,
            );
        }
        if undeclared {
            return self.undeclared_call(expr, named, explicit_arguments);
        }
        let callee_facts = req(callee);
        if callee_facts.flags() & kBoundMember != 0
            && (callee_facts.flags() & kPseudoDestructor != 0
                || callee_facts
                    .entity
                    .get_as::<FunctionEntity>()
                    .is_some_and(|f| f.destructor.get()))
        {
            return self.destructor_call(expr, callee_expr, callee_facts, callee_function);
        }
        if callee_facts.flags() & kBoundMember != 0 {
            return self.bound_member_call(
                expr,
                callee_facts,
                (access, member_access),
                (callee_functions, naming),
                (member_template_call, explicit_arguments),
                move_argument,
            );
        }
        let designated = named.and_then(|n| n.get().base_.facts.get());
        if let Some(designated) = designated
            && designated.entity.get_as::<FunctionEntity>().is_some()
            && designated.flags() & (kBoundMember | kUserConverted) == 0
            && (levels <= 1 || designated.flags() & kOverloadSet == 0)
        {
            return self.resolved_call_from_facts(
                expr,
                designated,
                callee_functions,
                None,
                false,
                naming,
                false,
                move_argument,
            );
        }
        self.indirect_call(expr, callee_facts)
    }

    fn bound_member_call(
        &self,
        expr: Node<'a, CallExpr>,
        callee_facts: &'a ExprFacts,
        (access, member_access): (Node<'a, Expr>, Option<Node<'a, MemberExpr>>),
        (callee_functions, naming): (Option<ArenaNode<'a, FunctionList>>, Option<&'a ClassEntity>),
        (member_template_call, explicit_arguments): (bool, TypeList<'a>),
        move_argument: Option<&'a ExprFacts>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let mut view = DraftVal::<'a, ExprFacts>::zeroed();
        if callee_facts.flags() & kImplicitThis != 0 {
            view.set_link_ref(|f| &f.r#type, req(self.body_this_type()).element_type());
            view.set_category(ValueCategory::LValue);
        } else if let Some(member) = member_access {
            let base_facts = req(req(member.get().base.node()).get().facts.get());
            view = DraftVal::copy_of(base_facts);
            if member.get().op == TokenKind::OP_ARROW {
                let base_ty = req(base_facts.r#type.get());
                let pointee = if base_ty.kind == TypeKind::Array {
                    base_ty.element_type()
                } else {
                    base_ty.unqualified_type().element_type()
                };
                view.set_link_ref(|f| &f.r#type, pointee);
                view.set_category(ValueCategory::LValue);
            }
        } else if let Some(binary) = access.downcast::<BinaryExpr>() {
            return self.member_pointer_call(expr, callee_facts, binary);
        } else {
            return Err(Self::error(
                self,
                expr.get().base_.location,
                Message::new(c"a call of a bound member function without its object"),
            ));
        }
        let implicit_this = callee_facts.flags() & kImplicitThis != 0;
        let mut resolve = || {
            self.resolved_call_from_facts(
                expr,
                callee_facts,
                callee_functions,
                Some(view.as_view()),
                implicit_this,
                naming,
                false,
                move_argument,
            )
        };
        if member_template_call {
            self.explicit_arguments_
                .with_frame(Some(explicit_arguments), resolve)
        } else {
            resolve()
        }
    }

    fn destructor_call(
        &self,
        expr: Node<'a, CallExpr>,
        callee_expr: Node<'a, Expr>,
        callee_facts: &'a ExprFacts,
        callee_function: Option<ArenaNode<'a, FunctionEntity>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if !expr.get().arguments.is_empty() {
            return Err(Self::error(
                self,
                expr.get().base_.location,
                Message::new(c"a destructor call with arguments"),
            ));
        }
        let ty = req(self.types_.fundamental_ref(FundamentalType::Void));
        let facts_node = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::PRValue,
        ));
        let facts = facts_node.as_ref();
        facts.or_flags(callee_facts.flags() & kPseudoDestructor);
        if callee_facts.flags() & kPseudoDestructor == 0 {
            let dtor_handle = req(callee_facts.entity.handle()).cast::<FunctionEntity>();
            facts_node.set_link_graph(|f| &f.entity, Some(dtor_handle.upcast()));
            facts.or_flags(kDirectCall);
            if dtor_handle.get().is_virtual.get() && !QualifiedCallee(callee_expr) {
                facts.or_flags(kVirtualCall);
            }
            if let Some(dtor_node) = callee_function
                .filter(|n| ptr::eq(n.as_ref(), dtor_handle.get()))
                .or_else(|| {
                    dtor_handle
                        .get()
                        .base
                        .owner
                        .get()
                        .and_then(|s| s.entity.get_as::<ClassEntity>())
                        .and_then(|c| c.base.r#type.get())
                        .and_then(|t| self.types_.class_node(t))
                        .and_then(|c| c.get_same_link(|c| &c.destructor))
                        .filter(|d| ptr::eq(d.as_ref(), dtor_handle.get()))
                })
            {
                crate::compat::cpp_try!(self.odr_use_node(dtor_node, true, None));
            } else {
                crate::compat::cpp_try!(self.odr_use_ref(dtor_handle.get(), true, None));
            }
        }
        Ok(Some(facts))
    }

    fn undeclared_call(
        &self,
        expr: Node<'a, CallExpr>,
        named: Option<Node<'a, IdExpr>>,
        explicit_arguments: TypeList<'a>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let named_node = req(named);
        if self.adl_functions_.is_empty() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                named_node.get().base_.location,
                Message::new(c"undeclared function name"),
                false,
            ));
            return Ok(None);
        }
        if req(named_node.get().name.get())
            .get()
            .last_component()
            .has_arguments
        {
            return self
                .explicit_arguments_
                .with_frame(Some(explicit_arguments), || {
                    self.resolved_call(expr, None, None, false, None, false, None)
                });
        }
        self.resolved_call(expr, None, None, false, None, false, None)
    }

    fn lookup_bare_callee(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        callee_expr: Node<'a, Expr>,
        named: Option<Node<'a, IdExpr>>,
        operator_name: bool,
        unqualified_name: bool,
    ) -> Result<BareCallee<'a>, AnalyzerFailure> {
        let named_node = req(named);
        let named_name_ref = req(named_node.get().name.get());
        let named_name = named_name_ref.get();
        let name = crate::compat::cpp_try!(self.name_key(named_name.last_component()));
        let mut result = if expr.get().base_.adl_only.get() {
            LookupResult::default()
        } else if operator_name {
            crate::compat::cpp_try!(self.operator_function_lookup(named_name, scope))
        } else if named_name.qualified() {
            crate::compat::cpp_try!(self.lookup_name(named_name, scope, LookupFilter::Ordinary,))
        } else {
            crate::compat::cpp_try!(self.unqualified(scope, name, LookupFilter::Ordinary,))
        };
        if self.failed() {
            return Ok(BareCallee::Finished(None));
        }
        if !result.found() && self.c_before_c99_.get() && unqualified_name {
            result.binding = self.implicit_c_function(named_name_ref, scope)?;
        }
        if let Some(binding) = result.binding
            && binding.kind == BindingKind::Function
        {
            let func_ref = req(binding.as_ref().entity.get_as::<FunctionEntity>());
            if let Some(function) = crate::compat::cpp_try!(self.header_builtin(func_ref))
                && function.builtin.get() == BuiltinFunction::Intrinsic
            {
                return self
                    .builtin_operation(expr, function, scope)
                    .map(BareCallee::Finished);
            }
        }
        if !result.found() {
            if !unqualified_name {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    named_node.get().base_.location,
                    Message::new(c"undeclared function name"),
                    false,
                ));
                return Ok(BareCallee::Finished(None));
            }
            if self.deferring_reserved_.get() != 0
                && self.soft_substitution_.get() == 0
                && DeferredBuiltinName(named_name)
            {
                Self::defer_reserved_call(self, named_node.get().base_.location);
                return Ok(BareCallee::Finished(None));
            }
            Ok(BareCallee::Undeclared)
        } else {
            if result.ambiguous {
                return Err(Self::error(
                    self,
                    named_node.get().base_.location,
                    Message::new(c"ambiguous name"),
                ));
            }
            let binding = req(result.binding);
            if binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias {
                if named_name.dependent_qualifier.get() {
                    return Err(Self::error(
                        self,
                        named_node.get().base_.location,
                        Message::new(c"a dependent qualified name names a type only with typename"),
                    ));
                }
                let target = req(crate::compat::cpp_try!(
                    self.binding_type(binding.as_ref(), named_node.get().base_.location)
                ));
                if target.unqualified_type().kind == TypeKind::Class {
                    let mut view = DraftVal::<'a, Initializer>::zeroed();
                    view.set(|i| &i.kind, InitializerKind::Parenthesized);
                    view.set_opt_child_nodes(|i| &i.arguments, expr.get().arguments.as_nodes());
                    view.set(|i| &i.location, expr.get().base_.location);
                    return self
                        .class_prvalue(expr.upcast(), target, view.as_view(), Some(scope))
                        .map(BareCallee::Finished);
                }
                if expr.get().arguments.len() == 1 {
                    return self
                        .explicit_conversion(
                            expr.upcast(),
                            Some(target),
                            expr.get().arguments.as_slice()[0].get(),
                            TokenKind::OP_LPAREN,
                            Some(scope),
                        )
                        .map(BareCallee::Finished);
                }
                return Err(Self::error(
                    self,
                    expr.get().base_.location,
                    Message::new(c"functional cast with several arguments is not supported"),
                ));
            }
            let dependent = if unqualified_name && binding.kind == BindingKind::Function {
                let function = req(binding.entity.get_as::<FunctionEntity>());
                !function.member.get() && req(function.base.owner.get()).kind != ScopeKind::Block
            } else {
                false
            };
            self.naming_class_.set(None);
            self.callee_name_.set(binding.kind == BindingKind::Function);
            let callee = crate::compat::cpp_try!(self.binding_expression(
                named_node.upcast(),
                Some(named_name_ref),
                result,
                Some(scope),
            ));
            self.callee_name_.set(false);
            let mut node = callee_expr;
            while !ptr::eq(node.as_ptr(), named_node.upcast().as_ptr()) {
                self.arena_.set_ast_link(node, |e| &e.facts, callee);
                node = node.cast::<ParenExpr>().get().inner.get();
            }
            Ok(BareCallee::Bound {
                facts: callee,
                dependent,
            })
        }
    }
}

#[path = "analyzer_calls/candidate_selection.rs"]
mod candidate_selection;
