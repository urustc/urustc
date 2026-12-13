#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_bindings.cpp.
//! Decomposer retains its lexical lifetime and borrowed stationary graph identities.
use super::analyzer_h::{Analyzer, AnalyzerFailure, DeclaratorUse, Message};
use super::ast_declarations_h::SimpleDecl;
use super::ast_expressions_h::{CallExpr, Expr, ExprKind, IdExpr, MemberExpr, ParenExpr};
use super::ast_names_h::{Name, NameComponent, NameComponentKind, TemplateArgument};
use super::ast_types_h::{Initializer, InitializerKind};
use super::binding_records_h::{BindingEntity, Decomposition, DecompositionForm};
use super::conversions_h::{ClassOfRef, IsIntegralOrUnscopedEnum};
use super::declaration_records_h::{DeclaratorInfo, Specifiers};
use super::entity_records_h::{ClassEntity, Entity, EntityKind, NamespaceEntity, VariableEntity};
use super::expression_facts_h::{ValueCategory, kImplicit};
use super::function_records_h::{FunctionEntity, head_ref};
use super::fundamental_type_h::FundamentalType;
use super::lookup_h::LookupFilter;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{BindingKind, Scope};
use super::semantic_types_h::{Constant, Type, TypeKind, kConst};
use super::small_list_h::SmallList;
use super::template_records_h::TypeList;
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use std::ffi::CStr;
use std::ptr;

const kTupleSize: &CStr = c"tuple_size";
const kTupleElement: &CStr = c"tuple_element";

pub(super) struct Decomposer<'a, 'b> {
    pub(super) analyzer_: &'b Analyzer<'a>,
    pub(super) decl_: Node<'a, SimpleDecl>,
    pub(super) specifiers_: &'b Specifiers<'a>,
    pub(super) scope_: ArenaNode<'a, Scope>,
    pub(super) decomposition_: Option<ArenaNode<'a, Decomposition>>,
    pub(super) dependent_: bool,
}

