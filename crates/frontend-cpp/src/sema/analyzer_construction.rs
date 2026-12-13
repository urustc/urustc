#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_construction.cpp.
//! Original constructor/destructor plans and allocation-expression consumers.

use super::aggregates_h::{
    InitializesSubaggregate, IsAggregateClass, IsSubaggregate, ListUnionMemberRef,
    UnionListMemberRef,
};
use super::analysis_records_h::{BodyContext, Candidate, Resolution};
use super::analyzer_h::{
    Analyzer, AnalyzerFailure, DeclaratorUse, InheritedSpecialization, Message,
};
use super::analyzer_keys_h::EntityPair;
use super::ast_declarations_h::{CtorInitializer, MemInitializer};
use super::ast_expressions_h::{
    BracedInitList, DeleteExpr, Expr, ExprKind, FunctionalCastExpr, IdExpr, LiteralExpr, NewExpr,
    ParenExpr,
};
use super::ast_names_h::{Name, NameComponentKind};
use super::ast_types_h::{
    DeclSpecKind, Declarator, DeclaratorSuffixKind, Initializer, InitializerKind, TypeId,
};
use super::constant_interpreter_h::ConstantInterpreter;
use super::conversions_cpp::IndirectVirtualBases;
use super::conversions_h::{ClassOfRef, IsIntegralOrUnscopedEnum, IsObjectPointer, IsVoid};
use super::declaration_records_h::{ConstructionKind, Specifiers};
use super::entity_records_h::{BaseClass, ClassEntity, DataMember, EntityKind, VariableEntity};
use super::expression_facts_h::{
    Conversion, ConversionDraft, ConversionForm, ConversionRank, ExprFacts, ValueCategory,
    kBoundMember, kFlexibleElements, kIncompleteDelete, kOverloadSet, kSizedArrayDelete,
};
use super::function_records_h::{CopyKind, FunctionEntity, SubobjectInit};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::immediate_functions_cpp::ImmediateInitializer;
use super::instantiation_context_h::{InstantiationContext, SoftSubstitution};
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lookup_h::{LookupFilter, LookupResult, NameLookup};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, FunctionList, Scope, ScopeKind};
use super::semantic_types_h::{Constant, RefQualifier, Type, TypeKind, kConst};
use super::small_list_h::SmallList;
use super::target_model_h::default_new_alignment;
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBase;
use crate::compat::arena_h::{ArenaNode, InArena};
use crate::compat::arena_slice::{ArenaCellSlice, ArenaSlice};
use crate::compat::byte_string::{BorrowedCStr, ByteString};
use crate::compat::derived::GraphRef;
use crate::compat::node::{DraftVal, DraftView, Node, OptIdent, RefNode};
use crate::compat::reentrant::Slot;
use crate::compat::vector;
use std::ffi::CStr;
use std::ptr;

#[inline(always)]
fn req<T>(value: Option<T>) -> T {
    match value {
        Some(value) => value,
        None => super::analyzer_calls_cpp::missing_invariant(),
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

#[inline(always)]
fn virtual_bases_of(entity: &ClassEntity) -> &[VirtualBase] {
    entity
        .virtuals
        .get()
        .map_or(&[], |virtuals| virtuals.virtual_bases_slice())
}

#[inline(always)]
fn object_class_ref(mut r#type: &Type) -> Option<&ClassEntity> {
    while let Some(element) = r#type.array_element() {
        r#type = element;
    }
    r#type = r#type.unqualified_type();
    if r#type.kind == TypeKind::Class {
        r#type.entity.get_as::<ClassEntity>()
    } else {
        None
    }
}

#[inline(always)]
fn object_class_handle(mut r#type: &Type) -> Option<GraphRef<'_, ClassEntity>> {
    while let Some(element) = r#type.array_element() {
        r#type = element;
    }
    r#type = r#type.unqualified_type();
    if r#type.kind == TypeKind::Class {
        r#type.entity.handle()?.downcast::<ClassEntity>()
    } else {
        None
    }
}

#[inline(always)]
fn without_parentheses(mut expr: Node<'_, Expr>) -> Node<'_, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn array_copy_source_node<'a>(init: &DraftView<'a, Initializer>) -> Option<Node<'a, Expr>> {
    if init.kind == InitializerKind::Parenthesized {
        return init.opt_child_nodes(|i| &i.arguments)[0];
    }
    let source = req(init.opt_child(|i| &i.expression));
    if let Some(braced) = source.downcast::<BracedInitList>() {
        braced.get().elements.as_nodes()[0]
    } else {
        Some(source)
    }
}

fn mem_initializer_view<'a>(written: &'a MemInitializer) -> DraftVal<'a, Initializer> {
    let mut view = DraftVal::<'a, Initializer>::zeroed();
    view.set(
        |v| &v.kind,
        if written.braced {
            InitializerKind::Braced
        } else {
            InitializerKind::Parenthesized
        },
    );
    view.set_opt_child(|v| &v.expression, written.list.get().map(Node::upcast));
    view.set_opt_child_nodes(|v| &v.arguments, written.arguments.as_nodes());
    view.set(|v| &v.location, written.location);
    view
}

impl<'a> Analyzer<'a> {
    pub(super) fn subobject_destructor_usable(
        &self,
        destructor: &'a FunctionEntity,
        cls: &'a ClassEntity,
        entity: &'a ClassEntity,
        member: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if destructor.deleted.get() {
            return Ok(false);
        }
        let Some(cls_scope) = cls.scope.get() else {
            return Ok(true);
        };
        if destructor.implicit.get() {
            return Ok(true);
        }
        let entry = self.names_.find(cls_scope, req(self.destructor_key_.get()));
        let mut node = entry
            .and_then(|entry| entry.functions)
            .map(ArenaNode::as_ref);
        while let Some(current) = node {
            let binding = req(current.binding.get());
            if !ptr::eq(
                binding.entity.ptr().cast_const(),
                ptr::from_ref(destructor).cast(),
            ) || binding.declared_in.is_null()
            {
                node = current.next.get();
                continue;
            }
            let mut via: Option<&'a ClassEntity> = None;
            if !crate::compat::cpp_try!(Self::accessible(
                self,
                (cls, cls, binding.access.get()),
                entity.scope.get(),
                Some(&mut via),
                0,
                None,
            )) {
                return Ok(false);
            }
            let object = if member { cls } else { entity };
            return Ok(via.is_none_or(|via| ptr::eq(via, object))
                || crate::compat::cpp_try!(self.conversions().is_base_of(via, Some(object))));
        }
        Ok(true)
    }

