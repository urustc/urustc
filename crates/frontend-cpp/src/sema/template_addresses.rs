//! Translation of dev/src/sema/template_addresses.cpp.
//! Safe borrowed graph identities retain source lifetimes and demand order.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_expressions_h::{Expr, ExprKind, ParenExpr, UnaryExpr};
use super::constant_values_h::{
    ConstEntityRef, ConstValue, ConstValueDraft, ErasedReferent, NullMemberPointer, RootKind,
    SetErasedReferent, ValueKind, kInvalidView, kPastEnd,
};
use super::conversions_h::IsVoid;
use super::entity_records_h::{Entity, EntityKind, EnumeratorEntity, VariableEntity};
use super::expression_facts_h::ExprFacts;
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{Type, TypeKind};
use super::small_list_h::SmallList;
use super::subobject_address_h::{
    SubobjectAddress, SubobjectAddressKey, SubobjectNameStepDraft, SubobjectOf, UnionSelection,
};
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use std::ptr;

fn WithoutParentheses<'e>(mut expr: Node<'e, Expr>) -> Node<'e, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn LinkedEntity(entity: GraphRef<'_, Entity>) -> bool {
    use super::semantic_graph_h::ScopeKind;
    if let Some(function) = entity.downcast::<FunctionEntity>() {
        let function = function.get();
        return !function.member.get() || function.is_static.get();
    }
    let variable = entity.downcast::<VariableEntity>().must().get();
    if variable.member.get() || variable.is_thread_local().get() {
        return false;
    }
    let Some(owner) = variable.base.owner.get() else {
        return false;
    };
    owner.kind == ScopeKind::Namespace || owner.kind == ScopeKind::Class || variable.is_extern.get()
}

fn LocalStaticAddress(entity: GraphRef<'_, Entity>) -> bool {
    let Some(variable) = entity.downcast::<VariableEntity>() else {
        return false;
    };
    let variable = variable.get();
    variable.is_static.get()
        && !variable.member.get()
        && !variable.is_thread_local().get()
        && !variable.is_predefined_name()
}

fn NamedAddressConstant<'a>(value: &ConstValueDraft<'a>) -> Option<GraphRef<'a, Entity>> {
    if value.kind != ValueKind::Pointer
        || (value.root != RootKind::Variable && value.root != RootKind::Function)
        || value.address_offset() != 0
        || value.flags & (kPastEnd | kInvalidView) != 0
    {
        return None;
    }
    let entity = value.address_entity().as_entity()?;
    if !LinkedEntity(entity) {
        return None;
    }
    if value.root == RootKind::Function {
        return Some(entity);
    }
    let object = entity.get().r#type.get().must().unqualified_type();
    let pointee = value
        .r#type()
        .must()
        .element_type()
        .must()
        .unqualified_type();
    if ptr::eq(pointee, object)
        || (object.kind == TypeKind::Array
            && ptr::eq(pointee, object.element_type().must().unqualified_type()))
    {
        Some(entity)
    } else {
        None
    }
}

