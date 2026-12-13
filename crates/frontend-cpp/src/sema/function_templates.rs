//! Translation of dev/src/sema/function_templates.cpp.
//! Original specialization keys, structural/call/target deduction, ordering,
//! defaults and specialization publication; external semantic phases stay separate.
#![forbid(unsafe_code)]

use super::analysis_records_h::Ordering;
use super::analyzer_h::{
    ActiveSpecializationHeader, Analyzer, AnalyzerFailure, SubstitutionContext,
};
use super::analyzer_keys_h::SpecializationKey;
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind};
use super::conversions_h::{IsVoid, Operand};
use super::entity_records_h::{
    ClassEntity, DirectBoundParameter, EntityKind, IsPlaceholder, TemplateParameterEntity,
};
use super::expression_facts_h::{ConversionDraft, ExprFacts, ValueCategory, kOverloadSet};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::instantiation_context_h::SoftSubstitution;
use super::lookup_h::LookupFilter;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, FunctionList, Scope};
use super::semantic_types_h::{Access, RefQualifier, Type, TypeKind, kConst, kVolatile};
use super::small_list_h::SmallList;
use super::template_records_h::{PackList, Substitution, TemplateHead, TemplateRole, TypeList};
use crate::compat::BadAlloc;
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::{all_some_refs, refs_as_opt_refs};
use crate::compat::byte_string::BorrowedCStr;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, DraftView, Node};
use std::ptr;

#[inline(always)]
fn req<T>(opt: Option<T>) -> T {
    match opt {
        Some(v) => v,
        None => super::analyzer_calls_cpp::missing_invariant(),
    }
}

#[inline(always)]
fn type_lists_equal(a: &[Option<&Type>], b: &[Option<&Type>]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(&x, &y)| x.map(ptr::from_ref) == y.map(ptr::from_ref))
}

#[inline(always)]
fn head_of(function: &FunctionEntity) -> Option<&TemplateHead> {
    function.templ.get().and_then(|templ| templ.head.get())
}

#[inline(always)]
fn has_default(head: &TemplateHead, index: usize) -> bool {
    head.default_types()
        .get(index)
        .is_some_and(|link| !link.is_null())
        || head
            .default_values()
            .get(index)
            .is_some_and(|link| !link.is_null())
}

impl<'a> Analyzer<'a> {
    pub(super) fn deduced_values_typed(
        &self,
        primary: &'a FunctionEntity,
        arguments: &TypeList<'a>,
    ) -> bool {
        let Some(head) = head_of(primary) else {
            return true;
        };
        for (&arg_opt, &parameter) in arguments
            .as_slice()
            .iter()
            .zip(head.parameter_list().iter())
        {
            let Some(arg) = arg_opt else {
                continue;
            };
            let Some(declared) = parameter.value_type.get() else {
                continue;
            };
            if !parameter.non_type.get()
                || self.holds_auto(Some(declared))
                || self.dependent_type(declared)
                || super::semantic_types_h::DeducedClassParameter(declared)
            {
                continue;
            }
            let values: &[&Type] = if arg.kind == TypeKind::Pack {
                arg.param_list()
            } else {
                std::slice::from_ref(&arg)
            };
            for &value in values {
                if value.kind == TypeKind::Value
                    && !super::template_addresses_cpp::AddressArgument(value)
                    && !ptr::eq(
                        req(value.element_type()).unqualified_type(),
                        declared.unqualified_type(),
                    )
                    && !BoundNames(
                        req(primary.base.r#type.get()).canonical_type(),
                        u32::from(parameter.depth.get()),
                        u32::from(parameter.index.get()),
                        0,
                    )
                {
                    return false;
                }
            }
        }
        true
    }

    #[inline(never)]
    pub(super) fn synthesized_type(&self, index: u32) -> Result<&'a Type, BadAlloc> {
        while self.synthesized_.len() <= index as usize {
            let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
                EntityKind::TemplateParameter,
                None,
                None,
                None,
            ));
            entity.depth.set(0x7fff);
            entity.index.set(self.synthesized_.len() as u16);
            entity.set_same_link(|p| &p.canonical, Some(entity));
            let ty = crate::compat::cpp_try!(
                self.types_
                    .named(TypeKind::TemplateParameter, entity.upcast())
            );
            entity.set_link_ref(|p| &p.base.r#type, Some(ty));
            crate::compat::cpp_try!(self.synthesized_.push(ty));
        }
        Ok(self.synthesized_.at(index as usize))
    }
}

fn SameValue(first: &Type, second: &Type) -> bool {
    if ptr::eq(first, second) {
        return true;
    }
    if first.kind != TypeKind::Value || second.kind != TypeKind::Value {
        return false;
    }
    if super::semantic_types_h::ClassTemplateValue(first)
        || super::semantic_types_h::ClassTemplateValue(second)
    {
        return false;
    }
    if super::template_addresses_cpp::AddressArgument(first)
        || super::template_addresses_cpp::AddressArgument(second)
    {
        return super::template_addresses_cpp::AddressArgument(first)
            && super::template_addresses_cpp::AddressArgument(second)
            && first.entity.ptr() == second.entity.ptr()
            && first.bound == second.bound;
    }
    let mut kind = super::integral_arithmetic_h::IntegralKind::new(0, false, false, false);
    super::integral_arithmetic_h::IntegralKindOf(second.element_type().must(), &mut kind)
        && super::integral_arithmetic_h::Representable(
            &super::semantic_types_h::Constant {
                bits: first.bound,
                r#type: first.element_type(),
            },
            kind,
        )
        && super::integral_arithmetic_h::ConvertIntegral(first.bound, kind) == second.bound
}

fn NonstaticMember(function: &FunctionEntity) -> bool {
    function.member.get() && !function.is_static.get()
}

fn BoundNames(r#type: &Type, depth: u32, index: u32, level: u32) -> bool {
    if level > 16 {
        return true;
    }
    match r#type.kind {
        TypeKind::Pointer
        | TypeKind::LValueReference
        | TypeKind::RValueReference
        | TypeKind::Expansion
        | TypeKind::Mode => BoundNames(
            r#type.element_type().must(),
            depth,
            index,
            level.wrapping_add(1),
        ),
        TypeKind::Array | TypeKind::Vector => {
            if let Some(owner) = r#type.owner.borrow()
                && let Some(bound) = DirectBoundParameter(owner)
                && u32::from(bound.depth.get()) == depth
                && u32::from(bound.index.get()) == index
            {
                return true;
            }
            BoundNames(
                r#type.element_type().must(),
                depth,
                index,
                level.wrapping_add(1),
            )
        }
        TypeKind::MemberPointer => {
            BoundNames(
                r#type.owner.borrow().must(),
                depth,
                index,
                level.wrapping_add(1),
            ) || BoundNames(
                r#type.element_type().must(),
                depth,
                index,
                level.wrapping_add(1),
            )
        }
        TypeKind::Function | TypeKind::Pack => {
            for &param in r#type.param_list() {
                if BoundNames(param, depth, index, level.wrapping_add(1)) {
                    return true;
                }
            }
            r#type.kind == TypeKind::Function
                && BoundNames(
                    r#type.element_type().must(),
                    depth,
                    index,
                    level.wrapping_add(1),
                )
        }
        TypeKind::Class => {
            if let Some(facts) = r#type.entity.get_as::<ClassEntity>().must().templ.get()
                && facts.role.get() == TemplateRole::Specialization
            {
                for &arg in facts.argument_types().unwrap_or(&[]) {
                    if let Some(arg) = arg
                        && BoundNames(arg, depth, index, level.wrapping_add(1))
                    {
                        return true;
                    }
                }
            }
            false
        }
        _ => false,
    }
}