    pub(super) fn inner_plan_facts(
        &self,
        init: &'a SubobjectInit,
        trivial: &mut bool,
        nothrow: &mut bool,
        initialized: &mut bool,
    ) -> Result<(), AnalyzerFailure> {
        for inner in init.inner_slice() {
            if !inner.inner.is_null() {
                crate::compat::cpp_try!(self.inner_plan_facts(
                    inner,
                    trivial,
                    nothrow,
                    initialized,
                ));
            }
            if !inner.default_initializer.is_null() {
                *trivial = false;
                *initialized = true;
                *nothrow = *nothrow
                    && !req(req(inner.member.get()).variable.get_as::<VariableEntity>())
                        .throwing_initializer()
                        .get();
            }
            if let Some(ctor) = inner.constructor.get() {
                *trivial = *trivial && ctor.trivial.get();
                *nothrow = *nothrow && crate::compat::cpp_try!(self.function_nothrow(ctor));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn plan_nothrow(
        &self,
        constructor: &'a FunctionEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let (mut trivial, mut initialized, mut nothrow) = (true, false, true);
        let constructor_params = req(constructor.base.r#type.get())
            .canonical_type()
            .param_count();
        for init in constructor.init_slice() {
            if !init.inner.is_null() {
                crate::compat::cpp_try!(self.inner_plan_facts(
                    init,
                    &mut trivial,
                    &mut nothrow,
                    &mut initialized,
                ));
            }
            if !init.default_initializer.is_null() {
                nothrow = nothrow
                    && !req(req(init.member.get()).variable.get_as::<VariableEntity>())
                        .throwing_initializer()
                        .get();
            }
            if let Some(ctor) = init.constructor.get() {
                nothrow = nothrow && crate::compat::cpp_try!(self.function_nothrow(ctor));
            }
            let forwarded = if init.forwards()
                && let Some(ctor) = init.constructor.get()
            {
                Some((ctor, req(ctor.base.r#type.get()).canonical_type()))
            } else {
                None
            };
            let mut k = constructor_params;
            while nothrow
                && let Some((ctor, forwarded_ty)) = forwarded
                && let Some(defaults) = ctor.default_arguments_slice()
                && k < forwarded_ty.param_count()
            {
                nothrow = match defaults[k as usize].node() {
                    None => true,
                    Some(arg) => !crate::compat::cpp_try!(self.may_throw(arg, 0)),
                };
                k += 1;
            }
        }
        Ok(nothrow)
    }

    pub(super) fn check_destruction_in(
        &self,
        r#type: &'a Type,
        scope: Option<&'a Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if r#type.is_reference() {
            return Ok(());
        }
        let Some(cls) = object_class_ref(r#type) else {
            return Ok(());
        };
        let Some(destructor) = cls.destructor.get() else {
            return Ok(());
        };
        crate::compat::cpp_try!(self.check_not_deleted(destructor, location));
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(destructor),
            Some(cls),
            scope,
            location,
            None,
        ));
        Ok(())
    }

    pub(super) fn check_destruction(
        &self,
        r#type: &'a Type,
        scope: &'a Scope,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        self.check_destruction_in(r#type, Some(scope), location)
    }

    pub(super) fn check_temporary_destruction(
        &self,
        facts: Option<&'a ExprFacts>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(facts) = facts else {
            return Ok(());
        };
        let Some(ty) = facts.r#type.get() else {
            return Ok(());
        };
        if facts.category() != ValueCategory::PRValue
            || facts.flags() & (kOverloadSet | kBoundMember) != 0
            || (ty.unqualified_type().kind != TypeKind::Class && ty.kind != TypeKind::Array)
        {
            return Ok(());
        }
        self.check_destruction_in(
            ty,
            self.expression_scope_.get().map(ArenaNode::as_ref),
            location,
        )
    }

    pub(super) fn check_binding_temporary(
        &self,
        from: Option<&'a ExprFacts>,
        conversion: &ConversionDraft<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if conversion.form != ConversionForm::Reference {
            return Ok(());
        }
        if conversion.temporary
            && let Some(result) = conversion.result
            && result.unqualified_type().kind == TypeKind::Class
        {
            crate::compat::cpp_try!(self.check_destruction_in(
                result,
                self.expression_scope_.get().map(ArenaNode::as_ref),
                location,
            ));
        } else if conversion.constructor.is_none() {
            crate::compat::cpp_try!(self.check_temporary_destruction(from, location));
        }
        Ok(())
    }

    pub(super) fn implicit_destructor_nothrow(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let mut base = entity.bases.get();
        while let Some(current) = base {
            if let Some(inherited) = current.class().destructor.get()
                && !crate::compat::cpp_try!(self.function_nothrow(inherited))
            {
                return Ok(false);
            }
            base = current.next.get();
        }
        for vbase in virtual_bases_of(entity) {
            if !vbase.direct
                && let Some(inherited) = vbase.base_record().class().destructor.get()
                && !crate::compat::cpp_try!(self.function_nothrow(inherited))
            {
                return Ok(false);
            }
        }
        let mut member = entity.members.get();
        while let Some(current) = member {
            let ty = req(req(current.variable.get()).r#type.get());
            let cls = if ty.is_reference() {
                None
            } else {
                object_class_ref(ty)
            };
            if let Some(cls) = cls
                && let Some(destructor) = cls.destructor.get()
                && !crate::compat::cpp_try!(self.function_nothrow(destructor))
            {
                return Ok(false);
            }
            member = current.next.get();
        }
        Ok(true)
    }

    pub(super) fn excluded_inherited_constructor(
        &self,
        function: &'a FunctionEntity,
        constructed: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = req(function.base.r#type.get()).canonical_type();
        let params = ty.param_list();
        if params.is_empty() || !params[0].is_reference() {
            return Ok(false);
        }
        let Some(parameter) = ClassOfRef(req(params[0].element_type())) else {
            return Ok(false);
        };
        if !ptr::eq(parameter, constructed)
            && !crate::compat::cpp_try!(
                self.conversions()
                    .is_base_of(Some(parameter), Some(constructed))
            )
        {
            return Ok(false);
        }
        let root = self.graph_.inherited_root(function).unwrap_or(function);
        let base = req(req(root.base.owner.get()).entity.get_as::<ClassEntity>());
        Ok(ptr::eq(base, parameter)
            || crate::compat::cpp_try!(self.conversions().is_base_of(Some(base), Some(parameter))))
    }

    pub(super) fn same_class_source(
        &self,
        entity: &'a ClassEntity,
        source: Node<'a, Expr>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = req(source.get().facts.get());
        let from = if let Some(ty) = facts.r#type.get()
            && facts.flags() & (kOverloadSet | kBoundMember) == 0
        {
            ClassOfRef(ty)
        } else {
            None
        };
        Ok(from.is_some_and(|from| ptr::eq(from, entity))
            || match from {
                Some(from) => {
                    crate::compat::cpp_try!(self.conversions().is_base_of(Some(entity), Some(from)))
                }
                None => false,
            })
    }
}

fn user_provided(function: &FunctionEntity) -> bool {
    !function.implicit.get() && !function.defaulted.get() && !function.deleted.get()
}

fn typed_member_inits<'a>(
    inits: ArenaCellSlice<'a, SubobjectInit>,
    member: &'a VariableEntity,
) -> bool {
    let mut temporary = false;
    for idx in 0..inits.len() as usize {
        let init_node = inits.node_at(idx);
        let init = init_node.as_ref();
        if let Some(inner) = init_node.packed_cell_slice(|i| &i.inner) {
            temporary = typed_member_inits(inner, member) || temporary;
        } else if let Some(data_member) = init.member.get()
            && ptr::eq(
                data_member.variable.ptr().cast_const(),
                ptr::from_ref(member).cast(),
            )
            && !init.default_initializer.is_null()
        {
            init_node.set_link_ref(|i| &i.constructor, member.constructor.get());
            temporary = temporary || member.temporary_reference_initializer().get();
        }
    }
    temporary
}

fn reference_subobjects(mut ty: &Type) -> bool {
    if ty.is_reference() {
        return true;
    }
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ClassOfRef(ty).is_some_and(IsAggregateClass)
}

fn temporary_reference_init(init: &SubobjectInit) -> bool {
    if init
        .constructor
        .get()
        .is_some_and(|c| c.temporary_reference_initializer.get())
    {
        return true;
    }
    if !init.default_initializer.is_null()
        && let Some(member) = init.member.get()
        && req(member.variable.get_as::<VariableEntity>())
            .temporary_reference_initializer()
            .get()
    {
        return true;
    }
    for inner in init.inner_slice() {
        if temporary_reference_init(inner) {
            return true;
        }
    }
    false
}

impl<'a> Analyzer<'a> {
    pub(super) fn subobjects_destructible(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let mut base = entity.bases.get();
        while let Some(current) = base {
            let cls = current.class();
            if let Some(dtor) = cls.destructor.get()
                && !crate::compat::cpp_try!(
                    self.subobject_destructor_usable(dtor, cls, entity, false)
                )
            {
                return Ok(false);
            }
            base = current.next.get();
        }
        for vbase in virtual_bases_of(entity) {
            let cls = vbase.base_record().class();
            if !vbase.direct
                && let Some(dtor) = cls.destructor.get()
                && !crate::compat::cpp_try!(
                    self.subobject_destructor_usable(dtor, cls, entity, false)
                )
            {
                return Ok(false);
            }
        }
        self.members_destructible(entity, entity)
    }

    pub(super) fn members_destructible(
        &self,
        holder: &'a ClassEntity,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let mut member = holder.members.get();
        while let Some(current) = member {
            let ty = req(req(current.variable.get()).r#type.get());
            let cls = if ty.is_reference() {
                None
            } else {
                object_class_ref(ty)
            };
            if let Some(cls) = cls
                && if cls.anonymous.get() {
                    !crate::compat::cpp_try!(self.members_destructible(cls, entity))
                } else if let Some(dtor) = cls.destructor.get() {
                    !crate::compat::cpp_try!(
                        self.subobject_destructor_usable(dtor, cls, entity, true)
                    )
                } else {
                    false
                }
            {
                return Ok(false);
            }
            member = current.next.get();
        }
        Ok(true)
    }

    #[inline(always)]
    pub(super) fn implicit_default_facts_ref(
        &self,
        entity: &'a ClassEntity,
        constructor: &'a FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        self.implicit_default_facts(entity, self.arena_.own_ref(constructor))
    }

    #[inline(never)]
    pub(super) fn implicit_default_facts(
        &self,
        entity: &'a ClassEntity,
        constructor_node: InArena<'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let constructor = constructor_node.as_ref();
        let pending = self.failure_.get();
        self.failure_
            .set(super::analyzer_h::SubstitutionFailure::empty());
        let saved_deleted = self.plan_deleted_.get();
        self.plan_deleted_.set(false);
        let scope = constructor_node
            .get_same_link(|f| &f.base.owner)
            .filter(|s| ptr::eq(s.as_ref() as *const Scope, entity.scope.ptr()))
            .or_else(|| entity.scope.handle().map(|s| self.arena_.own_graph(s)));
        crate::compat::cpp_try!(self.constructor_plan(constructor_node, entity, None, scope, 0,));
        let deleted = self.plan_deleted_.get() || self.failed();
        self.plan_deleted_.set(saved_deleted);
        let mut trivial = !entity.dynamic.get() && !self.failed();
        if pending.message.is_some() {
            self.failure_.set(pending);
        }
        let (mut nothrow, mut variant_nontrivial, mut member_initialized, mut anonymous_deleted) =
            (true, false, false, false);
        for init in constructor.init_slice() {
            if !init.inner.is_null() {
                crate::compat::cpp_try!(self.inner_plan_facts(
                    init,
                    &mut trivial,
                    &mut nothrow,
                    &mut member_initialized,
                ));
                let mut nontrivial = false;
                crate::compat::cpp_try!(self.anonymous_default_facts(
                    init,
                    &mut nontrivial,
                    &mut anonymous_deleted,
                ));
                variant_nontrivial =
                    variant_nontrivial || (entity.key.get() == TokenKind::KW_UNION && nontrivial);
            }
            if !init.default_initializer.is_null() {
                trivial = false;
                member_initialized = true;
                nothrow = nothrow
                    && !req(req(init.member.get()).variable.get_as::<VariableEntity>())
                        .throwing_initializer()
                        .get();
            }
            if let Some(ctor) = init.constructor.get() {
                trivial = trivial && ctor.trivial.get();
                nothrow = nothrow && crate::compat::cpp_try!(self.function_nothrow(ctor));
            }
            if entity.key.get() == TokenKind::KW_UNION
                && let Some(member) = init.member.get()
                && let Some(var) = member.variable.get()
                && var.kind() == EntityKind::Variable
            {
                let cls = object_class_ref(req(var.r#type.get()));
                if let Some(cls) = cls
                    && !cls.anonymous.get()
                {
                    let variant = crate::compat::cpp_try!(self.implicit_constructor(cls));
                    variant_nontrivial =
                        variant_nontrivial || variant.is_none_or(|variant| !variant.trivial.get());
                }
            }
        }
        constructor.trivial.set(trivial);
        if constructor.implicit.get() || constructor.defaulted.get() {
            constructor.nothrow.set(nothrow);
        }
        if (variant_nontrivial && !member_initialized)
            || anonymous_deleted
            || deleted
            || !crate::compat::cpp_try!(self.subobjects_destructible(entity))
        {
            constructor.deleted.set(true);
        }
        Ok(())
    }

    pub(super) fn anonymous_default_facts(
        &self,
        init: &'a SubobjectInit,
        nontrivial: &mut bool,
        deleted: &mut bool,
    ) -> Result<(), AnalyzerFailure> {
        let cls = object_class_ref(req(req(req(init.member.get()).variable.get()).r#type.get()));
        let mut variant_nontrivial = false;
        for inner in init.inner_slice() {
            let mut member_nontrivial = false;
            if !inner.inner.is_null() {
                crate::compat::cpp_try!(self.anonymous_default_facts(
                    inner,
                    &mut member_nontrivial,
                    deleted,
                ));
            } else if let Some(member) = inner.member.get()
                && let Some(variable) = member.variable.get_as::<VariableEntity>()
            {
                let var_ty = req(variable.base.r#type.get());
                let member_class = if var_ty.is_reference() {
                    None
                } else {
                    object_class_ref(var_ty)
                };
                let member_constructor = if let Some(member_class) = member_class {
                    crate::compat::cpp_try!(self.implicit_constructor(member_class))
                } else {
                    None
                };
                member_nontrivial = !variable.member_initializer.is_null()
                    || (member_class.is_some()
                        && member_constructor.is_none_or(|c| !c.trivial.get()));
            }
            variant_nontrivial = variant_nontrivial || member_nontrivial;
        }
        *nontrivial = *nontrivial || variant_nontrivial;
        if let Some(cls) = cls
            && cls.key.get() == TokenKind::KW_UNION
            && variant_nontrivial
            && !cls.members_initialized.get()
        {
            *deleted = true;
        }
        Ok(())
    }

    pub(super) fn default_constructor(
        &self,
        entity: &'a ClassEntity,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let scope = self.expression_scope_.get();
        let Some(constructor) = crate::compat::cpp_try!(self.implicit_constructor(entity)) else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"no default constructor for the class"),
                false,
            ));
            return Ok(None);
        };
        crate::compat::cpp_try!(self.check_not_deleted(constructor.as_ref(), location));
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(constructor.as_ref()),
            Some(entity),
            scope.map(ArenaNode::as_ref),
            location,
            None,
        ));
        Ok(Some(constructor))
    }

    pub(super) fn member_plans(
        &self,
        entity: &'a ClassEntity,
        out: ArenaCellSlice<'a, SubobjectInit>,
        base_index: usize,
    ) -> Result<(), AnalyzerFailure> {
        let mut member = entity.members.get();
        while let Some(current) = member {
            let init_arena = out.node_at(base_index + current.ordinal.get() as usize);
            init_arena.set_link_ref(|i| &i.member, Some(current));
            let var = req(current.variable.get());
            let cls = if var.kind() == EntityKind::Variable
                && var.name.is_null()
                && !current.bit_field.get()
            {
                object_class_ref(req(var.r#type.get()))
            } else {
                None
            };
            if let Some(cls) = cls
                && cls.anonymous.get()
            {
                let count = cls.member_count.get();
                let inner = crate::compat::cpp_try!(
                    self.arena_
                        .alloc_zeroed_cell_slice::<SubobjectInit>(count.max(1) as usize)
                );
                crate::compat::cpp_try!(self.member_plans(cls, inner, 0));
                init_arena.set_packed_cell_slice(|i| &i.inner, inner.prefix(count));
            }
            member = current.next.get();
        }
        Ok(())
    }

    pub(super) fn plan_designated(init: &'a SubobjectInit) -> Option<&'a MemInitializer> {
        if !init.mem_initializer.is_null() || !init.designated() {
            return init.mem_initializer.get();
        }
        for inner in init.inner_slice() {
            if inner.designated() {
                return Self::plan_designated(inner);
            }
        }
        None
    }

    pub(super) fn direct_initialization(
        &self,
        entity: &'a ClassEntity,
        arguments: &[Option<Node<'a, Expr>>],
        location: u32,
        complete_object: bool,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        if arguments.len() == 1
            && let Some(arg0) = arguments[0]
            && crate::compat::cpp_try!(self.same_class_source(entity, arg0))
        {
            return self.copy_initialization(
                (Some(entity), arg0),
                ConstructionKind::Direct,
                location,
                false,
                None,
                complete_object,
            );
        }
        let saved = self.eliding_direct_.get();
        self.eliding_direct_
            .set(self.cxx17_.get() && complete_object);
        let constructor = crate::compat::cpp_try!(self.select_constructor(
            Some(entity),
            arguments,
            ConstructionKind::Direct,
            location,
            None,
            None,
        ));
        self.eliding_direct_.set(saved);
        Ok(constructor)
    }

    pub(super) fn copy_initialization(
        &self,
        (entity, source): (Option<&'a ClassEntity>, Node<'a, Expr>),
        kind: ConstructionKind,
        location: u32,
        in_place: bool,
        chosen: Option<&Candidate<'a>>,
        complete_object: bool,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let entity_ref = req(entity);
        if !entity_ref.complete.get()
            && !crate::compat::cpp_try!(self.require_complete(Some(entity_ref)))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"copy initialization of an incomplete class object"),
                true,
            ));
            return Ok(None);
        }
        let arguments = [Some(source)];
        let inner = without_parentheses(source);
        let inner_facts = req(inner.get().facts.get());
        let same_prvalue = inner_facts.category() == ValueCategory::PRValue
            && ClassOfRef(req(inner_facts.r#type.get())).is_some_and(|c| ptr::eq(c, entity_ref));
        if self.cxx17_.get() && complete_object && same_prvalue {
            return Ok(None);
        }
        let mut elided = same_prvalue && (in_place || inner.kind != ExprKind::Conditional);
        let constructor = crate::compat::cpp_try!(self.select_constructor(
            Some(entity_ref),
            &arguments,
            kind,
            location,
            Some(&mut elided),
            chosen,
        ));
        Ok(if elided { None } else { constructor })
    }

    pub(super) fn record_copy(
        &self,
        entity: &'a ClassEntity,
        (target, source): (&'a Type, Node<'a, Expr>),
        location: u32,
        in_place: bool,
        chosen: Option<&Candidate<'a>>,
        complete_object: bool,
    ) -> Result<Option<&'a Conversion>, AnalyzerFailure> {
        let facts = req(without_parentheses(source).get().facts.get());
        if facts.potential_result() {
            crate::compat::cpp_try!(self.potential_use(source, None, false));
        }
        let before = facts.conversion.borrow();
        let constructor = crate::compat::cpp_try!(self.copy_initialization(
            (Some(entity), source),
            ConstructionKind::Copy,
            location,
            in_place,
            chosen,
            complete_object,
        ));
        let mut conversion = ConversionDraft::zeroed();
        conversion.form = ConversionForm::Standard;
        conversion.rank = ConversionRank::Exact;
        conversion.initialization = true;
        conversion.target = Some(target);
        conversion.result = Some(target.unqualified_type());
        conversion.constructor = constructor;
        conversion.argument = if constructor.is_some() {
            facts.conversion.borrow()
        } else {
            None
        };
        if constructor.is_none() && before.is_some() {
            return Ok(before);
        }
        Ok(Some(crate::compat::cpp_try!(
            self.record_conversion(facts, &conversion)
        )))
    }

    fn initialize_decomposition_array(
        &self,
        ty: &'a Type,
        init: &DraftView<'a, Initializer>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let source = crate::compat::cpp_try!(self.typed(array_copy_source_node(init), scope));
        let cls = object_class_handle(ty);
        let Some(source) = source else {
            return Ok(None);
        };
        let Some(cls_handle) = cls else {
            return Ok(None);
        };
        if source.category() == ValueCategory::PRValue {
            return Ok(None);
        }
        let mut element = req(source.r#type.get());
        while let Some(inner) = element.array_element() {
            element = inner;
        }
        let mut view_draft =
            crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>());
        view_draft
            .sub_mut(|v| &v.base_)
            .set(|b| &b.kind, ExprKind::Id);
        view_draft
            .sub_mut(|v| &v.base_)
            .set(|b| &b.location, location);
        let view = view_draft.publish_derived().upcast();
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(view, Some(element), source.category(),));
        let var = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            None,
            Some(scope),
            Some(element),
        ));
        facts.set_link_graph(|f| &f.entity, Some(var.upcast().as_graph_ref()));
        let operands = [Some(view)];
        self.expression_scope_.set(Some(scope));
        let kind = if init.kind == InitializerKind::Assign {
            ConstructionKind::Copy
        } else {
            ConstructionKind::Direct
        };
        let constructor = crate::compat::cpp_try!(self.select_constructor(
            Some(cls_handle.get()),
            &operands,
            kind,
            location,
            None,
            None,
        ));
        init.set_link_node(
            |i| &i.array_element,
            if constructor.is_some() {
                Some(view)
            } else {
                None
            },
        );
        Ok(constructor)
    }

    #[inline(always)]
    pub(super) fn initialize_object_view(
        &self,
        ty: &'a Type,
        init: &DraftView<'a, Initializer>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        if init.array_copy.get() {
            return self.initialize_decomposition_array(ty, init, scope, location);
        }
        self.initialize_object(
            ty,
            init.kind,
            init.opt_child(|i| &i.expression),
            init.opt_child_nodes(|i| &i.arguments),
            scope,
            location,
        )
    }