impl<'a, 'b> Decomposer<'a, 'b> {
    #[inline(never)]
    pub(super) fn new(
        analyzer: &'b Analyzer<'a>,
        decl: Node<'a, SimpleDecl>,
        specifiers: &'b Specifiers<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Self {
        Self {
            analyzer_: analyzer,
            decl_: decl,
            specifiers_: specifiers,
            scope_: scope,
            decomposition_: None,
            dependent_: false,
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn structured_binding_declaration(
        &self,
        decl: Node<'a, SimpleDecl>,
        specifiers: &Specifiers<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let mut decomposer = Decomposer::new(self, decl, specifiers, scope);
        decomposer.run()
    }
}

impl<'a, 'b> Decomposer<'a, 'b> {
    #[inline(never)]
    pub(super) fn run(&mut self) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let decl = self.decl_.get();
        let specifiers = self.specifiers_;
        let location = decl.base_.location;
        if specifiers.r#type.map(ptr::from_ref)
            != analyzer.auto_placeholder_ref().map(ptr::from_ref)
            || specifiers.is_typedef
            || specifiers.is_constexpr
            || specifiers.is_inline
            || specifiers.is_extern
            || specifiers.is_friend
            || specifiers.is_virtual
            || specifiers.is_explicit
            || specifiers.is_mutable
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"a structured binding declaration's decl-specifiers are auto and cv-qualifiers (11.5p1)",
                ),
            ));
        }
        if analyzer
            .template_scope_
            .get()
            .is_some_and(|scope| scope == self.scope_)
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a structured binding declaration as a template declaration"),
            ));
        }
        let Some(e) = crate::compat::cpp_try!(self.object()) else {
            return Ok(());
        };
        if analyzer.failed() {
            return Ok(());
        }
        let d = crate::compat::cpp_try!(analyzer.arena_.alloc_zeroed_node::<Decomposition>());
        self.decomposition_ = Some(d);
        d.set_link(|dec| &dec.object, Some(e));
        let object_type = e.as_ref().base.r#type.get().must();
        let ty = if object_type.is_reference() {
            object_type.element_type().must()
        } else {
            object_type
        };
        d.set_link_ref(|dec| &dec.r#type, Some(ty));
        let count = decl.declarators.len().wrapping_sub(1);
        let binding_slots = crate::compat::cpp_try!(
            analyzer
                .arena_
                .alloc_zeroed_cell_array::<Link<BindingEntity>>(count as usize)
        );
        d.set_packed_cell_slice(|dec| &dec.bindings, binding_slots);
        crate::compat::cpp_try!(
            analyzer
                .graph_
                .set_decomposition(ptr::from_ref(&e.as_ref().base), d.as_ref())
        );
        if analyzer.template_depth_.get() != 0 && analyzer.dependent_type(ty) {
            d.set_form(DecompositionForm::Members);
            self.dependent_ = true;
            for i in 0..d.count() {
                crate::compat::cpp_try!(self.declare_binding(i, ty));
            }
            return Ok(());
        }
        if ty.kind == TypeKind::Array {
            d.set_form(DecompositionForm::Array);
            if ty.bound != u64::from(d.count()) {
                return Err(Analyzer::error(
                    analyzer,
                    location,
                    Message::new(
                        c"a structured binding of an array with as many names as elements (11.5p2)",
                    ),
                ));
            }
            let element_type = ty.element_type().must();
            for i in 0..d.count() {
                crate::compat::cpp_try!(self.declare_binding(i, element_type));
            }
            return Ok(());
        }
        let mut size = 0;
        if crate::compat::cpp_try!(self.tuple_size(&mut size)) {
            d.set_form(DecompositionForm::Tuple);
            if size != u64::from(d.count()) {
                return Err(Analyzer::error(
                    analyzer,
                    location,
                    Message::new(
                        c"a structured binding of a tuple-like type with std::tuple_size<E>::value names (11.5p3)",
                    ),
                ));
            }
            crate::compat::cpp_try!(self.bind_tuple());
            return Ok(());
        }
        d.set_form(DecompositionForm::Members);
        self.bind_members()
    }

    #[inline(never)]
    pub(super) fn object(
        &mut self,
    ) -> Result<Option<ArenaNode<'a, VariableEntity>>, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let decl = self.decl_.get();
        let s = self.specifiers_;
        let written = RefNode::from_ref(decl.declarators.get(0).must());
        let declarator = written.get().declarator.get().must();
        let key = declarator
            .get()
            .name
            .get()
            .must()
            .get()
            .last_component()
            .identifier()
            .must();
        let Some(initializer) = written.get().initializer.get() else {
            let found = crate::compat::cpp_try!(analyzer.names_.unqualified(
                self.scope_.as_ref(),
                key,
                LookupFilter::Ordinary,
            ));
            let Some(binding) = found
                .binding
                .filter(|binding| binding.kind == BindingKind::Variable)
            else {
                return Err(Analyzer::error(
                    analyzer,
                    decl.base_.location,
                    Message::new(c"a range-based for's structured binding without its object"),
                ));
            };
            self.dependent_ = binding.dependent();
            let variable = binding
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<VariableEntity>();
            variable.set_identity_link(|v| &v.base.name, None);
            return Ok(Some(variable));
        };
        let saved_auto = analyzer.auto_declarator_.get();
        analyzer.auto_declarator_.set(true);
        let mut info = crate::compat::cpp_try!(analyzer.declarator(
            Some(declarator.get()),
            s.r#type,
            self.scope_,
            decl.base_.location,
            Some(s),
            DeclaratorUse::Declaration,
        ));
        analyzer.auto_declarator_.set(saved_auto);
        let reference = info.r#type.must().is_reference();
        info.r#type = crate::compat::cpp_try!(analyzer.deduced_type(
            s,
            info.r#type.must(),
            Some(initializer),
            None,
            self.scope_,
            info.location,
            !reference,
        ));
        initializer
            .array_copy
            .set(!reference && info.r#type.must().kind == TypeKind::Array);
        let binding = crate::compat::cpp_try!(analyzer.declare_variable(
            s,
            &info,
            Some(initializer),
            self.scope_,
            info.location,
            false,
        ));
        analyzer.arena_.set_ast_ref_link_graph(
            written,
            |w| &w.declared,
            binding.map(ArenaNode::as_graph_ref),
        );
        let Some(binding) = binding else {
            return Ok(None);
        };
        self.dependent_ = binding.dependent();
        let variable = binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<VariableEntity>();
        variable.set_identity_link(|v| &v.base.name, None);
        Ok(Some(variable))
    }

    pub(super) fn declare_binding(
        &mut self,
        index: u32,
        ty: &'a Type,
    ) -> Result<ArenaNode<'a, BindingEntity>, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let d = self.decomposition_.must();
        let decl = self.decl_.get();
        let declarator = decl
            .declarators
            .get(index.wrapping_add(1))
            .must()
            .declarator
            .get()
            .must();
        let name = declarator
            .get()
            .name
            .get()
            .must()
            .get()
            .last_component()
            .identifier()
            .must();
        let location = declarator.location;
        let where_ = analyzer.declaration_scope_node(self.scope_);
        crate::compat::cpp_try!(analyzer.check_template_parameter_name(
            Some(self.scope_.as_ref()),
            Some(name),
            location,
        ));
        crate::compat::cpp_try!(analyzer.check_parameter_redeclaration(
            Some(name),
            where_.as_ref(),
            location,
        ));
        let entry = analyzer.names_.find(where_.as_ref(), name);
        if entry
            .and_then(|entry| entry.value)
            .is_some_and(|binding| !binding.invisible())
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a structured binding redeclares a name of its scope"),
            ));
        }
        let object = d.as_ref().object.get().must();
        let entity = crate::compat::cpp_try!(analyzer.new_entity_node::<BindingEntity>(
            EntityKind::Variable,
            Some(name),
            Some(where_),
            Some(ty),
        ));
        entity.base.defined.set(true);
        entity.base.is_static.set(object.is_static.get());
        entity
            .base
            .is_thread_local()
            .set(object.is_thread_local().get());
        entity
            .base
            .internal_linkage
            .set(object.internal_linkage.get());
        entity.set_link_ref(|b| &b.referenced, Some(ty));
        entity.set_link(|b| &b.decomposition, Some(d));
        entity.index.set(index);
        let binding = crate::compat::cpp_try!(analyzer.new_binding_node(
            BindingKind::Variable,
            Some(name),
            Some(entity.upcast().upcast()),
            Some(ty),
        ));
        Analyzer::print_in_node(self.scope_, binding);
        crate::compat::cpp_try!(Analyzer::declare_in(analyzer, where_, binding,));
        binding.set_dependent(self.dependent_);
        d.packed_cell_slice(|dec| &dec.bindings)
            .must()
            .set_graph(index as usize, Some(entity.as_graph_ref()));
        Ok(entity)
    }

    pub(super) fn data_member_class(
        &mut self,
        cls: &'a ClassEntity,
    ) -> Result<&'a ClassEntity, AnalyzerFailure> {
        let mut found: Option<&'a ClassEntity> = None;
        let mut pending = SmallList::<&'a ClassEntity, 8>::new();
        let mut seen = SmallList::<&'a ClassEntity, 16>::new();
        let mut seen_map = PointerMap::new();
        let mut first_visit = |next: &'a ClassEntity| -> Result<bool, BadAlloc> {
            if seen.len() < 16 {
                for i in 0..seen.len() {
                    if ptr::eq(seen[i], next) {
                        return Ok(false);
                    }
                }
                crate::compat::cpp_try!(seen.push(next));
                if seen.len() == 16 {
                    for i in 0..seen.len() {
                        crate::compat::cpp_try!(seen_map.set(ptr::from_ref(seen[i]).cast(), 0));
                    }
                }
                return Ok(true);
            }
            if seen_map.find(ptr::from_ref(next).cast()) != PointerMap::kMissing {
                return Ok(false);
            }
            crate::compat::cpp_try!(seen_map.set(ptr::from_ref(next).cast(), 0));
            Ok(true)
        };
        crate::compat::cpp_try!(first_visit(cls));
        crate::compat::cpp_try!(pending.push(cls));
        while let Some(current) = pending.pop() {
            let mut members = current.members.get();
            while let Some(member) = members {
                if !(member.variable.get().must().name.get().is_null() && member.bit_field.get()) {
                    if let Some(prev) = found
                        && !ptr::eq(prev, current)
                    {
                        return Err(Analyzer::error(
                            self.analyzer_,
                            self.decl_.base_.location,
                            Message::new(
                                c"a structured binding of a class whose non-static data members are of two classes (11.5p4)",
                            ),
                        ));
                    }
                    found = Some(current);
                    break;
                }
                members = member.next.get();
            }
            let mut bases = current.bases.get();
            while let Some(base) = bases {
                if let Some(next) = ClassOfRef(base.entity().r#type.get().must())
                    && crate::compat::cpp_try!(first_visit(next))
                {
                    crate::compat::cpp_try!(pending.push(next));
                }
                bases = base.next.get();
            }
        }
        Ok(found.unwrap_or(cls))
    }

    pub(super) fn bind_members(&mut self) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let decomposition = self.decomposition_.must().as_ref();
        let location = self.decl_.base_.location;
        let ty = decomposition.r#type.get().must();
        let class = ClassOfRef(ty);
        if class.is_none()
            || ty.kind != TypeKind::Class
            || !crate::compat::cpp_try!(analyzer.require_complete(class))
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"a structured binding of a type that is no array, tuple-like type or complete class (11.5)",
                ),
            ));
        }
        let cls = class.must();
        if cls.key.get() == TokenKind::KW_UNION {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a structured binding of a union (11.5p4)"),
            ));
        }
        let holder = crate::compat::cpp_try!(self.data_member_class(cls));
        if !ptr::eq(holder, cls) {
            if crate::compat::cpp_try!(analyzer.base_path_facts(holder, cls, location))
                & Analyzer::kBasePathCount
                > 1
            {
                return Err(Analyzer::error(
                    analyzer,
                    location,
                    Message::new(
                        c"a structured binding of the members of an ambiguous base class (11.5p4)",
                    ),
                ));
            }
            crate::compat::cpp_try!(Analyzer::check_base_access(
                analyzer,
                Some(cls),
                Some(holder),
                Some(self.scope_.as_ref()),
                location,
            ));
        }
        let mut members = 0u32;
        let mut member = holder.members.get();
        while let Some(current) = member {
            if !current.variable.get().must().name.get().is_null() {
                members = members.wrapping_add(1);
            } else if !current.bit_field.get() {
                return Err(Analyzer::error(
                    analyzer,
                    location,
                    Message::new(
                        c"a structured binding of a class with an anonymous union member (11.5p4)",
                    ),
                ));
            }
            member = current.next.get();
        }
        if members != decomposition.count() {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"a structured binding of a class with as many names as non-static data members (11.5p4)",
                ),
            ));
        }
        let mut index = 0u32;
        let holder_scope = holder.scope.get().must();
        member = holder.members.get();
        while let Some(current) = member {
            let entity = current.variable.handle().must();
            if let Some(member_name) = entity.get().name.borrow() {
                let variable = entity.cast::<VariableEntity>();
                let variable_view = variable.get();
                let own = crate::compat::cpp_try!(analyzer.names_.own(
                    holder_scope,
                    member_name,
                    LookupFilter::Ordinary,
                ));
                if let Some(binding) = own.binding {
                    crate::compat::cpp_try!(Analyzer::check_access(
                        analyzer,
                        Some(binding.as_ref()),
                        Some(cls),
                        Some(cls),
                        Some(self.scope_.as_ref()),
                        location,
                    ));
                }
                let declared = variable_view.base.r#type.get().must();
                let referenced = if declared.is_reference() {
                    declared
                } else {
                    crate::compat::cpp_try!(analyzer.types_.qualified(
                        declared,
                        ty.cv
                            & if variable_view.is_mutable.get() {
                                !kConst
                            } else {
                                0xff
                            },
                    ))
                };
                let binding = crate::compat::cpp_try!(self.declare_binding(index, referenced));
                binding.set_link_graph(|b| &b.member, Some(variable));
                index = index.wrapping_add(1);
            }
            member = current.next.get();
        }
        Ok(())
    }

    pub(super) fn std_class_template(
        &mut self,
        spelling: &CStr,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let space = crate::compat::cpp_try!(analyzer.names_.qualified(
            analyzer.graph_.global_ref().must(),
            analyzer.std_key_.get().must(),
            LookupFilter::Namespace,
        ));
        let Some(binding) = space.binding else {
            return Ok(None);
        };
        let Some(namespace) = binding.as_ref().entity.get_as::<NamespaceEntity>() else {
            return Ok(None);
        };
        let key = crate::compat::cpp_try!(analyzer.special_key_ref(spelling));
        let found = crate::compat::cpp_try!(analyzer.names_.qualified(
            namespace.scope.get().must(),
            key,
            LookupFilter::Elaborated,
        ));
        Ok(
            if let Some(binding) = found.binding
                && !found.ambiguous
            {
                Analyzer::class_template_node(binding.get_same_link(|b| &b.entity))
            } else {
                None
            },
        )
    }

    pub(super) fn tuple_size(&mut self, size: &mut u64) -> Result<bool, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let location = self.decl_.base_.location;
        let Some(templ) = crate::compat::cpp_try!(self.std_class_template(kTupleSize)) else {
            return Ok(false);
        };
        let mut arguments = TypeList::new();
        crate::compat::cpp_try!(arguments.push(self.decomposition_.must().as_ref().r#type.get()));
        let specialization = crate::compat::cpp_try!(
            analyzer.class_specialization_node(templ, &arguments, location, false)
        );
        let specialization = specialization.map(ArenaNode::as_ref);
        if specialization.is_none()
            || !crate::compat::cpp_try!(analyzer.require_complete(specialization))
        {
            return Ok(false);
        }
        let key = crate::compat::cpp_try!(analyzer.special_key_ref(c"value"));
        let found = crate::compat::cpp_try!(analyzer.names_.qualified(
            specialization.must().scope.get().must(),
            key,
            LookupFilter::Ordinary,
        ));
        let Some(binding) = found.binding else {
            return Ok(false);
        };
        let mut value = Constant::zero();
        let constant = if binding.kind == BindingKind::Variable
            && let Some(variable) = binding.as_ref().entity.get_as::<VariableEntity>()
            && crate::compat::cpp_try!(analyzer.variable_constant(variable, &mut value))
        {
            value
                .r#type
                .filter(|ty| IsIntegralOrUnscopedEnum(ty))
                .map(|_| &value)
        } else {
            None
        };
        let Some(constant) = constant else {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"std::tuple_size<E>::value is no integral constant expression (11.5p3)",
                ),
            ));
        };
        *size = constant.bits;
        Ok(true)
    }

    pub(super) fn tuple_element(&mut self, index: u64) -> Result<&'a Type, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let location = self.decl_.base_.location;
        let Some(templ) = crate::compat::cpp_try!(self.std_class_template(kTupleElement)) else {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"a tuple-like structured binding without std::tuple_element (11.5p3)",
                ),
            ));
        };
        let mut arguments = TypeList::new();
        let ty = analyzer
            .types_
            .fundamental_ref(FundamentalType::UnsignedLongInt)
            .must();
        let value = crate::compat::cpp_try!(analyzer.types_.value(ty, index));
        crate::compat::cpp_try!(arguments.push(Some(value)));
        crate::compat::cpp_try!(arguments.push(self.decomposition_.must().as_ref().r#type.get()));
        let specialization = crate::compat::cpp_try!(
            analyzer.class_specialization_node(templ, &arguments, location, true)
        );
        let specialization = specialization.map(ArenaNode::as_ref);
        if specialization.is_none()
            || !crate::compat::cpp_try!(analyzer.require_complete(specialization))
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"a tuple-like structured binding whose std::tuple_element<i, E> is incomplete (11.5p3)",
                ),
            ));
        }
        let key = crate::compat::cpp_try!(analyzer.special_key_ref(c"type"));
        let found = crate::compat::cpp_try!(analyzer.names_.qualified(
            specialization.must().scope.get().must(),
            key,
            LookupFilter::Ordinary,
        ));
        let Some(binding) = found
            .binding
            .filter(|binding| matches!(binding.kind, BindingKind::Type | BindingKind::TypeAlias))
        else {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"a tuple-like structured binding whose std::tuple_element<i, E> has no type (11.5p3)",
                ),
            ));
        };
        Ok(crate::compat::cpp_try!(analyzer.binding_type(binding.as_ref(), location)).must())
    }

    pub(super) fn tuple_get(&mut self, index: u64) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let decl = self.decl_.get();
        let location = decl.base_.location;
        let decomposition = self.decomposition_.must().as_ref();
        let e = decomposition.object.handle().must();
        let ty = decomposition.r#type.get().must();
        let get = crate::compat::cpp_try!(analyzer.special_key_ref(c"get"));
        let declarator = decl.declarators.get(0).must();
        let use_node = {
            let mut arena = analyzer.arena_.as_discard_arena();
            let mut use_ = crate::compat::cpp_try!(arena.alloc_zeroed::<IdExpr>());
            use_.sub_mut(|id| &id.base_).set(|e| &e.location, location);
            use_.sub_mut(|id| &id.base_).set(|e| &e.kind, ExprKind::Id);
            use_.set_ref(
                |id| &id.name,
                declarator.declarator.get().must().get().name.get(),
            );
            use_.publish_derived().upcast()
        };
        let used = crate::compat::cpp_try!(analyzer.new_facts_node(
            use_node,
            Some(ty),
            if e.get().base.r#type.get().must().kind == TypeKind::LValueReference {
                ValueCategory::LValue
            } else {
                ValueCategory::XValue
            },
        ));
        used.set_link_graph(|f| &f.entity, Some(e.upcast()));
        used.set_flags(kImplicit);
        let size_type = analyzer
            .types_
            .fundamental_ref(FundamentalType::UnsignedLongInt)
            .must();
        let inner = crate::compat::cpp_try!(analyzer.implicit_constant(size_type, index, location));
        let constant_expr = {
            let mut arena = analyzer.arena_.as_discard_arena();
            let mut constant = crate::compat::cpp_try!(
                arena.alloc_derived_with_child::<ParenExpr, Expr>(|p| &p.inner, inner)
            );
            constant
                .sub_mut(|p| &p.base_)
                .set(|e| &e.location, location);
            constant
                .sub_mut(|p| &p.base_)
                .set(|e| &e.kind, ExprKind::Paren);
            constant
                .sub_mut(|p| &p.base_)
                .set_link_ref(|e| &e.facts, inner.get().facts.get());
            constant.publish_derived().upcast()
        };
        let mut arguments = crate::compat::cpp_try!(
            analyzer
                .arena_
                .alloc_zeroed_draft_slice::<TemplateArgument>(1)
        );
        arguments.as_mut_slice()[0].set_child(|a| &a.expression, Some(constant_expr));
        let arguments = arguments.publish();
        let mut components =
            crate::compat::cpp_try!(analyzer.arena_.alloc_zeroed_draft_slice::<NameComponent>(1));
        components.as_mut_slice()[0].update_tagged_head(
            |c| &c.head,
            |h| {
                h.location = location;
                h.kind = NameComponentKind::Identifier;
                h.has_arguments = true;
            },
        );
        components.as_mut_slice()[0].set_tagged_a(|c| &c.head, Some(get));
        components.as_mut_slice()[0].set_list(|c| &c.arguments, arguments);
        let components = components.publish();
        let name = {
            let mut arena = analyzer.arena_.as_discard_arena();
            let mut name = crate::compat::cpp_try!(arena.alloc_zeroed::<Name>());
            name.set(|n| &n.location, location);
            name.set_list(|n| &n.components, components);
            name.publish_ref()
        };
        let mut member = false;
        let class = ClassOfRef(ty);
        if let Some(class) = class
            && crate::compat::cpp_try!(analyzer.require_complete(Some(class)))
            && let Some(class_scope) = class.scope.get()
        {
            let found = crate::compat::cpp_try!(analyzer.names_.qualified(
                class_scope,
                get,
                LookupFilter::Ordinary,
            ));
            let mut node = if found
                .binding
                .is_some_and(|binding| binding.kind == BindingKind::Function)
            {
                found.functions.map(|f| f.as_ref())
            } else {
                None
            };
            while let Some(entry) = node
                && !member
            {
                let binding = entry.binding.get().must();
                let function = binding.entity.get_as::<FunctionEntity>().must();
                let head = if function.templated.get() {
                    head_ref(function)
                } else {
                    None
                };
                member = head.is_some_and(|head| {
                    head.parameter_count() != 0 && head.parameter_list()[0].non_type.get()
                });
                node = entry.next.get();
            }
        }
        let call_node;

        let facts = if member {
            call_node = {
                let mut arena = analyzer.arena_.as_discard_arena();
                let mut call = crate::compat::cpp_try!(arena.alloc_zeroed::<CallExpr>());
                call.sub_mut(|c| &c.base_).set(|e| &e.location, location);
                call.sub_mut(|c| &c.base_).set(|e| &e.kind, ExprKind::Call);
                let mut access = crate::compat::cpp_try!(arena.alloc_zeroed::<MemberExpr>());
                access.sub_mut(|m| &m.base_).set(|e| &e.location, location);
                access
                    .sub_mut(|m| &m.base_)
                    .set(|e| &e.kind, ExprKind::Member);
                access.set(|m| &m.op, TokenKind::OP_DOT);
                access.set_link_node(|m| &m.base, Some(use_node));
                access.set_ref(|m| &m.member, Some(name));
                let access = access.publish_derived().upcast();
                call.set_link_node(|c| &c.callee, Some(access));
                call.set_opt_child_list_cell(|c| &c.arguments, ArenaSlice::empty());
                call.publish_derived()
            };
            crate::compat::cpp_try!(analyzer.typed(Some(call_node.upcast()), self.scope_))
        } else {
            call_node = {
                let mut arena = analyzer.arena_.as_discard_arena();
                let mut call = crate::compat::cpp_try!(arena.alloc_zeroed::<CallExpr>());
                call.sub_mut(|c| &c.base_).set(|e| &e.location, location);
                call.sub_mut(|c| &c.base_).set(|e| &e.kind, ExprKind::Call);
                let mut callee = crate::compat::cpp_try!(arena.alloc_zeroed::<IdExpr>());
                callee
                    .sub_mut(|id| &id.base_)
                    .set(|e| &e.location, location);
                callee
                    .sub_mut(|id| &id.base_)
                    .set(|e| &e.kind, ExprKind::Id);
                callee.set_ref(|id| &id.name, Some(name));
                let callee = callee.publish_derived().upcast();
                let operand =
                    crate::compat::cpp_try!(arena.copy_opt_child_slice(&[Some(use_node)]));
                call.set_link_node(|c| &c.callee, Some(callee));
                call.set_opt_child_list_cell(|c| &c.arguments, operand);
                call.publish_derived()
            };
            analyzer.expression_scope_.set(Some(self.scope_));
            analyzer.adl_functions_.clear();
            crate::compat::cpp_try!(analyzer.argument_dependent(
                call_node.get().arguments.as_nodes(),
                get,
                !self.dependent_,
            ));
            if analyzer.adl_functions_.is_empty() {
                return Err(Analyzer::error(
                    analyzer,
                    location,
                    Message::new(
                        c"no get function for a tuple-like structured binding (11.5p3: argument-dependent lookup)",
                    ),
                ));
            }
            let mut explicit_arguments = TypeList::new();
            let value = crate::compat::cpp_try!(analyzer.types_.value(size_type, index));
            crate::compat::cpp_try!(explicit_arguments.push(Some(value)));
            crate::compat::cpp_try!(
                analyzer
                    .explicit_arguments_
                    .with_frame(Some(explicit_arguments), || analyzer
                        .resolved_call(call_node, None, None, false, None, false, None),)
            )
        };
        let Some(facts) = facts else {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"no viable get function for a tuple-like structured binding (11.5p3)",
                ),
            ));
        };
        facts.or_flags(kImplicit);
        Ok(call_node.upcast())
    }

    pub(super) fn bind_tuple(&mut self) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let d = self.decomposition_.must();
        let decomposition = d.as_ref();
        for i in 0..decomposition.count() {
            let element = crate::compat::cpp_try!(self.tuple_element(u64::from(i)));
            if !analyzer.semantic() || analyzer.template_depth_.get() != 0 {
                crate::compat::cpp_try!(self.declare_binding(i, element));
                continue;
            }
            let call = crate::compat::cpp_try!(self.tuple_get(u64::from(i)));
            let rvalue = call.get().facts.get().must().category() != ValueCategory::LValue;
            let ty = if element.is_reference() {
                crate::compat::cpp_try!(analyzer.types_.reference(
                    element.element_type().must(),
                    rvalue && element.kind == TypeKind::RValueReference,
                ))
            } else {
                crate::compat::cpp_try!(analyzer.types_.reference(element, rvalue))
            };
            let initializer = {
                let mut arena = analyzer.arena_.as_discard_arena();
                let mut init = crate::compat::cpp_try!(arena.alloc_zeroed::<Initializer>());
                init.set(|init| &init.location, self.decl_.base_.location);
                init.set(|init| &init.kind, InitializerKind::Assign);
                init.set_child(|init| &init.expression, Some(call));
                init.publish_ref()
            };
            let name =
                RefNode::from_ref(self.decl_.get().declarators.get(i.wrapping_add(1)).must());
            let declarator = name.get().declarator.get().must();
            let mut info = DeclaratorInfo::zeroed();
            info.r#type = Some(ty);
            info.name = declarator.get().name.get();
            info.after = Some(self.scope_);
            info.location = declarator.location;
            let declared = crate::compat::cpp_try!(analyzer.declare_variable(
                self.specifiers_,
                &info,
                Some(initializer),
                self.scope_,
                info.location,
                true,
            ))
            .must();
            let Some(binding) = declared
                .get_same_link(|b| &b.entity)
                .and_then(|e| e.downcast::<VariableEntity>())
                .and_then(|v| v.downcast::<BindingEntity>())
            else {
                return Err(Analyzer::error(
                    analyzer,
                    info.location,
                    Message::new(c"a structured binding redeclares a name of its scope"),
                ));
            };
            binding.set_link(|b| &b.decomposition, Some(d));
            binding.index.set(i);
            binding.set_link_ref(|b| &b.referenced, Some(element));
            binding.set_link_ref_node(|b| &b.initializer, Some(initializer));
            analyzer.arena_.set_ast_ref_link_graph(
                name,
                |n| &n.declared,
                Some(declared.as_graph_ref()),
            );
            d.packed_cell_slice(|dec| &dec.bindings)
                .must()
                .set_graph(i as usize, Some(binding.as_graph_ref()));
        }
        Ok(())
    }
}