fn Deducible(r#type: &Type, depth: u32, level: u32) -> bool {
    if level > 16 {
        return true;
    }
    match r#type.kind {
        TypeKind::TemplateParameter | TypeKind::TemplateTemplateParameter => {
            let parameter = r#type
                .unqualified_type()
                .entity
                .get_as::<TemplateParameterEntity>()
                .must();
            !IsPlaceholder(parameter) && u32::from(parameter.depth.get()) == depth
        }
        TypeKind::Pointer
        | TypeKind::LValueReference
        | TypeKind::RValueReference
        | TypeKind::Expansion
        | TypeKind::Mode => Deducible(r#type.element_type().must(), depth, level.wrapping_add(1)),
        TypeKind::Array | TypeKind::Vector => {
            if let Some(owner) = r#type.owner.borrow()
                && let Some(bound) = DirectBoundParameter(owner)
                && u32::from(bound.depth.get()) == depth
            {
                return true;
            }
            Deducible(r#type.element_type().must(), depth, level.wrapping_add(1))
        }
        TypeKind::MemberPointer => {
            Deducible(r#type.owner.borrow().must(), depth, level.wrapping_add(1))
                || Deducible(r#type.element_type().must(), depth, level.wrapping_add(1))
        }
        TypeKind::Function | TypeKind::Pack => {
            for &param in r#type.param_list() {
                if Deducible(param, depth, level.wrapping_add(1)) {
                    return true;
                }
            }
            if r#type.kind != TypeKind::Function {
                return false;
            }
            if let Some(owner) = r#type.owner.borrow()
                && let Some(parameter) = DirectBoundParameter(owner)
                && u32::from(parameter.depth.get()) == depth
            {
                return true;
            }
            Deducible(r#type.element_type().must(), depth, level.wrapping_add(1))
        }
        TypeKind::Class => {
            let Some(facts) = r#type.unqualified_type().class_entity().must().templ.get() else {
                return false;
            };
            if facts.role.get() != TemplateRole::Specialization || !facts.template_name.is_null() {
                return true;
            }
            if !facts.dependent.get() {
                return false;
            }
            if let Some(name) = facts
                .pattern
                .get()
                .and_then(|templ| templ.templ.get())
                .and_then(|tf| tf.template_name.get())
            {
                if !name.qualifier.is_null() {
                    return false;
                }
                if let Some(name_ty) = name.base.r#type.get()
                    && Deducible(name_ty, depth, level.wrapping_add(1))
                {
                    return true;
                }
            }
            for &arg in facts.argument_types().unwrap_or(&[]) {
                if let Some(arg) = arg
                    && Deducible(arg, depth, level.wrapping_add(1))
                {
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

fn NamesUndeduced(
    r#type: Option<&Type>,
    depth: u32,
    deduced: &[Option<&Type>],
    level: u32,
) -> bool {
    let Some(r#type) = r#type else {
        return false;
    };
    if level > 16 {
        return false;
    }
    if r#type.kind == TypeKind::TemplateParameter
        || r#type.kind == TypeKind::TemplateTemplateParameter
    {
        let mut parameter = r#type
            .unqualified_type()
            .entity
            .get_as::<TemplateParameterEntity>()
            .must();
        if let Some(named) = parameter.named.get() {
            parameter = named;
        }
        if IsPlaceholder(parameter) {
            return !parameter.expression.is_null()
                || NamesUndeduced(
                    parameter.qualifier.get(),
                    depth,
                    deduced,
                    level.wrapping_add(1),
                );
        }
        return u32::from(parameter.depth.get()) == depth
            && deduced
                .get(parameter.index.get() as usize)
                .is_some_and(Option::is_none);
    }
    if r#type.kind == TypeKind::Class {
        if let Some(facts) = r#type.unqualified_type().class_entity().must().templ.get()
            && facts.dependent.get()
        {
            for &arg in facts.argument_types().unwrap_or(&[]) {
                if NamesUndeduced(arg, depth, deduced, level.wrapping_add(1)) {
                    return true;
                }
            }
        }
        return false;
    }
    if NamesUndeduced(r#type.element_type(), depth, deduced, level.wrapping_add(1))
        || NamesUndeduced(r#type.owner.borrow(), depth, deduced, level.wrapping_add(1))
    {
        return true;
    }
    for &param in r#type.param_list() {
        if NamesUndeduced(Some(param), depth, deduced, level.wrapping_add(1)) {
            return true;
        }
    }
    false
}

fn Undeduced(head: &TemplateHead, deduced: &[Option<&Type>]) -> bool {
    for (&entry, &parameter) in deduced.iter().zip(head.parameter_list().iter()) {
        if entry.is_none() && !parameter.pack.get() {
            return true;
        }
    }
    false
}

fn ReferredCv(reference: &Type) -> u8 {
    let mut r#type = reference.element_type().must();
    while r#type.kind == TypeKind::Array {
        r#type = r#type.element_type().must();
    }
    r#type.cv & (kConst | kVolatile)
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn deduce_array_bound(
        &self,
        array: &'a Type,
        count: u64,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, BadAlloc> {
        let Some(bound) = array.owner.borrow().and_then(DirectBoundParameter) else {
            return Ok(true);
        };
        if u32::from(bound.depth.get()) != depth || count == 0 {
            return Ok(true);
        }
        let Some(slot) = arguments.as_mut_slice().get_mut(bound.index.get() as usize) else {
            return Ok(true);
        };
        let fundamental = req(self
            .types_
            .fundamental_ref(FundamentalType::UnsignedLongInt));
        let value = crate::compat::cpp_try!(self.types_.value(fundamental, count));
        if let Some(existing) = *slot {
            if !SameValue(existing, value) {
                return Ok(false);
            }
        } else {
            *slot = Some(value);
        }
        Ok(true)
    }

    pub(super) fn substitution_of<'s>(
        head: &TemplateHead,
        arguments: &'s [Option<&'a Type>],
    ) -> Substitution<'s, 'a> {
        let count = (head.parameter_count() as usize).min(arguments.len());
        Substitution {
            depth: head
                .parameter_list()
                .first()
                .map_or(0, |parameter| u32::from(parameter.depth.get())),
            arguments: &arguments[..count],
            elements: &[],
            bound_element: None,
        }
    }

    pub(super) fn AnyNull(types: &TypeList<'a>) -> bool {
        types.as_slice().iter().any(Option::is_none)
    }

    pub(super) fn without_cv(&self, r#type: &'a Type, cv: u8) -> Result<&'a Type, BadAlloc> {
        if r#type.kind == TypeKind::Array {
            let element =
                crate::compat::cpp_try!(self.without_cv(r#type.element_type().must(), cv));
            return self.types_.array_with_bound(
                element,
                r#type.bound,
                r#type.owner.borrow(),
                None,
                r#type.zero_length_array(),
            );
        }
        self.types_
            .qualified(r#type.unqualified_type(), r#type.cv & !cv)
    }

    pub(super) fn ordering_type(&self, r#type: &'a Type) -> Result<&'a Type, BadAlloc> {
        let mut element = r#type;
        while element.kind == TypeKind::Array {
            element = element.element_type().must();
        }
        if r#type.kind == TypeKind::Array {
            self.without_cv(r#type, element.cv)
        } else {
            Ok(r#type.unqualified_type())
        }
    }

    pub(super) fn without_level_cv(&self, r#type: &'a Type) -> Result<&'a Type, BadAlloc> {
        let r#type = r#type.unqualified_type();
        if r#type.kind == TypeKind::Pointer {
            let element =
                crate::compat::cpp_try!(self.without_level_cv(r#type.element_type().must()));
            return self.types_.pointer(element);
        }
        if r#type.kind == TypeKind::MemberPointer {
            let owner = r#type.owner.borrow().must();
            let element =
                crate::compat::cpp_try!(self.without_level_cv(r#type.element_type().must()));
            return self.types_.member_pointer(owner, element);
        }
        Ok(r#type)
    }

    pub(super) fn ordering_parameter(
        &self,
        function: &'a FunctionEntity,
        index: u32,
        inserted: bool,
    ) -> Result<Option<&'a Type>, BadAlloc> {
        let r#type = function.base.r#type.get().must();
        if !inserted {
            return Ok(r#type.param_list().get(index as usize).copied());
        }
        if index != 0 {
            return Ok(r#type
                .param_list()
                .get(index.wrapping_sub(1) as usize)
                .copied());
        }
        let owner_type = function
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must();
        let qualified =
            crate::compat::cpp_try!(self.types_.qualified(owner_type, r#type.function_cv));
        Ok(Some(crate::compat::cpp_try!(self.types_.reference(
            qualified,
            r#type.r#ref == RefQualifier::RValue
        ))))
    }

    #[inline(never)]
    pub(super) fn reference_ordering(
        &self,
        first: &'a FunctionEntity,
        second: &'a FunctionEntity,
        arguments: u32,
        form: Ordering,
    ) -> Result<i32, BadAlloc> {
        let inserting =
            form == Ordering::CallInserting && NonstaticMember(first) != NonstaticMember(second);
        let a_inserted = inserting && NonstaticMember(first);
        let b_inserted = inserting && NonstaticMember(second);
        let a_count = first
            .base
            .r#type
            .get()
            .must()
            .param_count()
            .wrapping_add(u32::from(a_inserted));
        let b_count = second
            .base
            .r#type
            .get()
            .must()
            .param_count()
            .wrapping_add(u32::from(b_inserted));
        let mut order = 0;
        let mut i = 0;
        while i < arguments && i < a_count && i < b_count {
            let mut p = crate::compat::cpp_try!(self.ordering_parameter(first, i, a_inserted))
                .must()
                .canonical_type();
            let mut q = crate::compat::cpp_try!(self.ordering_parameter(second, i, b_inserted))
                .must()
                .canonical_type();
            if p.kind == TypeKind::Expansion {
                p = p.element_type().must().canonical_type();
            }
            if q.kind == TypeKind::Expansion {
                q = q.element_type().must().canonical_type();
            }
            if !p.is_reference() || !q.is_reference() {
                i = i.wrapping_add(1);
                continue;
            }
            let mut step = 0;
            if p.kind != q.kind {
                step = if p.kind == TypeKind::LValueReference {
                    1
                } else {
                    -1
                };
            } else {
                let pcv = ReferredCv(p);
                let qcv = ReferredCv(q);
                if pcv != qcv && (pcv & qcv) == qcv {
                    step = 1;
                } else if pcv != qcv && (pcv & qcv) == pcv {
                    step = -1;
                }
            }
            if step != 0 && order != 0 && step != order {
                return Ok(0);
            }
            if step != 0 {
                order = step;
            }
            i = i.wrapping_add(1);
        }
        Ok(order)
    }

    pub(super) fn trailing_pack_unused(
        primary: &FunctionEntity,
        other: &FunctionEntity,
        arguments: u32,
    ) -> bool {
        let r#type = primary.base.r#type.get().must().canonical_type();
        r#type
            .param_list()
            .last()
            .is_some_and(|last| last.kind == TypeKind::Expansion)
            && arguments < r#type.param_count()
            && other.base.r#type.get().must().param_count() < r#type.param_count()
            && !Self::has_trailing_pack(other)
    }

    pub(super) fn has_trailing_pack(primary: &FunctionEntity) -> bool {
        let r#type = primary.base.r#type.get().must().canonical_type();
        r#type
            .param_list()
            .last()
            .is_some_and(|last| last.kind == TypeKind::Expansion)
    }

    pub(super) fn SoleTemplateHead(mut functions: Option<&FunctionList>) -> Option<&TemplateHead> {
        let mut found: Option<&TemplateHead> = None;
        while let Some(node) = functions {
            let function = node
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must();
            if !function.templated.get() {
                functions = node.next.get();
                continue;
            }
            let head = head_of(function)?;
            let Some(prev) = found else {
                found = Some(head);
                functions = node.next.get();
                continue;
            };
            for (&a, &b) in prev
                .parameter_list()
                .iter()
                .zip(head.parameter_list().iter())
            {
                if a.non_type.get() != b.non_type.get()
                    || a.template_template.get() != b.template_template.get()
                    || a.pack.get() != b.pack.get()
                    || (a.non_type.get()
                        && match (a.value_type.get(), b.value_type.get()) {
                            (Some(av), Some(bv)) => {
                                !ptr::eq(av.canonical_type(), bv.canonical_type())
                            }
                            _ => true,
                        })
                {
                    return None;
                }
            }
            if head.parameter_count() > prev.parameter_count() {
                found = Some(head);
            }
            functions = node.next.get();
        }
        found
    }
}

impl<'a> Analyzer<'a> {
    #[inline(always)]
    fn deduce_class_entity(
        &self,
        p_class: &'a ClassEntity,
        pattern: Option<&'a super::template_records_h::ClassTemplateFacts>,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        #[allow(non_snake_case)]
        let Allocation = AnalyzerFailure::Allocation;
        let a_class = req(a.entity.get_as::<ClassEntity>());
        let actual = a_class.templ.get();
        if let Some(pattern) = pattern
            && pattern.role.get() == TemplateRole::Specialization
            && Self::IsStandIn(pattern.pattern.get())
        {
            return self.deduce_stand_in(pattern, a, depth, arguments);
        }
        let (Some(pattern), Some(actual)) = (pattern, actual) else {
            return Ok(false);
        };
        if actual.role.get() != TemplateRole::Specialization {
            return Ok(false);
        }
        let own = pattern.role.get() == TemplateRole::Template;
        let templ = if own {
            Some(p_class)
        } else {
            pattern.pattern.get()
        };
        if (!own
            && (pattern.role.get() != TemplateRole::Specialization || !pattern.dependent.get()))
            || actual.pattern.get().map(ptr::from_ref) != templ.map(ptr::from_ref)
        {
            return Ok(false);
        }
        let actual_args = actual.argument_types().unwrap_or(&[]);
        if !own {
            let pattern_args = pattern.argument_types().unwrap_or(&[]);
            if pattern_args
                .iter()
                .any(|&arg| arg.is_some_and(|t| t.kind == TypeKind::Expansion))
            {
                let mut given = TypeList::new();
                crate::compat::cpp_try!(
                    Self::flattened_arguments(actual_args, &mut given).map_err(Allocation)
                );
                return self.deduce_list(pattern_args, given.as_slice(), depth, arguments);
            }
            if pattern_args.len() != actual_args.len() {
                return Ok(false);
            }
            for (&expected, &actual_arg) in pattern_args.iter().zip(actual_args.iter()) {
                if !crate::compat::cpp_try!(self.deduce_type(
                    req(expected),
                    req(actual_arg),
                    depth,
                    arguments,
                    false,
                )) {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        let head = req(pattern.head.get());
        let params = head.parameter_list();
        if params.len() != actual_args.len() {
            return Ok(false);
        }
        for (&parameter, &actual_arg) in params.iter().zip(actual_args.iter()) {
            let mut expected = req(req(parameter.canonical.get()).base.r#type.get());
            if parameter.pack.get() {
                let expansion =
                    crate::compat::cpp_try!(self.types_.expansion(expected).map_err(Allocation));
                expected =
                    crate::compat::cpp_try!(self.types_.pack(&[expansion]).map_err(Allocation));
            }
            if !crate::compat::cpp_try!(self.deduce_type(
                expected,
                req(actual_arg),
                depth,
                arguments,
                false,
            )) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn deduce_class(
        &self,
        p: &'a Type,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let p_class = req(p.entity.get_as::<ClassEntity>());
        self.deduce_class_entity(p_class, p_class.templ.get(), a, depth, arguments)
    }

    #[cold]
    #[inline(never)]
    fn deduce_type_special(
        &self,
        p: &'a Type,
        p_unqual: &'a Type,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
        extra_cv: bool,
    ) -> Result<bool, AnalyzerFailure> {
        #[allow(non_snake_case)]
        let Allocation = AnalyzerFailure::Allocation;
        match p.kind {
            TypeKind::BoundPack => {
                let pack = req(p_unqual.element_type());
                let elem_idx = self.deduced_element_.get();
                if elem_idx < 0 {
                    return Ok(ptr::eq(p, a));
                }
                let Some(&selected) = pack.param_list().get(elem_idx as usize) else {
                    return Ok(ptr::eq(p, a));
                };
                let qualified = crate::compat::cpp_try!(
                    self.types_.qualified(selected, p.cv).map_err(Allocation)
                );
                self.deduce_type(qualified, a, depth, arguments, extra_cv)
            }
            TypeKind::Mode => self.deduce_type(
                req(p.element_type()),
                if a.kind == TypeKind::Mode {
                    req(a.element_type())
                } else {
                    a
                },
                depth,
                arguments,
                extra_cv,
            ),
            TypeKind::TemplateTemplateParameter => {
                let parameter = req(p.entity.get_as::<TemplateParameterEntity>());
                if !parameter.qualifier.is_null() {
                    return Ok(true);
                }
                if u32::from(parameter.depth.get()) != depth {
                    return Ok(ptr::eq(p, a));
                }
                let Some(slot) = arguments
                    .as_mut_slice()
                    .get_mut(parameter.index.get() as usize)
                else {
                    return Ok(ptr::eq(p, a));
                };
                if a.kind != TypeKind::Template && a.kind != TypeKind::TemplateTemplateParameter {
                    return Ok(false);
                }
                if let Some(existing) = *slot {
                    return Ok(ptr::eq(existing, a));
                }
                *slot = Some(a);
                Ok(true)
            }
            _ => unreachable!(),
        }
    }

    #[cold]
    #[inline(never)]
    fn deduce_dependent_array_bound(
        &self,
        p: &'a Type,
        p_owner: &'a Type,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        #[allow(non_snake_case)]
        let Allocation = AnalyzerFailure::Allocation;
        if a.owner.is_null()
            && !crate::compat::cpp_try!(
                self.deduce_array_bound(p, a.bound, depth, arguments)
                    .map_err(Allocation)
            )
        {
            return Ok(false);
        }
        if let Some(a_owner) = a.owner.borrow() {
            let parameter = DirectBoundParameter(p_owner);
            let argument = DirectBoundParameter(a_owner);
            if let Some(parameter) = parameter
                && u32::from(parameter.depth.get()) == depth
                && !crate::compat::cpp_try!(self.deduce_type(
                    req(parameter.base.r#type.get()),
                    if let Some(argument) = argument {
                        req(argument.base.r#type.get())
                    } else {
                        a_owner
                    },
                    depth,
                    arguments,
                    false,
                ))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[cold]
    #[inline(never)]
    fn deduce_vector_type(
        &self,
        p: &'a Type,
        p_unqual: &'a Type,
        a: &'a Type,
        a_unqual: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        #[allow(non_snake_case)]
        let Allocation = AnalyzerFailure::Allocation;
        let Some(p_owner) = p.owner.borrow() else {
            return Ok(ptr::eq(p_unqual, a_unqual));
        };
        if !a.owner.is_null() {
            return Ok(ptr::eq(p_unqual, a_unqual));
        }
        if let Some(size) = DirectBoundParameter(p_owner)
            && u32::from(size.depth.get()) == depth
            && let Some(slot) = arguments.as_mut_slice().get_mut(size.index.get() as usize)
        {
            let count = if p.variadic {
                a.bound
                    .wrapping_mul(u64::from(super::fundamental_type_cpp::FundamentalTypeSize(
                        req(a.element_type()).fundamental,
                    )))
            } else {
                a.bound
            };
            let fundamental = req(self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt));
            let value =
                crate::compat::cpp_try!(self.types_.value(fundamental, count).map_err(Allocation));
            if let Some(existing) = *slot {
                if !SameValue(existing, value) {
                    return Ok(false);
                }
            } else {
                *slot = Some(value);
            }
        }
        self.deduce_type(
            req(p.element_type()).unqualified_type(),
            req(a.element_type()).unqualified_type(),
            depth,
            arguments,
            false,
        )
    }

    #[cold]
    #[inline(never)]
    fn deduce_function_exception(
        &self,
        p: &'a Type,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(p_owner) = p.owner.borrow() else {
            return Ok(false);
        };
        if !self.dependent_type(p_owner) {
            return Ok(false);
        }
        let exception = if let Some(a_owner) = a.owner.borrow() {
            a_owner
        } else {
            let boolean = req(self.types_.fundamental_ref(FundamentalType::Bool));
            crate::compat::cpp_try!(self.types_.value(boolean, 0))
        };
        let pattern = match DirectBoundParameter(p_owner) {
            None => p_owner,
            Some(parameter) => req(req(parameter.canonical.get()).base.r#type.get()),
        };
        self.deduce_type(pattern, exception, depth, arguments, false)
    }

    #[inline(never)]
    pub(super) fn deduce_type(
        &self,
        p: &'a Type,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
        extra_cv: bool,
    ) -> Result<bool, AnalyzerFailure> {
        #[allow(non_snake_case)]
        let Allocation = AnalyzerFailure::Allocation;
        let p = p.canonical_type();
        let a = a.canonical_type();
        let p_unqual = p.unqualified_type();
        let a_unqual = a.unqualified_type();
        match p.kind {
            TypeKind::TemplateParameter => {
                let parameter = req(p_unqual.entity.get_as::<TemplateParameterEntity>());
                if IsPlaceholder(parameter) {
                    return Ok(true);
                }
                if u32::from(parameter.depth.get()) != depth {
                    return Ok(ptr::eq(p, a));
                }
                let Some(slot) = arguments
                    .as_mut_slice()
                    .get_mut(parameter.index.get() as usize)
                else {
                    return Ok(ptr::eq(p, a));
                };
                let deduced = if a.kind != TypeKind::Array {
                    if p.cv == 0 {
                        a
                    } else {
                        if (p.cv & !a.cv) != 0 && !extra_cv {
                            return Ok(false);
                        }
                        let rem_cv = a.cv & !p.cv;
                        if rem_cv == a.cv {
                            a
                        } else if rem_cv == 0 {
                            a_unqual
                        } else {
                            crate::compat::cpp_try!(
                                self.types_.qualified(a_unqual, rem_cv).map_err(Allocation)
                            )
                        }
                    }
                } else {
                    let mut element = req(a.element_type());
                    while element.kind == TypeKind::Array {
                        element = req(element.element_type());
                    }
                    if (p.cv & !element.cv) != 0 && !extra_cv {
                        return Ok(false);
                    }
                    crate::compat::cpp_try!(self.without_cv(a, p.cv).map_err(Allocation))
                };
                if let Some(existing) = *slot {
                    return Ok(ptr::eq(existing, deduced));
                }
                *slot = Some(deduced);
                Ok(true)
            }
            TypeKind::Class => {
                let aliased_p =
                    crate::compat::cpp_try!(self.aliased_class_type(p).map_err(Allocation));
                let aliased_a = if a.kind == TypeKind::Class {
                    crate::compat::cpp_try!(self.aliased_class_type(a).map_err(Allocation))
                } else {
                    a
                };
                if !ptr::eq(aliased_p, p) || !ptr::eq(aliased_a, a) {
                    return self.deduce_type(aliased_p, aliased_a, depth, arguments, extra_cv);
                }
                let p_class = req(p_unqual.entity.get_as::<ClassEntity>());
                let pattern = p_class.templ.get();
                if let Some(facts) = pattern
                    && facts.role.get() == TemplateRole::Specialization
                    && facts
                        .pattern
                        .get()
                        .and_then(|pat| pat.templ.get())
                        .is_some_and(|tf| tf.alias_stand_in.get())
                {
                    return Ok(true);
                }
                if a.kind != TypeKind::Class || (p.cv != a.cv && !(extra_cv && (a.cv & !p.cv) == 0))
                {
                    return Ok(false);
                }
                if ptr::eq(p_unqual, a_unqual) {
                    return Ok(true);
                }
                Ok(self.dependent_type(p)
                    && crate::compat::cpp_try!(
                        self.deduce_class_entity(p_class, pattern, a_unqual, depth, arguments,)
                    ))
            }
            TypeKind::BoundPack | TypeKind::Mode | TypeKind::TemplateTemplateParameter => {
                self.deduce_type_special(p, p_unqual, a, depth, arguments, extra_cv)
            }
            kind => {
                if kind != a.kind {
                    if a.kind == TypeKind::Class {
                        let aliased_a =
                            crate::compat::cpp_try!(self.aliased_class_type(a).map_err(Allocation));
                        if !ptr::eq(aliased_a, a) {
                            return self.deduce_type(p, aliased_a, depth, arguments, extra_cv);
                        }
                    }
                    return Ok(false);
                }
                if p.cv != a.cv && !(extra_cv && (a.cv & !p.cv) == 0) {
                    return Ok(false);
                }
                match kind {
                    TypeKind::Pointer | TypeKind::LValueReference | TypeKind::RValueReference => {
                        self.deduce_type(
                            req(p.element_type()),
                            req(a.element_type()),
                            depth,
                            arguments,
                            extra_cv && kind == TypeKind::Pointer,
                        )
                    }
                    TypeKind::MemberPointer => Ok(crate::compat::cpp_try!(self.deduce_type(
                        req(p.owner.borrow()),
                        req(a.owner.borrow()),
                        depth,
                        arguments,
                        false,
                    )) && crate::compat::cpp_try!(self.deduce_type(
                        req(p.element_type()),
                        req(a.element_type()),
                        depth,
                        arguments,
                        extra_cv,
                    ))),
                    TypeKind::Array => {
                        if p.zero_length_array() != a.zero_length_array() {
                            return Ok(false);
                        }
                        if let Some(p_owner) = p.owner.borrow() {
                            if !crate::compat::cpp_try!(
                                self.deduce_dependent_array_bound(p, p_owner, a, depth, arguments,)
                            ) {
                                return Ok(false);
                            }
                        } else if p.bound != a.bound {
                            return Ok(false);
                        }
                        self.deduce_type(
                            req(p.element_type()),
                            req(a.element_type()),
                            depth,
                            arguments,
                            extra_cv,
                        )
                    }
                    TypeKind::Vector => {
                        self.deduce_vector_type(p, p_unqual, a, a_unqual, depth, arguments)
                    }
                    TypeKind::Function => {
                        if p.variadic != a.variadic
                            || p.function_cv != a.function_cv
                            || p.r#ref != a.r#ref
                        {
                            return Ok(false);
                        }
                        if p.owner.ptr() != a.owner.ptr()
                            && !crate::compat::cpp_try!(
                                self.deduce_function_exception(p, a, depth, arguments)
                            )
                        {
                            return Ok(false);
                        }
                        let p_params = p.param_list();
                        if p_params
                            .last()
                            .is_some_and(|last| last.kind == TypeKind::Expansion)
                        {
                            let pattern = crate::compat::cpp_try!(
                                self.types_.pack(p_params).map_err(Allocation)
                            );
                            let actual = crate::compat::cpp_try!(
                                self.types_.pack(a.param_list()).map_err(Allocation)
                            );
                            if !crate::compat::cpp_try!(
                                self.deduce_pack(pattern, actual, depth, arguments)
                            ) {
                                return Ok(false);
                            }
                        } else {
                            let a_params = a.param_list();
                            if p_params.len() != a_params.len() {
                                return Ok(false);
                            }
                            for (&pp, &ap) in p_params.iter().zip(a_params.iter()) {
                                if ap.kind == TypeKind::Expansion
                                    || !crate::compat::cpp_try!(
                                        self.deduce_type(pp, ap, depth, arguments, false)
                                    )
                                {
                                    return Ok(false);
                                }
                            }
                        }
                        self.deduce_type(
                            req(p.element_type()),
                            req(a.element_type()),
                            depth,
                            arguments,
                            false,
                        )
                    }
                    TypeKind::Pack => self.deduce_pack(p, a, depth, arguments),
                    TypeKind::Value => Ok(SameValue(p, a)),
                    _ => Ok(ptr::eq(p_unqual, a_unqual)),
                }
            }
        }
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn substitute(
        &self,
        r#type: Option<&'a Type>,
        substitution: &Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let Some(r#type) = r#type else {
            return Ok(None);
        };
        match r#type.kind {
            TypeKind::TemplateParameter => {
                let parameter = r#type.entity.get_as::<TemplateParameterEntity>().must();
                if !parameter.qualifier.is_null() {
                    return self.substitute_member(r#type, substitution);
                }
                if !parameter.expression.is_null() {
                    return if parameter.non_type.get() {
                        self.substitute_value(r#type, substitution)
                    } else {
                        self.substitute_decltype(r#type, substitution)
                    };
                }
                let index = parameter.index.get() as usize;
                let arg = if u32::from(parameter.depth.get()) == substitution.depth {
                    substitution.arguments.get(index).copied().flatten()
                } else {
                    None
                };
                let Some(mut argument) = arg else {
                    return Ok(Some(r#type));
                };
                let unqual_ptr = ptr::from_ref(r#type.unqualified_type());
                if unqual_ptr == self.auto_placeholder()
                    || unqual_ptr == self.decltype_auto_placeholder()
                {
                    return Ok(Some(r#type));
                }
                if parameter.pack.get()
                    && argument.kind == TypeKind::Pack
                    && let Some(&element) = substitution.elements.get(index)
                    && element >= 0
                    && let Some(&selected) = argument.param_list().get(element as usize)
                {
                    argument = if selected.kind == TypeKind::Expansion {
                        selected.element_type().must()
                    } else {
                        selected
                    };
                }
                Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(argument, r#type.cv)
                )))
            }
            TypeKind::TemplateTemplateParameter => {
                self.substitute_template_name(r#type, substitution)
            }
            TypeKind::Class => self.substitute_class(r#type, substitution),
            TypeKind::Enum => {
                if self.dependent_type(r#type) {
                    self.substitute_member(r#type, substitution)
                } else {
                    Ok(Some(r#type))
                }
            }
            TypeKind::Pointer => {
                let Some(element) =
                    crate::compat::cpp_try!(self.substitute(r#type.element_type(), substitution))
                else {
                    return Ok(None);
                };
                let Some(pointer) = crate::compat::cpp_try!(self.checked_pointer(element, 0))
                else {
                    return Ok(None);
                };
                Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(pointer, r#type.cv)
                )))
            }
            TypeKind::LValueReference | TypeKind::RValueReference => {
                let Some(element) =
                    crate::compat::cpp_try!(self.substitute(r#type.element_type(), substitution))
                else {
                    return Ok(None);
                };
                if ptr::from_ref(element.unqualified_type())
                    == self.types_.fundamental(FundamentalType::Void)
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        0,
                        super::analyzer_h::Message::new(c"reference to void"),
                        false,
                    ));
                    return Ok(None);
                }
                Ok(Some(crate::compat::cpp_try!(self.types_.reference(
                    element,
                    r#type.kind == TypeKind::RValueReference
                ))))
            }
            TypeKind::MemberPointer => {
                let owner =
                    crate::compat::cpp_try!(self.substitute(r#type.owner.borrow(), substitution));
                let element =
                    crate::compat::cpp_try!(self.substitute(r#type.element_type(), substitution));
                let (Some(owner), Some(element)) = (owner, element) else {
                    return Ok(None);
                };
                if (owner.unqualified_type().kind != TypeKind::Class && !self.dependent_type(owner))
                    || element.is_reference()
                    || ptr::from_ref(element.unqualified_type())
                        == self.types_.fundamental(FundamentalType::Void)
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        0,
                        super::analyzer_h::Message::new(c"an invalid pointer to member type"),
                        false,
                    ));
                    return Ok(None);
                }
                let member = crate::compat::cpp_try!(
                    self.types_
                        .member_pointer(owner.unqualified_type(), element)
                );
                Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(member, r#type.cv)
                )))
            }
            TypeKind::Array => {
                if !r#type.owner.is_null() {
                    return self.substitute_bound(r#type, substitution);
                }
                let Some(element) =
                    crate::compat::cpp_try!(self.substitute(r#type.element_type(), substitution))
                else {
                    return Ok(None);
                };
                self.checked_array(element, r#type.bound, 0, r#type.zero_length_array())
            }
            TypeKind::Mode => {
                let Some(element) =
                    crate::compat::cpp_try!(self.substitute(r#type.element_type(), substitution))
                else {
                    return Ok(None);
                };
                let Some(applied) = crate::compat::cpp_try!(self.apply_mode(
                    element,
                    r#type.fundamental,
                    0,
                    r#type.bound != 0,
                )) else {
                    return Ok(None);
                };
                Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(applied, r#type.cv)
                )))
            }
            TypeKind::Vector => {
                if r#type.owner.is_null() {
                    let Some(lane) = self.substitute(r#type.element_type(), substitution)? else {
                        return Ok(None);
                    };
                    let vector = self.types_.vector_with_kind(
                        lane,
                        r#type.bound,
                        None,
                        false,
                        r#type.extended_vector(),
                    )?;
                    return Ok(Some(self.types_.qualified(vector, r#type.cv)?));
                }
                let Some(vector) = crate::compat::cpp_try!(
                    self.substitute_vector_size(r#type.unqualified_type(), substitution)
                ) else {
                    return Ok(None);
                };
                Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(vector, r#type.cv)
                )))
            }
            TypeKind::Function => self.substitute_function(r#type, substitution, true),
            TypeKind::Pack => {
                let mut elements = TypeList::new();
                crate::compat::cpp_try!(self.substitute_list(
                    refs_as_opt_refs(r#type.param_list()),
                    substitution,
                    &mut elements,
                ));
                let Some(elems) = all_some_refs(elements.as_slice()) else {
                    return Ok(None);
                };
                Ok(Some(crate::compat::cpp_try!(self.types_.pack(elems))))
            }
            TypeKind::Expansion => {
                let mut whole = *substitution;
                whole.bound_element = None;
                let Some(pattern) =
                    crate::compat::cpp_try!(self.substitute(r#type.element_type(), &whole))
                else {
                    return Ok(None);
                };
                Ok(Some(crate::compat::cpp_try!(
                    self.types_.expansion(pattern)
                )))
            }
            TypeKind::BoundPack => {
                let Some(bound_element) = substitution.bound_element else {
                    return Ok(Some(r#type));
                };
                let Some(&selected) = r#type
                    .element_type()
                    .must()
                    .param_list()
                    .get(bound_element as usize)
                else {
                    return Ok(Some(r#type));
                };
                let argument = if selected.kind == TypeKind::Expansion {
                    selected.element_type().must()
                } else {
                    selected
                };
                Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(argument, r#type.cv)
                )))
            }
            _ => Ok(Some(r#type)),
        }
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn deduce_for_target(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        mut function: &'a Type,
        given: Option<&'a Type>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        let Some(head) = head_of(primary_ref) else {
            return Ok(None);
        };
        let mut arguments = crate::compat::cpp_try!(TypeList::try_with_len(
            head.parameter_count() as usize,
            None,
        ));
        if let Some(given) = given {
            for (dst, &src) in arguments
                .as_mut_slice()
                .iter_mut()
                .zip(given.param_list().iter())
            {
                *dst = Some(src);
            }
        }
        let depth = head
            .parameter_list()
            .first()
            .map_or(0, |p| u32::from(p.depth.get()));
        let mut written = primary_ref.base.r#type.get().must().canonical_type();
        let placeholder = primary_ref.placeholder_result.get();
        if placeholder {
            written = self.signature_of(written)?;
            function = self.signature_of(function)?;
        }
        let pattern = self.declaration_pattern(written, function, depth)?;
        if !crate::compat::cpp_try!(self.deduce_type(
            pattern,
            function,
            depth,
            &mut arguments,
            false
        )) {
            return Ok(None);
        }
        let selected = self.deduced_specialization(primary, &mut arguments, None)?;
        if placeholder
            && let Some(selected_ref) = selected
            && !self.require_deduced(selected_ref.as_ref(), location)?
        {
            return Ok(None);
        }
        Ok(selected)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn complete_deduction(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        let head = req(head_of(primary_ref));
        let mut arguments_dependent = false;
        let mut checked = 0usize;
        let args = arguments.as_mut_slice();
        for i in 0..args.len() {
            if let Some(argument) = args[i] {
                args[i] = Some(argument.canonical_type());
                continue;
            }
            if head.parameter_list().get(i).is_some_and(|p| p.pack.get()) {
                args[i] = Some(crate::compat::cpp_try!(self.types_.pack(&[])));
                continue;
            }
            if !has_default(head, i) {
                return Ok(false);
            }
            let probe = SpecializationKey {
                primary: ptr::from_ref(&primary_ref.base),
                arguments: KeySlice::from_slice(&args[..i]),
            };
            if let Some(found) = self.deduced_defaults_.find_by(&probe) {
                args[i] = Some(found);
                continue;
            }
            while self.template_depth_.get() != 0 && checked < i && !arguments_dependent {
                if let Some(arg) = args[checked] {
                    arguments_dependent = self.dependent_type(arg);
                }
                checked = checked.wrapping_add(1);
            }
            let head_node = primary
                .get_same_link(|f| &f.templ)
                .must()
                .get_same_link(|t| &t.head)
                .must();
            let Some(argument) = crate::compat::cpp_try!(self.template_default(
                head_node,
                (args, i as u32),
                arguments_dependent,
                true,
                None,
                false,
            )) else {
                return Ok(false);
            };
            if self.failed() {
                return Ok(false);
            }
            let argument = argument.canonical_type();
            let stored = crate::compat::cpp_try!(self.arena_.copy_slice(&args[..i]));
            let key = SpecializationKey {
                primary: ptr::from_ref(&primary_ref.base),
                arguments: KeySlice::from_slice(stored),
            };
            crate::compat::cpp_try!(self.deduced_defaults_.insert(&key, &argument));
            args[i] = Some(argument);
        }
        Ok(true)
    }
}

#[derive(Clone, Copy)]
pub(super) enum DeductionCalls<'s, 'a> {
    Nodes(&'s [Option<Node<'a, Expr>>]),
    SingleValue {
        r#type: &'a Type,
        category: ValueCategory,
    },
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn deduced_specialization(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        arguments: &mut TypeList<'a>,
        call_arguments: Option<DeductionCalls<'_, 'a>>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        if !self.deduced_values_typed(primary_ref, arguments) {
            return Ok(None);
        }
        let saved = self.substitution_context_.get();
        self.substitution_context_
            .set(Some(SubstitutionContext::Function(primary_ref)));
        let soft = SoftSubstitution::new(self);
        let mut function = None;
        if crate::compat::cpp_try!(self.complete_deduction(primary, arguments)) {
            let fixed_ok = match call_arguments {
                None => true,
                Some(calls) => {
                    crate::compat::cpp_try!(self.fixed_call_arguments(
                        primary_ref,
                        arguments,
                        calls
                    ))
                }
            };
            if fixed_ok {
                function = crate::compat::cpp_try!(self.specialize(primary, arguments));
            }
        }
        self.substitution_context_.set(saved);
        Ok(if soft.failed() { None } else { function })
    }

    #[inline(never)]
    pub(super) fn specialize(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        given: &TypeList<'a>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        let mut arguments = TypeList::new();
        let primary_templ = primary_ref.templ.get().must();
        let head = primary_templ.head.get().must();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            given.as_slice(),
            &mut arguments,
            false,
            0,
            false,
        )) {
            return Ok(None);
        }
        if self.cxx20_.get()
            && !crate::compat::cpp_try!(self.template_constraints_satisfied(
                Some(head),
                &arguments,
                0
            ))
        {
            return Ok(None);
        }
        let probe = SpecializationKey {
            primary: ptr::from_ref(&primary_ref.base),
            arguments: KeySlice::from_slice(arguments.as_slice()),
        };
        if let Some(found) = self.specializations_.find_by(&probe) {
            return Ok(Some(found.cast::<FunctionEntity>()));
        }
        let classes = self.class_instantiations_.len();
        let active_probe = ActiveSpecializationHeader {
            primary: ptr::from_ref(&primary_ref.base),
            classes,
        };
        let recursive = self
            .specializing_
            .find_map(|_, header, slice, ()| {
                if header.primary == active_probe.primary
                    && header.classes == active_probe.classes
                    && type_lists_equal(slice, arguments.as_slice())
                {
                    Some(())
                } else {
                    None
                }
            })
            .is_some();
        if recursive {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                0,
                super::analyzer_h::Message::new(
                    c"a function template specialization's substitution needs itself"
                ),
                true,
            ));
            return Ok(None);
        }
        let substitution = Self::substitution_of(head, arguments.as_slice());
        let pattern = primary_templ
            .definition_type
            .get()
            .unwrap_or_else(|| primary_ref.base.r#type.get().must());
        let ty = crate::compat::cpp_try!(self.specializing_.with_frame(
            active_probe,
            arguments.as_slice(),
            (),
            || {
                if pattern.kind == TypeKind::Function {
                    self.substitute_function(
                        pattern,
                        &substitution,
                        !primary_templ.trailing_result.get(),
                    )
                } else {
                    self.substitute(Some(pattern), &substitution)
                }
            },
        ));
        let Some(ty) = ty else {
            return Ok(None);
        };
        if ty.kind != TypeKind::Function {
            return Ok(None);
        }
        if let Some(found) = self.specializations_.find_by(&probe) {
            return Ok(Some(found.cast::<FunctionEntity>()));
        }
        let function = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            primary_ref.base.name.borrow(),
            primary.get_same_link(|f| &f.base.owner),
            Some(ty),
        ));
        function.set_cstr_link(
            |f| &f.label,
            primary_ref.label.as_cstr().map(BorrowedCStr::new),
        );
        function.member.set(primary_ref.member.get());
        function
            .public_special_access
            .set(primary_ref.public_special_access.get());
        function.is_static.set(primary_ref.is_static.get());
        function.constructor.set(primary_ref.constructor.get());
        function.conversion.set(primary_ref.conversion.get());
        function.is_operator.set(primary_ref.is_operator.get());
        function
            .operator_token
            .set(primary_ref.operator_token.get());
        function
            .operator_array
            .set(primary_ref.operator_array.get());
        function.is_explicit.set(primary_ref.is_explicit.get());
        let pending = self.explicit_index_.find(ptr::from_ref(primary_ref).cast());
        if pending != PointerMap::kMissing {
            let earlier = self.failed();
            let explicit = self.explicits_.at(pending as usize);
            function.is_explicit.set(crate::compat::cpp_try!(
                self.specialized_explicit(explicit, &arguments)
            ));
            if !earlier && self.failed() {
                return Ok(None);
            }
        }
        function.is_inline.set(primary_ref.is_inline.get());
        function.deleted.set(primary_ref.deleted.get());
        function.is_constexpr.set(primary_ref.is_constexpr.get());
        function
            .is_consteval()
            .set(primary_ref.is_consteval().get());
        function.nothrow.set(primary_ref.nothrow.get());
        function
            .exception_spec
            .set(primary_ref.exception_spec.get());
        function
            .noexcept_pending
            .set(primary_ref.noexcept_pending.get());
        function
            .internal_linkage
            .set(primary_ref.internal_linkage.get());
        function.no_inline.set(primary_ref.no_inline.get());
        function.naked().set(primary_ref.naked().get());
        function.used().set(primary_ref.used().get());
        function.effects.set(primary_ref.effects.get());
        function
            .returns_nonnull
            .set(primary_ref.returns_nonnull.get());
        function
            .noalias_result
            .set(primary_ref.noalias_result.get());
        function.cold.set(primary_ref.cold.get());
        function.noreturn().set(primary_ref.noreturn().get());
        let signature = crate::compat::cpp_try!(self.signature_of(ty));
        function.set_link_ref(|f| &f.signature, Some(signature));
        function.set_link_ref(|f| &f.parameters, primary_ref.parameters.get());
        if let Some(src) = primary_ref.default_arguments_slice() {
            let pattern = primary_ref.base.r#type.get().must().canonical_type();
            let pattern_params = pattern.param_list();
            let count = ty.param_count() as usize;
            let defaults =
                crate::compat::cpp_try!(self.arena_.alloc_zeroed_cell_slice::<Link<Expr>>(count));
            let mut front = 0usize;
            while front < pattern_params.len()
                && front < count
                && pattern_params[front].kind != TypeKind::Expansion
            {
                defaults.copy_from(front, src, front);
                front = front.wrapping_add(1);
            }
            let mut back = 1usize;
            while front < pattern_params.len()
                && back <= pattern_params.len().wrapping_sub(front)
                && back <= count.wrapping_sub(front)
                && pattern_params[pattern_params.len().wrapping_sub(back)].kind
                    != TypeKind::Expansion
            {
                defaults.copy_from(
                    count.wrapping_sub(back),
                    src,
                    pattern_params.len().wrapping_sub(back),
                );
                back = back.wrapping_add(1);
            }
            function.set_packed_cell_slice(|f| &f.default_arguments, defaults);
        }
        function.set_same_link(|f| &f.primary, Some(primary));
        function.instantiated.set(true);
        let facts = crate::compat::cpp_try!(self.function_template_facts(function));
        let arg_refs = all_some_refs(arguments.as_slice()).must();
        let copied_arguments = crate::compat::cpp_try!(self.arena_.copy_slice(arg_refs));
        facts.set_ref_slice(|f| &f.arguments, copied_arguments);
        facts.set_link_ref(|f| &f.definition_type, primary_templ.definition_type.get());
        let key = SpecializationKey {
            primary: ptr::from_ref(&primary_ref.base),
            arguments: KeySlice::from_ref_slice(copied_arguments),
        };
        crate::compat::cpp_try!(self.specializations_.insert(&key, &function.upcast()));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .specializations
                .set(self.graph_.specializations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .specializations
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(Some(function))
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn deduce_for_operand(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        from: &DraftView<'a, ExprFacts>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        let Some(head) = head_of(primary_ref) else {
            return Ok(None);
        };
        let ty = primary_ref.base.r#type.get().must().canonical_type();
        let params = ty.param_list();
        if params.is_empty() {
            return Ok(None);
        }
        let depth = head
            .parameter_list()
            .first()
            .map_or(0, |p| u32::from(p.depth.get()));
        let mut arguments = crate::compat::cpp_try!(TypeList::try_with_len(
            head.parameter_count() as usize,
            None,
        ));
        if let Some(&parameter) = params.iter().find(|p| p.kind != TypeKind::Expansion) {
            let aliased = crate::compat::cpp_try!(self.aliased_type(parameter));
            if self.dependent_type(aliased)
                && !crate::compat::cpp_try!(self.deduce_argument(
                    parameter,
                    from.link_ref(|f| &f.r#type).must(),
                    from.get().category(),
                    depth,
                    &mut arguments,
                ))
            {
                return Ok(None);
            }
            return self.deduced_specialization(primary, &mut arguments, None);
        }
        let pattern = params.last().must().element_type().must();
        let mut packs = PackList::new();
        let mut bound = TypeList::new();
        crate::compat::cpp_try!(Self::unexpanded_packs(
            Some(pattern),
            depth,
            &mut packs,
            Some(&mut bound),
            true,
        ));
        if !bound.is_empty() {
            return Ok(None);
        }
        if !packs.is_empty()
            && !crate::compat::cpp_try!(self.deduce_argument(
                pattern,
                from.link_ref(|f| &f.r#type).must(),
                from.get().category(),
                depth,
                &mut arguments,
            ))
        {
            return Ok(None);
        }
        let args = arguments.as_mut_slice();
        for &pack_idx in packs.as_slice() {
            let Some(slot) = args.get_mut(pack_idx as usize) else {
                return Ok(None);
            };
            let Some(argument) = *slot else {
                return Ok(None);
            };
            let element = argument.canonical_type();
            *slot = Some(crate::compat::cpp_try!(self.types_.pack(&[element])));
        }
        self.deduced_specialization(primary, &mut arguments, None)
    }

    #[inline(never)]
    pub(super) fn deduce_for_call(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        calls: DeductionCalls<'_, 'a>,
        explicit: Option<&TypeList<'a>>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        let Some(primary_templ) = primary_ref.templ.get() else {
            return Ok(None);
        };
        let Some(head) = primary_templ.head.get() else {
            return Ok(None);
        };
        let mut arguments = crate::compat::cpp_try!(TypeList::try_with_len(
            head.parameter_count() as usize,
            None,
        ));
        let mut prefixes = TypeList::new();
        let mut zipped_prefix = false;
        let mut zipped_prefixes = TypeList::new();
        let mut parameters = TypeList::new();
        let depth;
        let param_slice: &[&'a Type] = if let Some(explicit_list) = explicit {
            {
                let mut converted = TypeList::new();
                if !crate::compat::cpp_try!(self.match_template_arguments(
                    head,
                    explicit_list.as_slice(),
                    &mut converted,
                    false,
                    0,
                    true,
                )) {
                    return Ok(None);
                }
                for (dst, &src) in arguments
                    .as_mut_slice()
                    .iter_mut()
                    .zip(converted.as_slice().iter())
                {
                    *dst = src;
                }
            }
            depth = head
                .parameter_list()
                .first()
                .map_or(0, |p| u32::from(p.depth.get()));
            let ty = req(primary_ref.base.r#type.get()).canonical_type();
            let ty_params = ty.param_list();
            if !ty_params.is_empty() {
                let args = arguments.as_mut_slice();
                for (i, (slot, &parameter)) in args
                    .iter_mut()
                    .zip(head.parameter_list().iter())
                    .enumerate()
                {
                    let Some(argument) = *slot else {
                        continue;
                    };
                    if !parameter.pack.get() || argument.kind != TypeKind::Pack {
                        continue;
                    }
                    if prefixes.is_empty() {
                        prefixes.try_resize(head.parameter_count() as usize, None)?;
                    }
                    if let Some(pref_slot) = prefixes.as_mut_slice().get_mut(i) {
                        *pref_slot = Some(argument);
                    }
                    let mut elements = TypeList::new();
                    Self::flattened_arguments(&[Some(argument)], &mut elements)?;
                    let residual = Some(self.types_.expansion(req(parameter.base.r#type.get()))?);
                    elements.push(residual)?;
                    let elems = req(all_some_refs(elements.as_slice()));
                    *slot = Some(self.types_.pack(elems)?);
                }
            }
            let mut zipped_arguments = TypeList::new();
            if !prefixes.is_empty()
                && let Some(&last) = ty_params.last()
                && last.kind == TypeKind::Expansion
            {
                let mut packs = PackList::new();
                Self::unexpanded_packs(last.element_type(), depth, &mut packs, None, true)?;
                let pref_slice = prefixes.as_slice();
                let arg_slice = arguments.as_slice();
                let mut fixed = false;
                let mut unknown = false;
                for &pack_idx in packs.as_slice() {
                    let index = pack_idx as usize;
                    fixed = fixed || pref_slice.get(index).copied().flatten().is_some();
                    unknown = unknown || arg_slice.get(index).copied().flatten().is_none();
                }
                zipped_prefix = fixed && unknown;
                if zipped_prefix {
                    zipped_arguments.try_clone_from(&arguments)?;
                    zipped_prefixes.try_resize(head.parameter_count() as usize, None)?;
                    let z_args = zipped_arguments.as_mut_slice();
                    let z_prefs = zipped_prefixes.as_mut_slice();
                    for &pack_idx in packs.as_slice() {
                        let index = pack_idx as usize;
                        if let Some(prefix) = pref_slice.get(index).copied().flatten() {
                            if let Some(slot) = z_args.get_mut(index) {
                                *slot = None;
                            }
                            if let Some(slot) = z_prefs.get_mut(index) {
                                *slot = Some(prefix);
                            }
                        }
                    }
                }
            }
            let saved = self.substitution_context_.get();
            self.substitution_context_
                .set(Some(SubstitutionContext::Function(primary_ref)));
            let soft = SoftSubstitution::new(self);
            let substitution = Substitution {
                depth,
                arguments: arguments.as_slice(),
                elements: &[],
                bound_element: None,
            };
            let result = primary_templ.trailing_result.get()
                || crate::compat::cpp_try!(self.substitute(ty.element_type(), &substitution))
                    .is_some();
            if result {
                let opt_params = refs_as_opt_refs(ty_params);
                if !zipped_prefix {
                    self.substitute_list(opt_params, &substitution, &mut parameters)?;
                } else {
                    let last = opt_params.len() - 1;
                    self.substitute_list(&opt_params[..last], &substitution, &mut parameters)?;
                    let zipped = Substitution {
                        arguments: zipped_arguments.as_slice(),
                        ..substitution
                    };
                    self.substitute_list(&opt_params[last..], &zipped, &mut parameters)?;
                }
            }
            self.substitution_context_.set(saved);
            let Some(slice) = (!soft.failed() && result)
                .then(|| all_some_refs(parameters.as_slice()))
                .flatten()
            else {
                return Ok(None);
            };
            if !prefixes.is_empty() {
                for (dst, &pref) in arguments
                    .as_mut_slice()
                    .iter_mut()
                    .zip(prefixes.as_slice().iter())
                {
                    if pref.is_some() {
                        *dst = None;
                    }
                }
            }
            slice
        } else {
            depth = head
                .parameter_list()
                .first()
                .map_or(0, |p| u32::from(p.depth.get()));
            let ty = req(primary_ref.base.r#type.get()).canonical_type();
            let ty_params = ty.param_list();
            if ty_params.len() > 4 {
                for &param in ty_params {
                    crate::compat::cpp_try!(parameters.push(Some(param)));
                }
            }
            ty_params
        };
        let (non_trailing, trailing_pack) = match param_slice.split_last() {
            Some((&last, rest)) if last.kind == TypeKind::Expansion => (rest, Some(last)),
            _ => (param_slice, None),
        };
        let calls_len = match calls {
            DeductionCalls::Nodes(nodes) => nodes.len(),
            DeductionCalls::SingleValue { .. } => 1,
        };
        let class_parameters = primary_templ.class_deduction_parameters.get();
        let Some(fixed) = crate::compat::cpp_try!(self.deduce_fixed_arguments(
            non_trailing,
            calls,
            calls_len,
            class_parameters,
            depth,
            &mut arguments
        )) else {
            return Ok(None);
        };
        if let Some(pack) = trailing_pack
            && calls_len > fixed as usize
            && !self.deduce_call_pack(
                req(pack.element_type()).canonical_type(),
                calls,
                fixed,
                depth,
                &mut arguments,
                zipped_prefix.then_some(&zipped_prefixes),
            )?
        {
            return Ok(None);
        }
        if !prefixes.is_empty() {
            for (slot, &prefix_opt) in arguments
                .as_mut_slice()
                .iter_mut()
                .zip(prefixes.as_slice().iter())
            {
                if prefix_opt.is_none() {
                    continue;
                }
                let mut elements = TypeList::new();
                crate::compat::cpp_try!(Self::flattened_arguments(&[prefix_opt], &mut elements));
                if let Some(arg) = *slot {
                    crate::compat::cpp_try!(Self::flattened_arguments(&[Some(arg)], &mut elements));
                }
                let elems = req(all_some_refs(elements.as_slice()));
                *slot = Some(crate::compat::cpp_try!(self.types_.pack(elems)));
            }
        }
        self.deduced_specialization(primary, &mut arguments, Some(calls))
    }

    fn deduce_fixed_arguments(
        &self,
        non_trailing: &[&'a Type],
        calls: DeductionCalls<'_, 'a>,
        calls_len: usize,
        class_parameters: u32,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<Option<u32>, AnalyzerFailure> {
        let mut fixed = 0u32;
        for &param in non_trailing {
            let p = param.canonical_type();
            if p.kind == TypeKind::Expansion {
                continue;
            }
            let argument = fixed;
            fixed = fixed.wrapping_add(1);
            if argument as usize >= calls_len {
                continue;
            }
            let pattern = self
                .aliased_type(if p.is_reference() {
                    req(p.element_type())
                } else {
                    p
                })?
                .canonical_type();
            if !self.dependent_type(pattern) || !Deducible(pattern, depth, 0) {
                continue;
            }
            let (arg_type, arg_category) = match calls {
                DeductionCalls::Nodes(nodes) => {
                    let call = req(nodes[argument as usize]);
                    if call.kind == ExprKind::BracedInit {
                        if !crate::compat::cpp_try!(self.deduce_list_elements(
                            p,
                            call.cast::<BracedInitList>(),
                            depth,
                            arguments,
                        )) {
                            return Ok(None);
                        }
                        continue;
                    }
                    let facts = call.get().facts.get();
                    if Self::NonstaticMemberName(facts) {
                        return Ok(None);
                    }
                    let facts = req(facts);
                    if facts.flags() & kOverloadSet != 0 {
                        crate::compat::cpp_try!(self.deduce_overloaded(
                            p,
                            facts.functions(),
                            depth,
                            arguments,
                        ));
                        continue;
                    }
                    let Some(fact_type) = facts.r#type.get() else {
                        return Ok(None);
                    };
                    (fact_type, facts.category())
                }
                DeductionCalls::SingleValue { r#type, category } => (r#type, category),
            };
            let category = if class_parameters != 0
                && p.kind == TypeKind::RValueReference
                && p.element_type().is_some_and(|elem| {
                    elem.kind == TypeKind::TemplateParameter
                        && elem
                            .entity
                            .get_as::<TemplateParameterEntity>()
                            .is_some_and(|tp| u32::from(tp.index.get()) < class_parameters)
                }) {
                ValueCategory::PRValue
            } else {
                arg_category
            };
            if !self.deduce_argument(p, arg_type, category, depth, arguments)? {
                return Ok(None);
            }
        }

        Ok(Some(fixed))
    }

    #[inline(never)]
    pub(super) fn deduce_for_conversion(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        required: &'a Type,
        named: bool,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        let Some(head) = head_of(primary_ref) else {
            return Ok(None);
        };
        let mut p = primary_ref
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        if named {
            let mut arguments = crate::compat::cpp_try!(TypeList::try_with_len(
                head.parameter_count() as usize,
                None,
            ));
            let depth = head
                .parameter_list()
                .first()
                .map_or(0, |param| u32::from(param.depth.get()));
            return if crate::compat::cpp_try!(self.deduce_type(
                p,
                required,
                depth,
                &mut arguments,
                false,
            )) {
                self.deduced_specialization(primary, &mut arguments, None)
            } else {
                Ok(None)
            };
        }
        let binds = p.is_reference() && required.is_reference();
        if p.is_reference() {
            p = p.element_type().must();
        }
        let mut actual = if required.is_reference() {
            required.element_type().must()
        } else {
            required
        };
        if !binds {
            p = if p.kind == TypeKind::Array {
                crate::compat::cpp_try!(self.types_.pointer(p.element_type().must()))
            } else if p.kind == TypeKind::Function {
                crate::compat::cpp_try!(self.types_.pointer(p))
            } else {
                p.unqualified_type()
            };
            actual = actual.unqualified_type();
        }
        let depth = head
            .parameter_list()
            .first()
            .map_or(0, |param| u32::from(param.depth.get()));
        let mut arguments = crate::compat::cpp_try!(TypeList::try_with_len(
            head.parameter_count() as usize,
            None,
        ));
        let mut deduced =
            crate::compat::cpp_try!(self.deduce_type(p, actual, depth, &mut arguments, false));
        if !deduced && binds && (actual.cv & !p.cv) != 0 {
            for slot in arguments.as_mut_slice() {
                *slot = None;
            }
            let stripped = crate::compat::cpp_try!(self.without_cv(actual, actual.cv & !p.cv));
            deduced = crate::compat::cpp_try!(self.deduce_type(
                p,
                stripped,
                depth,
                &mut arguments,
                false,
            ));
        }
        if !deduced
            && (actual.unqualified_type().kind == TypeKind::Pointer
                || actual.unqualified_type().kind == TypeKind::MemberPointer)
        {
            for slot in arguments.as_mut_slice() {
                *slot = None;
            }
            let stripped =
                crate::compat::cpp_try!(self.without_level_cv(actual.unqualified_type()));
            deduced = crate::compat::cpp_try!(self.deduce_type(
                p,
                stripped,
                depth,
                &mut arguments,
                false,
            ));
        }
        if deduced {
            self.deduced_specialization(primary, &mut arguments, None)
        } else {
            Ok(None)
        }
    }

    fn implicit_sequence_single_value(
        &self,
        ty: &'a Type,
        category: ValueCategory,
        parameter: &'a Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if IsVoid(ty) {
            return Ok(false);
        }
        let operand = Operand {
            r#type: Some(ty),
            category,
            flags: 0,
        };
        if crate::compat::cpp_try!(self.conversions().implicit(&operand, parameter, false, out)) {
            return Ok(true);
        }
        if self.standard_only_.get() {
            return Ok(false);
        }
        let direct = self.direct_class_.get().is_some_and(|direct_class| {
            let direct_ty = req(direct_class.base.r#type.get());
            parameter.is_reference()
                && ptr::eq(req(parameter.element_type()).unqualified_type(), direct_ty)
        });
        let mut view = DraftVal::<'a, ExprFacts>::zeroed();
        view.set_link_ref(|f| &f.r#type, Some(ty));
        view.set_category(category);
        Ok(
            crate::compat::cpp_try!(self.user_conversion(view.as_view(), parameter, out, direct))
                || out.ambiguous,
        )
    }

    pub(super) fn fixed_call_arguments(
        &self,
        primary: &'a FunctionEntity,
        arguments: &TypeList<'a>,
        calls: DeductionCalls<'_, 'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = primary.base.r#type.get().must().canonical_type();
        let head = head_of(primary).must();
        let depth = head
            .parameter_list()
            .first()
            .map_or(0, |param| u32::from(param.depth.get()));
        let calls_len = match calls {
            DeductionCalls::Nodes(nodes) => nodes.len(),
            DeductionCalls::SingleValue { .. } => 1,
        };
        let mut argument = 0u32;
        for &parameter in ty.param_list() {
            if argument as usize >= calls_len {
                break;
            }
            if parameter.kind == TypeKind::Expansion {
                let mut packs = PackList::new();
                let mut bound = TypeList::new();
                crate::compat::cpp_try!(Self::unexpanded_packs(
                    parameter.element_type(),
                    depth,
                    &mut packs,
                    Some(&mut bound),
                    true,
                ));
                let mut length = Self::BoundLength(&bound);
                let arg_slice = arguments.as_slice();
                for &pack_idx in packs.as_slice() {
                    let Some(pack) = arg_slice.get(pack_idx as usize).copied().flatten() else {
                        return Ok(true);
                    };
                    if pack.kind != TypeKind::Pack {
                        return Ok(true);
                    }
                    if length >= 0 && length as u32 != pack.param_count() {
                        return Ok(false);
                    }
                    length = pack.param_count() as i32;
                }
                if length < 0 {
                    return Ok(true);
                }
                argument = argument.wrapping_add(length as u32);
                continue;
            }
            if !self.dependent_type(parameter) {
                let mut conversion = ConversionDraft::zeroed();
                let ok = match calls {
                    DeductionCalls::Nodes(nodes) => {
                        if let Some(call_child) = nodes.get(argument as usize) {
                            crate::compat::cpp_try!(self.implicit_sequence(
                                call_child.must(),
                                parameter,
                                &mut conversion,
                            ))
                        } else {
                            true
                        }
                    }
                    DeductionCalls::SingleValue { r#type, category } => {
                        if argument == 0 {
                            crate::compat::cpp_try!(self.implicit_sequence_single_value(
                                r#type,
                                category,
                                parameter,
                                &mut conversion,
                            ))
                        } else {
                            true
                        }
                    }
                };
                if !ok {
                    return Ok(false);
                }
            }
            argument = argument.wrapping_add(1);
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn substitute_throw_specification(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        let Some(primary) = function.primary.get() else {
            return Ok(());
        };
        let Some(thrown) = self.graph_.throw_specification_types(&primary.base) else {
            return Ok(());
        };
        if self
            .graph_
            .throw_specification_types(&function.base)
            .is_some()
        {
            return Ok(());
        }
        let Some(head) = head_of(primary) else {
            return Ok(());
        };
        let args_slice = function
            .templ
            .get()
            .map(|templ| refs_as_opt_refs(templ.argument_list()))
            .unwrap_or(&[]);
        let substitution = Self::substitution_of(head, args_slice);
        let mut list = TypeList::new();
        crate::compat::cpp_try!(self.substitute_list(
            refs_as_opt_refs(thrown),
            &substitution,
            &mut list,
        ));
        let slots: &'a mut [Option<&'a Type>] =
            crate::compat::cpp_try!(self.arena_.alloc_slice_fill(list.len(), None));
        for (slot, &entry) in slots.iter_mut().zip(list.as_slice().iter()) {
            let Some(ty) = entry else {
                return Ok(());
            };
            if ty.kind == TypeKind::Pack || ty.kind == TypeKind::Expansion {
                return Ok(());
            }
            *slot = Some(crate::compat::cpp_try!(Self::AdjustedThrowType(
                self.types_,
                ty
            )));
        }
        let types: &'a [&'a Type] = all_some_refs(&*slots).must();
        crate::compat::cpp_try!(
            self.graph_
                .set_throw_specification_types(&function.base, types)
        );
        Ok(())
    }

    #[inline(never)]
    pub(super) fn explicit_specializations(
        &self,
        component: &'a super::ast_names_h::NameComponent,
        mut functions: Option<ArenaNode<'a, FunctionList>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, FunctionList>>, AnalyzerFailure> {
        let mut arguments = TypeList::new();
        if !crate::compat::cpp_try!(self.template_arguments(
            component,
            scope,
            &mut arguments,
            Self::SoleTemplateHead(functions.map(ArenaNode::as_ref)),
            None,
        )) {
            return Ok(None);
        }
        let mut head: Option<ArenaNode<'a, FunctionList>> = None;
        let mut tail: Option<ArenaNode<'a, FunctionList>> = None;
        while let Some(node) = functions {
            let primary_node = node
                .get_same_link(|n| &n.binding)
                .must()
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            let primary = primary_node.as_ref();
            let Some(primary_head) = head_of(primary) else {
                functions = node.get_same_link(|n| &n.next);
                continue;
            };
            if !primary.templated.get() {
                functions = node.get_same_link(|n| &n.next);
                continue;
            }
            let mut converted = TypeList::new();
            if !crate::compat::cpp_try!(self.match_template_arguments(
                primary_head,
                arguments.as_slice(),
                &mut converted,
                false,
                component.location,
                true,
            )) {
                functions = node.get_same_link(|n| &n.next);
                continue;
            }
            let mut complete = crate::compat::cpp_try!(TypeList::try_with_len(
                primary_head.parameter_count() as usize,
                None,
            ));
            for (dst, &src) in complete
                .as_mut_slice()
                .iter_mut()
                .zip(converted.as_slice().iter())
            {
                *dst = src;
            }
            let mut partial = false;
            let mut packs = false;
            for (i, (&entry, &param)) in complete
                .as_slice()
                .iter()
                .zip(primary_head.parameter_list().iter())
                .enumerate()
            {
                if partial {
                    break;
                }
                partial = entry.is_none() && !param.pack.get() && !has_default(primary_head, i);
                packs = packs || (entry.is_none() && param.pack.get());
            }
            let function_node: ArenaNode<'a, FunctionEntity> = if partial {
                primary_node
            } else {
                let Some(specialized) = crate::compat::cpp_try!(self.deduced_specialization(
                    primary_node,
                    &mut complete,
                    None,
                )) else {
                    functions = node.get_same_link(|n| &n.next);
                    continue;
                };
                specialized
            };
            let ty = if partial || packs {
                let conv_refs = all_some_refs(converted.as_slice()).must();
                Some(crate::compat::cpp_try!(self.types_.pack(conv_refs)))
            } else {
                function_node.as_ref().base.r#type.get()
            };
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Function,
                primary.base.name.borrow(),
                Some(function_node.upcast()),
                ty,
            ));
            Binding::set_hidden(binding.as_ref(), true);
            let item = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
                crate::compat::arena_link::SameArenaLink::null(),
                crate::compat::arena_link::SameArenaLink::null(),
            )));
            item.set_same_link(|n| &n.binding, Some(binding));
            if let Some(prev) = tail {
                prev.set_same_link(|n| &n.next, Some(item));
            } else {
                head = Some(item);
            }
            tail = Some(item);
            functions = node.get_same_link(|n| &n.next);
        }
        if head.is_none() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                component.location,
                super::analyzer_h::Message::new(
                    c"no function template matches the template arguments"
                ),
                false,
            ));
        }
        Ok(head)
    }
}

#[path = "function_templates/template_ordering.rs"]
mod template_ordering;