    #[inline(never)]
    pub(super) fn initialize_object(
        &self,
        ty: &'a Type,
        init_kind: InitializerKind,
        init_expression: Option<Node<'a, Expr>>,
        init_arguments: &[Option<Node<'a, Expr>>],
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        if !self.c_source_.get()
            && !ty.is_reference()
            && ty.kind != TypeKind::Array
            && let Some(entity) = object_class_ref(ty)
        {
            return self.initialize_class(
                Some(entity),
                Some(ty),
                init_kind,
                init_expression,
                init_arguments,
                Some(scope),
                location,
                true,
            );
        }
        let single;
        let mut direct = false;
        match init_kind {
            InitializerKind::Assign => {
                let expr = req(init_expression);
                if let Some(braced) = expr.downcast::<BracedInitList>() {
                    crate::compat::cpp_try!(self.list_initialize(braced, ty, scope, false));
                    return Ok(None);
                }
                single = Some(expr);
            }
            InitializerKind::Braced => {
                let list = req(req(init_expression).downcast::<BracedInitList>());
                if !crate::compat::cpp_try!(self.direct_enum_list(list, ty, scope)) {
                    crate::compat::cpp_try!(self.list_initialize(
                        list,
                        ty,
                        scope,
                        !self.c_source_.get(),
                    ));
                }
                return Ok(None);
            }
            InitializerKind::Parenthesized => {
                let arguments = init_arguments;
                if arguments.is_empty() {
                    if ty.is_reference() {
                        return Err(Self::error(
                            self,
                            location,
                            Message::new(c"value-initialization of a reference"),
                        ));
                    }
                    return match object_class_ref(ty) {
                        Some(element) => self.value_initialize(element, location),
                        None => Ok(None),
                    };
                }
                if arguments.len() != 1 {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(c"direct-initialization from several values"),
                        false,
                    ));
                    return Ok(None);
                }
                single = arguments[0];
                direct = true;
            }
            _ => {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"only functions can be defaulted or deleted"),
                ));
            }
        }
        let Some(facts) = crate::compat::cpp_try!(self.typed(single, scope)) else {
            return Ok(None);
        };
        let single = req(single);
        if ty.kind == TypeKind::Array {
            crate::compat::cpp_try!(self.check_character_array(ty, single, facts, location));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_node(single, ty, direct, false));
        Ok(None)
    }

    pub(super) fn record_inherited_constructor(
        &self,
        inheriting: ArenaNode<'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let inheriting_ref = inheriting.as_ref();
        let inherited = req(inheriting_ref.inherited.get());
        let root = if let Some(root) = self.graph_.inherited_root(inherited) {
            crate::compat::cpp_try!(
                self.graph_
                    .set_inherited_root(ptr::from_ref(inheriting_ref), root)
            );
            root
        } else {
            inherited
        };
        let own = req(inheriting_ref.base.r#type.get()).canonical_type();
        let declared = req(root.base.r#type.get()).canonical_type();
        inheriting_ref
            .inherits_full
            .set(own.param_count() == declared.param_count() && own.variadic == declared.variadic);
        let derived = req(req(inheriting_ref.base.owner.get())
            .entity
            .get_as::<ClassEntity>());
        let base = req(req(inherited.base.owner.get())
            .entity
            .get_as::<ClassEntity>());
        let edge = crate::compat::cpp_try!(Self::base_specifier(self, derived, base));
        inheriting_ref.inherits_virtual.set(
            inherited.inherits_virtual.get() || edge.is_some_and(|edge| edge.is_virtual.get()),
        );
        Ok(())
    }

    fn inherited_base_constructor(
        &self,
        constructor: &'a FunctionEntity,
        base: &'a BaseClass,
    ) -> Result<Option<&'a FunctionEntity>, AnalyzerFailure> {
        let target = base.class();
        let mut current = constructor;
        while let Some(next) = current.inherited.get() {
            if ptr::eq(next.base.owner.ptr(), target.scope.ptr()) {
                let owner = req(req(current.base.owner.get()).entity.get_as::<ClassEntity>());
                let edge = crate::compat::cpp_try!(Self::base_specifier(self, owner, target));
                if edge.is_some_and(|edge| {
                    ptr::eq(edge, base) || (edge.is_virtual.get() && base.is_virtual.get())
                }) {
                    return Ok(Some(next));
                }
            }
            if !base.is_virtual.get() || !next.inherits_virtual.get() {
                break;
            }
            current = next;
        }
        Ok(None)
    }

    fn inherited_template_base(
        &self,
        entity: &'a ClassEntity,
        primary: &'a FunctionEntity,
        location: u32,
    ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
        let Some(bases) = entity.inherits_constructors.get() else {
            return Ok(None);
        };
        if bases.next.is_null() {
            return Ok(bases.base.get());
        }
        let home = req(req(primary.base.owner.get()).entity.get_as::<ClassEntity>());
        let mut selected: Option<&'a ClassEntity> = None;
        let mut base = Some(bases);
        while let Some(current_base) = base {
            let base_ref = req(current_base.base.get());
            let constructors = self
                .names_
                .find(req(base_ref.scope.get()), req(self.constructor_key_.get()));
            let mut item = constructors
                .and_then(|constructors| constructors.functions)
                .map(ArenaNode::as_ref);
            while let Some(current_item) = item {
                if ptr::eq(
                    req(current_item.binding.get()).entity.ptr().cast_const(),
                    ptr::from_ref(primary).cast(),
                ) {
                    if selected.is_some()
                        && (crate::compat::cpp_try!(self.base_path_facts(home, entity, location))
                            & Self::kBasePathCount)
                            != 1
                    {
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            location,
                            Message::new(
                                c"a constructor is inherited through more than one base subobject",
                            ),
                            false,
                        ));
                        return Ok(None);
                    }
                    if selected.is_none() {
                        selected = Some(base_ref);
                    }
                    break;
                }
                item = current_item.next.get();
            }
            base = current_base.next.get();
        }
        Ok(selected)
    }

    pub(super) fn planned_inheriting_constructor(
        &self,
        inheriting: ArenaNode<'a, FunctionEntity>,
        entity: &'a ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let saved_deleted = self.plan_deleted_.get();
        self.plan_deleted_.set(false);
        let failed_plan;
        {
            let soft = SoftSubstitution::new(self);
            crate::compat::cpp_try!(self.constructor_plan(
                inheriting.as_in_arena(),
                entity,
                None,
                inheriting.get_same_link(|f| &f.base.owner),
                location,
            ));
            failed_plan = soft.failed();
        }
        if self.plan_deleted_.get() || failed_plan {
            inheriting.deleted.set(true);
        }
        self.plan_deleted_.set(saved_deleted);
        inheriting.noexcept_pending.set(true);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn inherited_specialization(
        &self,
        entity_ref: &'a ClassEntity,
        specialization: Option<ArenaNode<'a, FunctionEntity>>,
        arguments: u32,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let Some(spec) = specialization else {
            return Ok(None);
        };
        let spec_ref = spec.as_ref();
        if !spec_ref.constructor.get()
            || spec_ref.primary.is_null()
            || ptr::eq(spec_ref.base.owner.ptr(), entity_ref.scope.ptr())
        {
            return Ok(Some(spec));
        }
        let mut forwarded = Some(spec);
        let base = crate::compat::cpp_try!(self.inherited_template_base(
            entity_ref,
            req(spec_ref.primary.get()),
            location,
        ));
        if base.is_none() && !entity_ref.inherits_constructors.is_null() {
            return Ok(None);
        }
        if let Some(base) = base
            && !base.scope.is_null()
            && !ptr::eq(spec_ref.base.owner.ptr(), base.scope.ptr())
        {
            forwarded = crate::compat::cpp_try!(self.inherited_specialization(
                base,
                Some(spec),
                arguments,
                location,
            ));
        }
        let Some(forwarded) = forwarded else {
            return Ok(None);
        };
        let forwarded_ref = forwarded.as_ref();
        let ty = req(forwarded_ref.base.r#type.get()).canonical_type();
        let count = arguments.min(ty.param_count());
        let key = EntityPair {
            first: ptr::from_ref(entity_ref).cast(),
            second: ptr::from_ref(spec_ref).cast(),
        };
        let head = self.inherited_heads_.find(&key);
        let mut index = head.unwrap_or(PointerMap::kMissing);
        while index != PointerMap::kMissing {
            let known = self
                .inherited_specializations_
                .at(index as usize)
                .inheriting;
            if req(known.base.r#type.get()).canonical_type().param_count() == count {
                return Ok(Some(known));
            }
            index = self.inherited_specializations_.at(index as usize).next;
        }
        let void = req(self.types_.fundamental_ref(FundamentalType::Void));
        let signature = crate::compat::cpp_try!(self.types_.function(
            void,
            &ty.param_list()[..count as usize],
            ty.variadic,
            0,
            RefQualifier::None,
        ));
        let entity_scope = self
            .types_
            .class_node(req(entity_ref.base.r#type.get()))
            .and_then(|c| c.get_same_link(|c| &c.scope));
        let inheriting = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            self.constructor_key_.get(),
            entity_scope,
            Some(signature),
        ));
        let label = if let Some(name) = entity_ref.base.name.borrow() {
            Some(BorrowedCStr::new(name.spelling_cstr()))
        } else {
            entity_ref.label.as_cstr().map(BorrowedCStr::new)
        };
        inheriting.set_cstr_link(|f| &f.label, label);
        inheriting.set_link_ref(|f| &f.signature, Some(signature));
        inheriting.member.set(true);
        inheriting.constructor.set(true);
        inheriting.implicit.set(true);
        inheriting.defined.set(true);
        inheriting.is_inline.set(true);
        inheriting.inline_member.set(true);
        inheriting.is_explicit.set(forwarded_ref.is_explicit.get());
        inheriting
            .is_consteval()
            .set(forwarded_ref.is_consteval().get());
        inheriting.nothrow.set(crate::compat::cpp_try!(
            self.function_nothrow(forwarded_ref)
        ));
        inheriting.deleted.set(forwarded_ref.deleted.get());
        inheriting.set_link(|f| &f.inherited, Some(forwarded));
        crate::compat::cpp_try!(self.record_inherited_constructor(inheriting));
        let next = head.unwrap_or(PointerMap::kMissing);
        let new_index = self.inherited_specializations_.len() as u32;
        crate::compat::cpp_try!(self.inherited_heads_.set(&key, &new_index));
        crate::compat::cpp_try!(
            self.inherited_specializations_
                .push(InheritedSpecialization { inheriting, next },)
        );
        let saved_scope = self.expression_scope_.get();
        if !inheriting.deleted.get() {
            crate::compat::cpp_try!(
                self.planned_inheriting_constructor(inheriting, entity_ref, location,)
            );
        }
        self.expression_scope_.set(saved_scope);
        Ok(Some(inheriting))
    }

    #[inline(never)]
    pub(super) fn declare_inherited_constructors(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let mut base = entity.as_ref().inherits_constructors.get();
        while let Some(current) = base {
            crate::compat::cpp_try!(
                self.inherit_base_constructors(entity, req(current.base.get()))
            );
            base = current.next.get();
        }
        Ok(())
    }

    fn inherit_base_constructors(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        base_ref: &'a ClassEntity,
    ) -> Result<(), AnalyzerFailure> {
        let entry = if let Some(base_scope) = base_ref.scope.get() {
            self.names_
                .find(base_scope, req(self.constructor_key_.get()))
        } else {
            None
        };
        let mut inherited: Vec<ArenaNode<'a, Binding>> = Vec::new();
        let mut node = entry.and_then(|entry| entry.functions);
        while let Some(current) = node {
            crate::compat::cpp_try!(vector::push(
                &mut inherited,
                req(current.get_same_link(|n| &n.binding)),
            ));
            node = current.get_same_link(|n| &n.next);
        }
        let entity_ref = entity.as_ref();
        let entity_scope = req(entity.get_same_link(|c| &c.scope));
        for binding in inherited {
            let ctor_node = req(binding.get_same_link(|b| &b.entity)).cast::<FunctionEntity>();
            let constructor = ctor_node.as_ref();
            let ty = req(constructor.base.r#type.get()).canonical_type();
            if constructor.templated.get() {
                let declared = crate::compat::cpp_try!(self.new_binding_node(
                    BindingKind::Function,
                    self.constructor_key_.get(),
                    Some(ctor_node.upcast()),
                    binding.as_ref().r#type.get(),
                ));
                crate::compat::cpp_try!(Self::declare_in(self, entity_scope, declared));
                declared.access.set(binding.access.get());
                continue;
            }
            let mut first = ty.param_count();
            if let Some(defaults) = constructor.default_arguments_slice() {
                while first > 0 && !defaults[(first - 1) as usize].is_null() {
                    first -= 1;
                }
            }
            let least = if entity_ref.user_declared_constructor.get() {
                0
            } else {
                1
            };
            let mut count = ty.param_count();
            while count >= first && count >= least && count != u32::MAX {
                let params = ty.param_list();
                if count == 1
                    && params[0].is_reference()
                    && ptr::eq(
                        req(params[0].element_type()).unqualified_type(),
                        base_ref.base.r#type.ptr(),
                    )
                {
                    break;
                }
                let void = req(self.types_.fundamental_ref(FundamentalType::Void));
                let signature = crate::compat::cpp_try!(self.types_.function(
                    void,
                    &params[..count as usize],
                    false,
                    0,
                    RefQualifier::None,
                ));
                let same = self.names_.overload(
                    entity_scope.as_ref(),
                    req(self.constructor_key_.get()),
                    ptr::from_ref(signature),
                    ptr::null(),
                );
                if let Some(same) = same
                    && ptr::eq(
                        req(req(same.binding.get()).entity.get()).owner.ptr(),
                        entity_ref.scope.ptr(),
                    )
                {
                    let existing = req(req(same.as_ref().binding.get())
                        .entity
                        .get_as::<FunctionEntity>());
                    if existing.inherited.is_null() {
                        count = count.wrapping_sub(1);
                        continue;
                    }
                    let root = self
                        .graph_
                        .inherited_root(constructor)
                        .unwrap_or(constructor);
                    let home = req(req(root.base.owner.get()).entity.get_as::<ClassEntity>());
                    if self
                        .graph_
                        .inherited_root(existing)
                        .is_some_and(|existing_root| ptr::eq(existing_root, root))
                        && (crate::compat::cpp_try!(self.base_path_facts(home, entity_ref, 0))
                            & Self::kBasePathCount)
                            == 1
                    {
                        count = count.wrapping_sub(1);
                        continue;
                    }
                }
                let inheriting = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
                    EntityKind::Function,
                    self.constructor_key_.get(),
                    entity.get_same_link(|c| &c.scope),
                    Some(signature),
                ));
                let label = if let Some(name) = entity_ref.base.name.borrow() {
                    Some(BorrowedCStr::new(name.spelling_cstr()))
                } else {
                    entity_ref.label.as_cstr().map(BorrowedCStr::new)
                };
                inheriting.set_cstr_link(|f| &f.label, label);
                inheriting.set_link_ref(|f| &f.signature, Some(signature));
                inheriting.member.set(true);
                inheriting.constructor.set(true);
                inheriting.implicit.set(true);
                inheriting.defined.set(true);
                inheriting.is_inline.set(true);
                inheriting.inline_member.set(true);
                inheriting.is_explicit.set(constructor.is_explicit.get());
                inheriting
                    .is_consteval()
                    .set(constructor.is_consteval().get());
                inheriting
                    .nothrow
                    .set(crate::compat::cpp_try!(self.function_nothrow(constructor)));
                inheriting.deleted.set(constructor.deleted.get());
                inheriting.set_link_ref(|f| &f.inherited, Some(constructor));
                crate::compat::cpp_try!(self.record_inherited_constructor(inheriting));
                let declared = crate::compat::cpp_try!(self.new_binding_node(
                    BindingKind::Function,
                    self.constructor_key_.get(),
                    Some(inheriting.upcast()),
                    Some(signature),
                ));
                crate::compat::cpp_try!(Self::declare_in(self, entity_scope, declared));
                declared.access.set(binding.access.get());
                if !inheriting.deleted.get() {
                    crate::compat::cpp_try!(
                        self.planned_inheriting_constructor(inheriting, entity_ref, 0,)
                    );
                }
                count = count.wrapping_sub(1);
            }
        }
        Ok(())
    }
}