fn DescribeSubobject<'a>(
    analyzer: &Analyzer<'a>,
    (ty, address): (&'a Type, &SubobjectAddressKey<'a>),
    start: i64,
    variants: &[&'a UnionSelection],
    remaining: usize,
    out: &mut SmallList<SubobjectNameStepDraft<'a>, 4>,
    depth: u32,
) -> Result<bool, AnalyzerFailure> {
    if depth > 128 || start > address.offset {
        return Ok(false);
    }
    if start == address.offset
        && address
            .referent
            .is_some_and(|referent| ptr::eq(ty.unqualified_type(), referent))
        && remaining == 0
    {
        return Ok(true);
    }
    let (mut size, mut alignment) = (0, 0);
    if !analyzer.object_layout(ty, &mut size, &mut alignment)?
        || (address.offset.wrapping_sub(start) as u64 >= size && start != address.offset)
    {
        return Ok(false);
    }
    let prefix = out.len();
    let empty_step = SubobjectNameStepDraft {
        member: None,
        index: 0,
    };
    if ty.kind == TypeKind::Array {
        let element = ty.element_type().must();
        let mut stride = 0;
        if !analyzer.object_layout(element, &mut stride, &mut alignment)? || stride == 0 {
            return Ok(false);
        }
        let index = address.offset.wrapping_sub(start) as u64 / stride;
        if index >= ty.bound {
            return Ok(false);
        }
        out.push(SubobjectNameStepDraft {
            member: None,
            index,
        })?;
        if DescribeSubobject(
            analyzer,
            (element, address),
            start.wrapping_add(index.wrapping_mul(stride) as i64),
            variants,
            remaining,
            out,
            depth + 1,
        )? {
            return Ok(true);
        }
        out.try_resize(prefix, empty_step)?;
        return Ok(false);
    }
    let Some(cls) = ty.unqualified_type().class_entity() else {
        return Ok(false);
    };
    let mut base = cls.bases.get();
    while let Some(current) = base {
        if DescribeSubobject(
            analyzer,
            (current.entity().r#type.get().must(), address),
            start.wrapping_add(current.offset.get() as i64),
            variants,
            remaining,
            out,
            depth + 1,
        )? {
            return Ok(true);
        }
        base = current.next.get();
    }
    let is_union = cls.key.get() == TokenKind::KW_UNION;
    let selected = if remaining != 0 {
        Some(variants[remaining - 1])
    } else {
        None
    };
    if is_union
        && selected.is_none_or(|selected| {
            selected.offset != start
                || selected
                    .member
                    .get()
                    .must()
                    .variable
                    .get()
                    .must()
                    .owner
                    .get()
                    .must()
                    .entity
                    .ptr()
                    .cast_const()
                    != ptr::from_ref(cls).cast()
        })
    {
        return Ok(false);
    }
    let mut member = if is_union {
        selected.must().member.get()
    } else {
        cls.members.get()
    };
    while let Some(current) = member {
        if !current.bit_field.get() {
            let variable = current.variable.get().must();
            let member_type = variable.r#type.get().must();
            if !member_type.is_reference() {
                if !variable.name.get().is_null() {
                    out.push(SubobjectNameStepDraft {
                        member: Some(current),
                        index: 0,
                    })?;
                }
                let offset = start.wrapping_add((current.offset.get() / 8) as i64);
                if DescribeSubobject(
                    analyzer,
                    (member_type, address),
                    offset,
                    variants,
                    remaining - usize::from(is_union),
                    out,
                    depth + 1,
                )? {
                    return Ok(true);
                }
                out.try_resize(prefix, empty_step)?;
            }
        }
        member = if is_union { None } else { current.next.get() };
    }
    Ok(false)
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn structural_address(
        &self,
        value: &'a ConstValue,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let draft = value.to_draft();
        let ty: &'a Type = draft.r#type().must().unqualified_type().canonical_type();
        if draft.kind == ValueKind::MemberPointer {
            if draft.address_offset() != 0 {
                return Ok(None);
            }
            let member = draft.address_entity().as_entity();
            return Ok(Some(self.types_.address(ty, member)?));
        }
        if draft.root == RootKind::Null {
            return Ok(Some(self.types_.address(ty, None)?));
        }
        self.constant_template_address(&draft)
    }

    fn constant_template_address(
        &self,
        value: &ConstValueDraft<'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if value.kind != ValueKind::Pointer
            || value.flags & kInvalidView != 0
            || (value.root != RootKind::Variable && value.root != RootKind::Function)
        {
            return Ok(None);
        }
        let Some(entity_ref) = value.address_entity().as_entity() else {
            return Ok(None);
        };
        let ty: &'a Type = value.r#type().must().unqualified_type().canonical_type();
        if value.root == RootKind::Function {
            let function = entity_ref.downcast::<FunctionEntity>().must().get();
            if !LinkedEntity(entity_ref) || function.is_consteval().get() {
                return Ok(None);
            }
            self.note_argument_demand(entity_ref)?;
            return Ok(Some(self.types_.address(ty, Some(entity_ref))?));
        }
        let variable_ref = entity_ref.downcast::<VariableEntity>().must();
        let variable = variable_ref.get();
        if variable.is_predefined_name()
            || (!LinkedEntity(entity_ref) && !LocalStaticAddress(entity_ref))
        {
            return Ok(None);
        }
        if !variable.templ.is_null() {
            self.demand_variable(variable_ref)?;
        }
        self.note_argument_demand(entity_ref)?;
        let mut referent = Some(ty.element_type().must().unqualified_type());
        let erased = referent.is_some_and(IsVoid);
        if erased {
            referent = ErasedReferent(value);
            if referent.is_none() {
                return Ok(None);
            }
        }
        let address = SubobjectAddressKey {
            referent,
            variant: value.high_variant(),
            offset: value.address_offset(),
            one_past: value.flags & kPastEnd != 0,
            storage: Some(entity_ref.get().r#type.get().must().unqualified_type()),
        };
        if !erased && address.whole_object() {
            return Ok(Some(self.types_.address(ty, Some(entity_ref))?));
        }
        self.subobject_template_address(ty, entity_ref, address)
    }

    fn subobject_template_address(
        &self,
        ty: &'a Type,
        root: GraphRef<'a, Entity>,
        address: SubobjectAddressKey<'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let argument = self.types_.subobject_address(ty, root, &address)?;
        let description = SubobjectOf(argument).must();
        if !description.is_undescribed() {
            return Ok(Some(argument));
        }
        let mut variants = SmallList::<&'a UnionSelection, 4>::new();
        let mut variant = address.variant;
        while let Some(v) = variant {
            variants.push(v)?;
            variant = v.outer.get();
        }
        let mut element = address;
        if address.one_past {
            let (mut size, mut alignment) = (0, 0);
            if self.object_layout(address.referent.must(), &mut size, &mut alignment)? {
                element.offset = element.offset.wrapping_sub(size as i64);
            }
        }
        let mut path = SmallList::<SubobjectNameStepDraft<'a>, 4>::new();
        if DescribeSubobject(
            self,
            (address.storage.must(), &element),
            0,
            variants.as_slice(),
            variants.len(),
            &mut path,
            0,
        )? {
            SubobjectAddress::set_described_path_in(self.arena_, description, path.as_slice())?;
        } else {
            description.set_unnamed();
        }
        Ok(Some(argument))
    }

    pub(super) fn note_argument_demand(
        &self,
        entity: GraphRef<'a, Entity>,
    ) -> Result<(), crate::compat::BadAlloc> {
        use super::analyzer_h::ArgumentDemand;
        use super::analyzer_keys_h::EntityPair;
        let Some(function) = entity.downcast::<FunctionEntity>() else {
            return Ok(());
        };
        if self.unevaluated_.get() != 0 || self.template_depth_.get() != 0 {
            return Ok(());
        }
        let function = function.get();
        let context = self.body_field(|body| &body.function).flatten();
        let context_ptr = context.map_or(ptr::null(), ptr::from_ref);
        let key = EntityPair {
            first: context_ptr.cast(),
            second: ptr::from_ref(function).cast(),
        };
        if self.argument_demanded_.contains(&key) {
            return Ok(());
        }
        crate::compat::cpp_try!(self.argument_demanded_.insert(&key, &true));
        let head = self.argument_demand_head(context);
        crate::compat::cpp_try!(self.argument_demands_.push(ArgumentDemand {
            function,
            previous: head,
        }));
        let index = self.argument_demands_.len() as u32;
        if context.is_none() {
            self.top_argument_demand_head_.set(index);
        } else {
            crate::compat::cpp_try!(self.argument_demand_heads_.set(context_ptr.cast(), index));
        }
        Ok(())
    }

    pub(super) fn argument_demand_head(&self, context: Option<&FunctionEntity>) -> u32 {
        let Some(context) = context else {
            return self.top_argument_demand_head_.get();
        };
        let head = self
            .argument_demand_heads_
            .find(ptr::from_ref(context).cast());
        if head == super::pointer_map_h::PointerMap::kMissing {
            0
        } else {
            head
        }
    }

    #[inline(never)]
    pub(super) fn converted_address(
        &self,
        target: &'a Type,
        argument: &'a Type,
        fatal: bool,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::conversions_h::ConversionRules;
        let goal = target.canonical_type();
        let source = argument.element_type();
        let entity = argument.entity.handle();
        let mut failure: Option<Message> = None;
        if entity
            .and_then(GraphRef::downcast::<FunctionEntity>)
            .is_some_and(|function| function.get().is_consteval().get())
        {
            failure = Some(Message::new(
                c"an immediate function address is not a constant template argument",
            ));
        } else if !AddressArgument(argument) {
            failure = Some(Message::new(
                c"an integral template argument given for a pointer or reference parameter",
            ));
        } else if !AddressParameterType(goal) {
            failure = Some(Message::new(
                c"a pointer or reference template argument given for an integral or enumeration parameter",
            ));
        } else if IsNullptrType(goal) {
            let written = source.must();
            if entity.is_some() || !IsNullptrType(written) {
                failure = Some(Message::new(
                    c"a std::nullptr_t template parameter's argument is not nullptr",
                ));
            }
        } else if goal.kind == TypeKind::MemberPointer {
            let written = source.must();
            let convertible = ptr::eq(written, goal)
                || (written.kind == TypeKind::MemberPointer
                    && if goal.element_type().must().kind == TypeKind::Function {
                        written.owner.ptr() == goal.owner.ptr()
                            && self.conversions().function_conversion(
                                written.element_type().must(),
                                goal.element_type().must(),
                            )?
                    } else {
                        ConversionRules::<AnalyzerFailure>::qualification_convertible(written, goal)
                    });
            if !(entity.is_none() && IsNullptrType(written)) && !convertible {
                failure = Some(Message::new(
                    c"a template argument does not convert to its pointer to member parameter's type",
                ));
            }
        } else if goal.kind == TypeKind::LValueReference {
            let written = source.must();
            let referred = goal.element_type().must();
            if entity.is_none() || !written.is_reference() {
                failure = Some(Message::new(
                    c"a reference template parameter's argument names no object or function",
                ));
            } else {
                let from = written.element_type().must();
                if !ptr::eq(from.unqualified_type(), referred.unqualified_type())
                    || from.cv & !referred.cv != 0
                {
                    failure = Some(Message::new(
                        c"a reference template parameter's argument of another type",
                    ));
                }
            }
        } else if entity.is_none() {
            let written = source.must();
            if !IsNullptrType(written)
                && !ptr::eq(written, goal)
                && !(written.kind == TypeKind::Pointer
                    && (ConversionRules::<AnalyzerFailure>::qualification_convertible(
                        written, goal,
                    ) || self.conversions().function_conversion(
                        written.element_type().must(),
                        goal.element_type().must(),
                    )?))
            {
                failure = Some(Message::new(
                    c"a null pointer template argument of another pointer type",
                ));
            }
        } else {
            let written = source.must();
            let mut pointer: Option<&'a Type> = Some(written);
            if written.is_reference() {
                let referred = written.element_type().must();
                pointer = if referred.kind == TypeKind::Array {
                    Some(crate::compat::cpp_try!(
                        self.types_.pointer(referred.element_type().must())
                    ))
                } else if referred.kind == TypeKind::Function {
                    Some(crate::compat::cpp_try!(self.types_.pointer(referred)))
                } else {
                    None
                };
            }
            if let Some(pointer) = pointer {
                let goal_element = goal.element_type().must();
                if !ptr::eq(pointer.canonical_type(), goal)
                    && if goal_element.kind == TypeKind::Function {
                        !self
                            .conversions()
                            .function_conversion(pointer.element_type().must(), goal_element)?
                    } else {
                        !ConversionRules::<AnalyzerFailure>::qualification_convertible(
                            pointer.canonical_type(),
                            goal,
                        )
                    }
                {
                    failure = Some(Message::new(
                        c"a template argument does not convert to its pointer parameter's type",
                    ));
                }
            } else {
                failure = Some(Message::new(
                    c"a pointer template parameter's argument is an object without `&`",
                ));
            }
        }
        if let Some(failure) = failure {
            if fatal {
                return Err(Self::error(self, location, failure));
            }
            return Ok(None);
        }
        let written = source.must();
        if self.cxx20_.get()
            && goal.kind == TypeKind::Pointer
            && written.is_reference()
            && let Some(referred) = written.element_type()
            && referred.kind == TypeKind::Array
        {
            let entity = entity.must();
            let array = SubobjectOf(argument);
            return self.subobject_template_address(
                goal,
                entity,
                SubobjectAddressKey {
                    referent: Some(referred.element_type().must().unqualified_type()),
                    variant: array.and_then(|array| array.variant.get()),
                    offset: array.map_or(0, |array| array.offset),
                    one_past: false,
                    storage: Some(entity.get().r#type.get().must().unqualified_type()),
                },
            );
        }
        if written.kind != TypeKind::MemberPointer
            && let Some(subobject) = SubobjectOf(argument)
        {
            return Ok(Some(self.types_.subobject_address_from_type(
                goal,
                argument,
                &subobject.key(),
            )?));
        }
        Ok(Some(crate::compat::cpp_try!(
            self.types_.address_from_type(goal, argument)
        )))
    }

    pub(super) fn NamesLinkedObject(expr: Option<Node<'_, Expr>>) -> bool {
        let Some(expr) = expr else {
            return false;
        };
        let named = WithoutParentheses(expr);
        let entity = if named.kind == ExprKind::Id {
            named
                .get()
                .facts
                .get()
                .and_then(|facts| facts.entity.handle())
        } else {
            None
        };
        let Some(entity) = entity else {
            return false;
        };
        if entity.kind() != EntityKind::Variable
            || entity.get().r#type.get().must().is_reference()
            || !LinkedEntity(entity)
        {
            return false;
        }
        let r#type = entity.get().r#type.get().must().unqualified_type();
        super::integral_arithmetic_cpp::IsIntegralType(r#type)
            || r#type.kind == TypeKind::Enum
            || r#type.kind == TypeKind::Class
    }
}

fn IsNullptrType(r#type: &Type) -> bool {
    r#type.kind == TypeKind::Fundamental && r#type.fundamental == FundamentalType::NullptrT
}

pub fn AddressParameterType(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Pointer
        || r#type.kind == TypeKind::LValueReference
        || r#type.kind == TypeKind::MemberPointer
        || IsNullptrType(r#type)
}

pub fn AddressArgument(argument: &Type) -> bool {
    argument.kind == TypeKind::Value && argument.element_type().is_some_and(AddressParameterType)
}

pub fn ArgumentPointer<'a>(argument: &'a Type) -> ConstValueDraft<'a> {
    let mut value = ConstValueDraft::zero();
    value.kind = ValueKind::Pointer;
    let element = argument.element_type().must();
    value.set_type(Some(element));
    let entity = argument.entity.handle();
    if element.kind == TypeKind::MemberPointer {
        value = NullMemberPointer(Some(element));
        if let Some(entity) = entity {
            value.set_address_entity(ConstEntityRef::Entity(entity));
        }
        return value;
    }
    value.root = match entity {
        None => RootKind::Null,
        Some(entity) if entity.kind() == EntityKind::Function => RootKind::Function,
        Some(_) => RootKind::Variable,
    };
    if let Some(entity) = entity {
        value.set_address_entity(ConstEntityRef::Entity(entity));
    }
    if let Some(subobject) = SubobjectOf(argument) {
        value.set_address_offset(subobject.offset);
        value.set_high_variant(subobject.variant.get());
        if element.kind == TypeKind::Pointer && IsVoid(element.element_type().must()) {
            SetErasedReferent(&mut value, subobject.referent.get());
        }
        if subobject.one_past {
            value.flags |= kPastEnd;
        }
    }
    value
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn address_argument(
        &self,
        expr: Node<'a, Expr>,
        target: Option<&'a Type>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::expression_facts_h::{kOperatorCall, kOverloadSet};
        let published = expr.get().facts.get().must();
        if published.flags() & kOverloadSet != 0 {
            let function = if let Some(target) = target {
                crate::compat::cpp_try!(self.select_overloaded(
                    published,
                    target,
                    expr.location,
                    false,
                ))
            } else {
                None
            };
            let Some(function) = function else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"no overloaded function matches the template parameter's type"),
                    false,
                ));
                return Ok(None);
            };
            crate::compat::cpp_try!(self.resolve_overloaded(expr, function));
        }
        let e = WithoutParentheses(expr);
        let address_of = e.downcast::<UnaryExpr>().filter(|unary| {
            unary.op == TokenKind::OP_AMP && e.get().facts.get().must().flags() & kOperatorCall == 0
        });
        let named = if let Some(unary) = address_of {
            WithoutParentheses(unary.get().operand.get().must())
        } else {
            e
        };
        let address = address_of.is_some();
        let mut entity = if named.kind == ExprKind::Id {
            named
                .get()
                .facts
                .get()
                .and_then(|facts| facts.entity.handle())
        } else {
            None
        };
        if entity
            .and_then(GraphRef::downcast::<FunctionEntity>)
            .is_some_and(|function| function.get().is_consteval().get())
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(c"an immediate function address is not a constant template argument"),
                false,
            ));
            return Ok(None);
        }
        if !address
            && let Some(enumerator) = entity.and_then(GraphRef::downcast::<EnumeratorEntity>)
            && let Some(argument) = enumerator.get().argument.get()
        {
            return Ok(Some(argument));
        }
        let named_type = if entity.is_some_and(|entity| entity.kind() == EntityKind::Variable) {
            Some(
                named
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type(),
            )
        } else {
            None
        };
        if !address
            && let Some(named_type) = named_type
            && (named_type.kind == TypeKind::Pointer
                || IsNullptrType(named_type)
                || named_type.kind == TypeKind::MemberPointer)
            && target.is_none_or(|target| !target.is_reference())
        {
            entity = None;
        }
        if self.cxx20_.get()
            && let Some(variable) = entity.and_then(GraphRef::downcast::<VariableEntity>)
        {
            let variable = variable.get();
            if variable.base.r#type.get().must().is_reference()
                || variable.member.get()
                || variable.is_predefined_name()
            {
                entity = None;
            }
        }
        if address
            && e.get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .is_some_and(|ty| ty.unqualified_type().kind == TypeKind::MemberPointer)
        {
            let Some(member) = entity.filter(|entity| {
                matches!(entity.kind(), EntityKind::Variable | EntityKind::Function)
            }) else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    e.location,
                    Message::new(c"a pointer to member template argument designates no member"),
                    false,
                ));
                return Ok(None);
            };
            crate::compat::cpp_try!(self.note_argument_demand(member));
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.address(
                    e.get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .unqualified_type()
                        .canonical_type(),
                    Some(member),
                )
            )));
        }
        if let Some(owner) = entity
            && matches!(owner.kind(), EntityKind::Variable | EntityKind::Function)
        {
            let mut failure: Option<Message> = None;
            if !(LinkedEntity(owner) || (self.cxx20_.get() && LocalStaticAddress(owner))) {
                failure = Some(Message::new(
                    c"a template argument designates no object of static storage duration with linkage",
                ));
            } else if !address && owner.get().r#type.get().must().is_reference() {
                failure = Some(Message::new(
                    c"a reference named as a template argument (14.3.2p1 names an object)",
                ));
            }
            if let Some(failure) = failure {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    named.location,
                    failure,
                    false,
                ));
                return Ok(None);
            }
            let variable = owner.downcast::<VariableEntity>();
            let readable = !address
                && target.is_none()
                && variable.is_some_and(|variable| {
                    let ty = variable.get().base.r#type.get().must().unqualified_type();
                    super::integral_arithmetic_h::IsIntegralType(ty) || ty.kind == TypeKind::Enum
                });
            if !readable
                && let Some(variable) = variable
                && !variable.get().templ.is_null()
            {
                crate::compat::cpp_try!(self.demand_variable(variable));
            }
            crate::compat::cpp_try!(self.note_argument_demand(owner));
            if address {
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.address(
                        e.get()
                            .facts
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must()
                            .unqualified_type()
                            .canonical_type(),
                        Some(owner),
                    )
                )));
            }
            let reference = crate::compat::cpp_try!(
                self.types_
                    .reference(named.get().facts.get().must().r#type.get().must(), false,)
            );
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.address(reference.canonical_type(), Some(owner))
            )));
        }
        if address && !self.cxx20_.get() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                e.location,
                Message::new(
                    c"a template argument's address of something that is no named object or function"
                ),
                false,
            ));
            return Ok(None);
        }
        self.evaluate_address_argument(expr, target, published)
    }

    fn evaluate_address_argument(
        &self,
        expr: Node<'a, Expr>,
        target: Option<&'a Type>,
        published: &'a ExprFacts,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::{
            constant_interpreter_h::ConstantInterpreter, expression_facts_h::ValueCategory,
        };
        let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
        let mut value = ConstValueDraft::zero();
        let reference = self.cxx20_.get()
            && target.is_some_and(Type::is_reference)
            && published.category() == ValueCategory::LValue;
        if !(if reference {
            interpreter.evaluate_designation(expr, &mut value)?
        } else {
            interpreter.evaluate(expr, false, &mut value)?
        }) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                if interpreter.failure().is_some() {
                    interpreter.failure_location()
                } else {
                    expr.location
                },
                interpreter.failure().unwrap_or_else(|| {
                    Message::new(c"a template argument that is not a constant expression")
                }),
                false,
            ));
            return Ok(None);
        }
        if value.kind == ValueKind::Integer {
            let value_type: &'a Type = value.r#type().must().unqualified_type();
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.value(value_type, value.bits())
            )));
        }
        if value.kind == ValueKind::Pointer && value.root == RootKind::Null {
            let value_type: &'a Type = value.r#type().must().unqualified_type().canonical_type();
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.address(value_type, None)
            )));
        }
        if value.kind == ValueKind::MemberPointer && value.address_entity().is_none() {
            let value_type: &'a Type = value.r#type().must().unqualified_type().canonical_type();
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.address(value_type, None)
            )));
        }
        if self.cxx20_.get() {
            if let Some(designated) = self.constant_template_address(&value)? {
                return Ok(Some(designated));
            }
        } else {
            let designated = if self.cxx17_.get() {
                NamedAddressConstant(&value)
            } else {
                None
            };
            if let Some(designated) = designated {
                if let Some(variable) = designated.downcast::<VariableEntity>()
                    && !variable.get().templ.is_null()
                {
                    self.demand_variable(variable)?;
                }
                self.note_argument_demand(designated)?;
                let value_type: &'a Type =
                    value.r#type().must().unqualified_type().canonical_type();
                return Ok(Some(self.types_.address(value_type, Some(designated))?));
            }
        }
        if self.cxx17_.get()
            && value.kind == ValueKind::MemberPointer
            && value.address_offset() == 0
        {
            let member = value.address_entity().as_entity();
            if let Some(member) = member {
                crate::compat::cpp_try!(self.note_argument_demand(member));
            }
            let value_type: &'a Type = value.r#type().must().unqualified_type().canonical_type();
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.address(value_type, member)
            )));
        }
        crate::compat::cpp_try!(Self::substitution_error(
            self,
            expr.location,
            Message::new(c"a template argument that designates no named object or function"),
            false,
        ));
        Ok(None)
    }

    fn enumerator_entity_handle(&self, constant: &'a EnumeratorEntity) -> GraphRef<'a, Entity> {
        let scope = constant.base.owner.get().must();
        if let Some(last) = scope.last_binding.get()
            && let Some(entity) = last.entity.handle()
            && ptr::eq(entity.as_ptr().cast::<EnumeratorEntity>(), constant)
        {
            return entity;
        }
        if let Some(name) = constant.base.name.borrow()
            && let Some(entry) = self.names_.find(scope, name)
            && let Some(binding) = entry.value
            && let Some(entity) = binding.as_ref().entity.handle()
            && ptr::eq(entity.as_ptr().cast::<EnumeratorEntity>(), constant)
        {
            return entity;
        }
        let mut next = scope.bindings.get();
        while let Some(binding) = next {
            if let Some(entity) = binding.entity.handle()
                && ptr::eq(entity.as_ptr().cast::<EnumeratorEntity>(), constant)
            {
                return entity;
            }
            next = binding.next.get();
        }
        unreachable!("argument enumerator is always declared in its owner scope")
    }

    #[inline(never)]
    pub(super) fn argument_name(
        &self,
        expr: Node<'a, Expr>,
        constant: &'a EnumeratorEntity,
    ) -> Result<ArenaNode<'a, ExprFacts>, AnalyzerFailure> {
        use super::expression_facts_h::{ValueCategory, kFolded, kImmediateValue};
        let argument = constant.argument.get().must();
        let ty = argument.element_type().must();
        if !ty.is_reference() {
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr,
                Some(ty),
                ValueCategory::PRValue
            ));
            let constant_handle = self.enumerator_entity_handle(constant);
            facts.set_link_graph(|f| &f.entity, Some(constant_handle));
            if argument.entity.is_null() {
                facts.as_ref().or_flags(kFolded);
            }
            return Ok(facts);
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr,
            ty.element_type(),
            ValueCategory::LValue,
        ));
        if SubobjectOf(argument).is_some() {
            let value = self.arena_.alloc_erased(ArgumentPointer(argument))?;
            let constant_handle = self.enumerator_entity_handle(constant);
            facts.set_link_graph(|f| &f.entity, Some(constant_handle));
            facts.as_ref().or_flags(kImmediateValue);
            facts.set_tagged_p7(|f| &f.data, Some(value.as_ref()));
            return Ok(facts);
        }
        let designated = argument.entity.handle();
        facts.set_link_graph(|f| &f.entity, designated);
        if let Some(function) = self
            .types_
            .entity_node(argument)
            .and_then(ArenaNode::downcast::<FunctionEntity>)
            && !self.callee_name_.get()
        {
            crate::compat::cpp_try!(self.odr_use_node(function, false, None));
        }
        Ok(facts)
    }
}