// Aligned allocation and deallocation share the construction owner's original
// lookup, overload and argument storage. The query brand is private to one
// active demand, so slots and graph identities cannot be mixed across owners.
pub(super) mod allocation_queries {
    use super::super::aligned_allocation_cpp;
    use super::super::analysis_records_h::{Candidate, Resolution};
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
    use super::super::ast_expressions_h::{Expr, NewExpr};
    use super::super::entity_records_h::{ClassEntity, NamespaceEntity};
    use super::super::function_records_h::FunctionEntity;
    use super::super::fundamental_type_h::FundamentalType;
    use super::super::identifier_table_h::Identifier;
    use super::super::lookup_h::{LookupFilter, LookupResult};
    use super::super::semantic_graph_h::{BindingKind, FunctionList, Scope};
    use super::super::semantic_types_h::{Type, TypeKind};
    use super::super::target_model_h::Target;
    use super::super::token_kind_h::TokenKind;
    use super::{RestoreVec, req};
    use crate::compat::BadAlloc;
    use crate::compat::arena_h::ArenaNode;
    use crate::compat::derived::GraphRef;
    use crate::compat::node::Node;
    use std::ffi::CStr;
    use std::marker::PhantomData;
    use std::ptr;

    pub(in super::super) struct Record<'id, T>(&'id T);
    impl<T> Copy for Record<'_, T> {}
    impl<T> Clone for Record<'_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<T> PartialEq for Record<'_, T> {
        fn eq(&self, other: &Self) -> bool {
            ptr::eq(self.0, other.0)
        }
    }
    impl<T> Eq for Record<'_, T> {}

    impl<'id, T> Record<'id, T> {
        #[inline(always)]
        fn new(record: &'id T) -> Self {
            Self(record)
        }

        #[inline(always)]
        fn get(self) -> &'id T {
            self.0
        }
    }

    pub(in super::super) type Class<'id> = Record<'id, ClassEntity>;
    pub(in super::super) type TypeId<'id> = Record<'id, Type>;
    pub(in super::super) type Key<'id> = Record<'id, Identifier>;

    #[derive(Clone, Copy)]
    pub(in super::super) enum FunctionRow<'id> {
        Node(ArenaNode<'id, FunctionList>),
        Ref(&'id FunctionList),
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct ScopeKey<'id>(&'id Scope);

    #[derive(Clone, Copy)]
    pub(in super::super) enum Function<'id> {
        Node(ArenaNode<'id, FunctionEntity>),
        Ref(&'id FunctionEntity),
    }

    impl<'id> Function<'id> {
        #[inline(always)]
        fn as_ref(self) -> &'id FunctionEntity {
            match self {
                Self::Node(n) => n.as_ref(),
                Self::Ref(r) => r,
            }
        }

        #[inline(always)]
        fn node(self) -> ArenaNode<'id, FunctionEntity> {
            match self {
                Self::Node(n) => n,
                Self::Ref(_) => panic!("Function::Ref used where ArenaNode is required"),
            }
        }

        pub(in super::super) fn signature(self) -> TypeId<'id> {
            Record::new(req(self.as_ref().base.r#type.get()).canonical_type())
        }

        pub(in super::super) fn set_alignment_parameter(self, i: u8) {
            self.as_ref().alignment_parameter.set(i);
        }

        pub(in super::super) fn has_defaults(self) -> bool {
            !self.as_ref().default_arguments.is_null()
        }

        pub(in super::super) fn member(self) -> bool {
            self.as_ref().member.get()
        }

        pub(in super::super) fn nothrow(self) -> bool {
            self.as_ref().nothrow.get()
        }
    }

    impl<'id> Class<'id> {
        pub(in super::super) fn scope(self) -> Option<ScopeKey<'id>> {
            self.get().scope.get().map(ScopeKey)
        }
    }

    impl<'id> TypeId<'id> {
        pub(in super::super) fn kind(self) -> TypeKind {
            self.get().kind
        }

        pub(in super::super) fn unqualified(self) -> Self {
            Record::new(self.get().unqualified_type())
        }

        pub(in super::super) fn parameter_count(self) -> u32 {
            self.get().param_count()
        }

        pub(in super::super) fn parameter(self, i: u32) -> Self {
            Record::new(self.get().param_list()[i as usize])
        }

        pub(in super::super) fn variadic(self) -> bool {
            self.get().variadic
        }
    }

    impl<'id> FunctionRow<'id> {
        pub(in super::super) fn function(self) -> Function<'id> {
            match self {
                Self::Node(n) => Function::Node(
                    req(req(n.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity)).cast(),
                ),
                Self::Ref(r) => {
                    Function::Ref(req(req(r.binding.get()).entity.get_as::<FunctionEntity>()))
                }
            }
        }

        pub(in super::super) fn next(self) -> Option<Self> {
            match self {
                Self::Node(n) => n.get_same_link(|n| &n.next).map(Self::Node),
                Self::Ref(r) => r.next.get().map(Self::Ref),
            }
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Lookup<'id>(LookupResult<'id>);

    impl<'id> Lookup<'id> {
        pub(in super::super) fn found(self) -> bool {
            self.0.found()
        }

        pub(in super::super) fn ambiguous(self) -> bool {
            self.0.ambiguous
        }

        pub(in super::super) fn is_function(self) -> bool {
            self.0
                .binding
                .is_some_and(|binding| binding.kind == BindingKind::Function)
        }

        pub(in super::super) fn namespace(self) -> Option<ScopeKey<'id>> {
            self.0
                .binding
                .and_then(|binding| binding.as_ref().entity.get_as::<NamespaceEntity>())
                .and_then(|ns| ns.scope.get())
                .map(ScopeKey)
        }

        pub(in super::super) fn binding_type(self) -> Option<TypeId<'id>> {
            self.0
                .binding
                .and_then(|binding| binding.as_ref().r#type.get())
                .map(Record::new)
        }

        pub(in super::super) fn functions(self) -> Option<FunctionRow<'id>> {
            self.0.functions.map(FunctionRow::Node)
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct New<'call, 'id>(Node<'id, NewExpr>, PhantomData<&'call ()>);

    impl<'id> New<'_, 'id> {
        pub(in super::super) fn location(&self) -> u32 {
            self.0.get().base_.location
        }

        pub(in super::super) fn global(&self) -> bool {
            self.0.get().global
        }

        pub(in super::super) fn is_array(&self) -> bool {
            !self.0.get().count.is_null()
        }

        pub(in super::super) fn implicit_alignment(&self) -> u32 {
            self.0.get().implicit_alignment.get()
        }

        pub(in super::super) fn clear_implicit_alignment(&self) {
            self.0.get().implicit_alignment.set(0);
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Operand<'id>(Option<Node<'id, Expr>>);

    pub(in super::super) struct Arguments<'slots, 'id> {
        slots: &'slots mut [Option<Node<'id, Expr>>],
        len: &'slots mut u32,
    }

    impl<'id> Arguments<'_, 'id> {
        pub(in super::super) fn len(&self) -> u32 {
            *self.len
        }

        pub(in super::super) fn at(&self, i: u32) -> Operand<'id> {
            Operand(self.slots[i as usize])
        }

        pub(in super::super) fn set(&mut self, i: u32, argument: Operand<'id>) {
            self.slots[i as usize] = argument.0;
        }

        pub(in super::super) fn shrink_one(&mut self) {
            *self.len = self.len.wrapping_sub(1);
        }

        #[inline(always)]
        fn as_nodes(&self) -> &[Option<Node<'id, Expr>>] {
            &self.slots[..*self.len as usize]
        }
    }

    pub(in super::super) struct Chosen<'id>(Candidate<'id>);

    impl<'id> Chosen<'id> {
        pub(in super::super) fn function(&self) -> Option<Function<'id>> {
            self.0.function.map(Function::Node)
        }
    }

    pub(in super::super) struct Overloads<'call, 'arena, 'id>(
        &'call Analyzer<'id>,
        PhantomData<&'arena ()>,
    );

    impl<'id> Overloads<'_, '_, 'id> {
        pub(in super::super) fn clear(&self) {
            self.0.overload_set_.clear();
        }

        pub(in super::super) fn push(&self, function: Function<'id>) -> Result<(), BadAlloc> {
            self.0.overload_set_.push(function.node())
        }

        pub(in super::super) fn resolve(
            &self,
            arguments: &Arguments<'_, 'id>,
            chosen: &mut Chosen<'id>,
        ) -> Result<Resolution, AnalyzerFailure> {
            let mut set = Vec::new();
            self.0.overload_set_.swap(&mut set);
            let guard = RestoreVec {
                slot: &self.0.overload_set_,
                saved: set,
            };
            self.0.resolve_nodes(
                arguments.as_nodes(),
                &guard.saved,
                None,
                &mut chosen.0,
                None,
                false,
            )
        }

        pub(in super::super) fn best(
            &self,
            arguments: &Arguments<'_, 'id>,
            location: u32,
        ) -> Result<Chosen<'id>, AnalyzerFailure> {
            let mut set = Vec::new();
            self.0.overload_set_.swap(&mut set);
            let guard = RestoreVec {
                slot: &self.0.overload_set_,
                saved: set,
            };
            let chosen = self.0.best_viable(
                arguments.as_nodes(),
                location,
                &guard.saved,
                None,
                true,
                (None, false),
            )?;
            Ok(Chosen(chosen))
        }

        pub(in super::super) fn best_fallback(
            &self,
            arguments: &mut Vec<Operand<'id>>,
            location: u32,
        ) -> Result<Chosen<'id>, AnalyzerFailure> {
            let mut set = Vec::new();
            self.0.overload_set_.swap(&mut set);
            let guard = RestoreVec {
                slot: &self.0.overload_set_,
                saved: set,
            };
            let mut stack = [None; 16];
            let mut heap = Vec::new();
            let nodes: &[Option<Node<'id, Expr>>] = if arguments.len() <= stack.len() {
                for (dst, src) in stack.iter_mut().zip(arguments.iter()) {
                    *dst = src.0;
                }
                &stack[..arguments.len()]
            } else {
                for src in arguments.iter() {
                    crate::compat::cpp_try!(crate::compat::vector::push(&mut heap, src.0));
                }
                &heap
            };
            let chosen =
                self.0
                    .best_viable(nodes, location, &guard.saved, None, true, (None, false))?;
            Ok(Chosen(chosen))
        }
    }

    pub(in super::super) struct Query<'call, 'arena, 'id> {
        analyzer: &'call Analyzer<'id>,
        scope: Option<ArenaNode<'id, Scope>>,
        _arena: PhantomData<&'arena ()>,
    }

    impl<'call, 'arena, 'id> Copy for Query<'call, 'arena, 'id> {}
    impl<'call, 'arena, 'id> Clone for Query<'call, 'arena, 'id> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<'call, 'arena, 'id> Query<'call, 'arena, 'id> {
        #[inline(always)]
        fn new(analyzer: &'call Analyzer<'id>, scope: Option<ArenaNode<'id, Scope>>) -> Self {
            Self {
                analyzer,
                scope,
                _arena: PhantomData,
            }
        }

        pub(in super::super) fn cxx17(&self) -> bool {
            self.analyzer.cxx17_.get()
        }

        pub(in super::super) fn cached_alignment(&self) -> Option<TypeId<'id>> {
            self.analyzer.alignment_type_.get().map(Record::new)
        }

        pub(in super::super) fn cache_alignment(&self, ty: TypeId<'id>) {
            self.analyzer.alignment_type_.set(Some(ty.get()));
        }

        pub(in super::super) fn global_scope(&self) -> ScopeKey<'id> {
            ScopeKey(req(self.analyzer.graph_.global.get()))
        }

        pub(in super::super) fn std_key(&self) -> Key<'id> {
            Record::new(req(self.analyzer.std_key_.get()))
        }

        pub(in super::super) fn new_array_key(&self) -> Key<'id> {
            Record::new(req(self.analyzer.new_array_key_.get()))
        }

        pub(in super::super) fn operator_key(
            &self,
            op: TokenKind,
        ) -> Result<Key<'id>, AnalyzerFailure> {
            Ok(Record::new(req(self.analyzer.operator_key(op)?)))
        }

        pub(in super::super) fn special_key(&self, s: &CStr) -> Result<Key<'id>, AnalyzerFailure> {
            Ok(Record::new(self.analyzer.special_key_ref(s)?))
        }

        pub(in super::super) fn qualified(
            &self,
            scope: ScopeKey<'id>,
            key: Key<'id>,
            filter: LookupFilter,
        ) -> Result<Lookup<'id>, AnalyzerFailure> {
            let found = self.analyzer.names_.qualified(scope.0, key.get(), filter)?;
            Ok(Lookup(found))
        }

        pub(in super::super) fn global(
            &self,
            key: Key<'id>,
        ) -> Result<Lookup<'id>, AnalyzerFailure> {
            let found = self.analyzer.global_allocation_functions(key.get())?;
            Ok(Lookup(found))
        }

        pub(in super::super) fn empty_lookup(&self) -> Lookup<'id> {
            Lookup(LookupResult::default())
        }

        pub(in super::super) fn lexical_limit(&self) -> bool {
            self.analyzer.lexical_limit_.get()
        }

        pub(in super::super) fn set_lexical_limit(&self, yes: bool) {
            self.analyzer.lexical_limit_.set(yes);
        }

        pub(in super::super) fn overloads(&self) -> Overloads<'call, 'arena, 'id> {
            Overloads(self.analyzer, PhantomData)
        }

        pub(in super::super) fn candidate(&self) -> Chosen<'id> {
            Chosen(Candidate::zeroed())
        }

        pub(in super::super) fn error(
            &self,
            location: u32,
            text: &'static CStr,
        ) -> AnalyzerFailure {
            Analyzer::error(self.analyzer, location, Message::new(text))
        }

        pub(in super::super) fn substitution_error(
            &self,
            location: u32,
            text: &'static CStr,
        ) -> Result<(), AnalyzerFailure> {
            Analyzer::substitution_error(self.analyzer, location, Message::new(text), false)?;
            Ok(())
        }

        pub(in super::super) fn check_not_deleted(
            &self,
            fun: Function<'id>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.check_not_deleted(fun.as_ref(), location)?;
            Ok(())
        }

        pub(in super::super) fn check_access(
            &self,
            fun: Function<'id>,
            found: Lookup<'id>,
            naming: Option<Class<'id>>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            Analyzer::check_function_access(
                self.analyzer,
                Some(fun.as_ref()),
                found.0.functions.map(ArenaNode::as_ref),
                naming.map(Record::get),
                None,
                self.scope.map(ArenaNode::as_ref),
                location,
            )
        }

        pub(in super::super) fn convert_arguments(
            &self,
            arguments: &Arguments<'_, 'id>,
            ty: TypeId<'id>,
            chosen: &Chosen<'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .convert_arguments(arguments.as_nodes(), ty.get(), Some(&chosen.0), 0)
        }

        pub(in super::super) fn instantiate_default(
            &self,
            fun: Function<'id>,
            index: u32,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .instantiate_default_argument(fun.node(), index)
        }

        pub(in super::super) fn odr_use(&self, fun: Function<'id>) -> Result<(), AnalyzerFailure> {
            match fun {
                Function::Node(node) => self.analyzer.odr_use_node(node, true, None),
                Function::Ref(r) => self.analyzer.odr_use_ref(r, true, None),
            }
        }

        pub(in super::super) fn mark_potentially_throwing(&self) {
            self.analyzer
                .potentially_throwing_
                .set(self.analyzer.potentially_throwing_.get().wrapping_add(1));
        }

        pub(in super::super) fn fundamental(&self, kind: FundamentalType) -> TypeId<'id> {
            Record::new(req(self.analyzer.types_.fundamental_ref(kind)))
        }

        pub(in super::super) fn pointer(
            &self,
            element: TypeId<'id>,
        ) -> Result<TypeId<'id>, AnalyzerFailure> {
            Ok(Record::new(self.analyzer.types_.pointer(element.get())?))
        }

        pub(in super::super) fn type_size(
            &self,
            ty: TypeId<'id>,
            bytes: &mut u64,
            align: &mut u64,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.type_size(ty.get(), bytes, align, 0)
        }

        pub(in super::super) fn target(&self) -> Target {
            self.analyzer.types_.target()
        }
    }

    impl<'a> Analyzer<'a> {
        pub(in super::super) fn alignment_type(&self) -> Result<Option<&'a Type>, AnalyzerFailure> {
            let query = Query::<'_, 'a, 'a>::new(self, None);
            Ok(aligned_allocation_cpp::alignment_type(query)?.map(Record::get))
        }

        pub(in super::super) fn note_allocation_alignment(
            &self,
            function: &'a FunctionEntity,
        ) -> Result<(), AnalyzerFailure> {
            let query = Query::<'_, 'a, 'a>::new(self, None);
            aligned_allocation_cpp::note_allocation_alignment(query, Function::Ref(function))
        }

        #[inline(never)]
        pub(super) fn allocation_function(
            &self,
            expr: Node<'a, NewExpr>,
            entity: Option<&'a ClassEntity>,
            slots: &mut [Option<Node<'a, Expr>>],
            len: &mut u32,
            scope: Option<ArenaNode<'a, Scope>>,
            bound: bool,
        ) -> Result<Option<GraphRef<'a, FunctionEntity>>, AnalyzerFailure> {
            let query = Query::<'_, 'a, 'a>::new(self, scope);
            let mut args = Arguments { slots, len };
            let found = aligned_allocation_cpp::allocation_function(
                query,
                New(expr, PhantomData),
                entity.map(Record::new),
                &mut args,
                bound,
            )?;
            Ok(found.map(|f| f.node().as_graph_ref()))
        }

        #[inline(never)]
        pub(in super::super) fn usual_deallocation(
            &self,
            functions: Option<ArenaNode<'a, FunctionList>>,
            object: Option<&'a Type>,
        ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
            let query = Query::<'_, 'a, 'a>::new(self, None);
            let found = aligned_allocation_cpp::usual_deallocation(
                query,
                functions.map(FunctionRow::Node),
                object.map(Record::new),
            )?;
            Ok(found.map(Function::node))
        }
    }
}

#[path = "analyzer_construction/constructor_plans.rs"]
mod constructor_plans;
#[path = "analyzer_construction/destruction.rs"]
mod destruction;
use destruction::is_object_pointer_type;
