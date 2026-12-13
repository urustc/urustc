#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_initializer_lists.cpp.
use super::analysis_records_h::{Candidate, Resolution};
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind};
use super::declaration_records_h::ConstructionKind;
use super::entity_records_h::{ClassEntity, Entity, NamespaceEntity};
use super::expression_facts_h::{
    ConversionDraft, ConversionForm, ConversionRank, ExprFacts, ValueCategory, kInitializerList,
};
use super::function_records_h::FunctionEntity;
use super::identifier_table_h::Identifier;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst, kVolatile};
use super::template_records_h::{TemplateRole, TypeList};
use crate::compat::arena_h::ArenaNode;
use crate::compat::byte_string::BorrowedCStr;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::reentrant::Slot;
use std::ptr;

struct SwapOverloadSet<'s, 'a> {
    slot: &'s Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    vec: Vec<ArenaNode<'a, FunctionEntity>>,
}

impl<'s, 'a> SwapOverloadSet<'s, 'a> {
    #[inline(always)]
    fn new(slot: &'s Slot<Vec<ArenaNode<'a, FunctionEntity>>>) -> Self {
        let mut vec = Vec::new();
        slot.swap(&mut vec);
        Self { slot, vec }
    }
}

impl Drop for SwapOverloadSet<'_, '_> {
    #[inline(always)]
    fn drop(&mut self) {
        self.slot.swap(&mut self.vec);
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn in_std(&self, entity: &Entity) -> bool {
        let std_key = self.std_key_.get().map_or(ptr::null(), ptr::from_ref);
        let mut scope = entity.owner.get();
        while let Some(owner) = scope {
            if owner.kind != ScopeKind::Namespace {
                break;
            }
            let Some(space) = owner.entity.get_as::<NamespaceEntity>() else {
                return false;
            };
            if space.base.name.get() == std_key {
                return owner.parent.ptr() == self.graph_.global.ptr();
            }
            if !space.is_inline.get() {
                return false;
            }
            scope = owner.parent.get();
        }
        false
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn is_initializer_list_template(&self, templ: Option<&'a ClassEntity>) -> bool {
        let key = self
            .initializer_list_key_
            .get()
            .map_or(ptr::null(), ptr::from_ref);
        templ.is_some_and(|templ| templ.base.name.get() == key && self.in_std(&templ.base))
    }

    pub(super) fn initializer_list_element<'t>(&self, ty: Option<&'t Type>) -> Option<&'t Type> {
        let ty = ty?;
        let object = if ty.is_reference() {
            ty.element_type().must()
        } else {
            ty
        };
        let ty = object.unqualified_type();
        if ty.kind != TypeKind::Class {
            return None;
        }
        let cls = ty.entity.get_as::<ClassEntity>().must();
        let facts = cls.templ.get()?;
        let key = self
            .initializer_list_key_
            .get()
            .map_or(ptr::null(), ptr::from_ref);
        if facts.role.get() != TemplateRole::Specialization
            || facts.argument_count() != 1
            || !facts
                .pattern
                .get()
                .is_some_and(|pattern| pattern.base.name.get() == key && self.in_std(&pattern.base))
        {
            return None;
        }
        facts.argument_types().and_then(|args| args[0])
    }

    #[cold]
    #[inline(never)]
    pub(super) fn deduce_list_elements(
        &self,
        p: &'a Type,
        list: Node<'a, BracedInitList>,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::expression_facts_h::{kBoundMember, kOverloadSet};
        let list = list.get();
        if list.elements.is_empty() {
            return Ok(true);
        }
        let parameter = p;
        let object = if parameter.is_reference() {
            parameter.element_type().must()
        } else {
            parameter
        };
        let array = (object.unqualified_type().kind == TypeKind::Array).then_some(object);
        let element = if let Some(array) = array {
            array.element_type()
        } else {
            self.initializer_list_element(Some(p))
        };
        let Some(element) = element else {
            return Ok(true);
        };
        if let Some(array) = array
            && !array.owner.is_null()
            && !crate::compat::cpp_try!(self.deduce_array_bound(
                array,
                u64::from(list.elements.len()),
                depth,
                arguments,
            ))
        {
            return Ok(false);
        }
        if !self.dependent_type(element) {
            return Ok(true);
        }
        for i in 0..list.elements.len() {
            let item = list.elements.as_slice()[i as usize].get().must();
            if item.kind == ExprKind::BracedInit {
                if !crate::compat::cpp_try!(self.deduce_list_elements(
                    element,
                    item.cast::<BracedInitList>(),
                    depth,
                    arguments,
                )) {
                    return Ok(false);
                }
                continue;
            }
            let Some(facts) = item.get().facts.get() else {
                return Ok(false);
            };
            if facts.flags() & kBoundMember != 0 {
                return Ok(false);
            }
            if facts.flags() & kOverloadSet != 0 {
                crate::compat::cpp_try!(self.deduce_overloaded(
                    element,
                    facts.functions(),
                    depth,
                    arguments,
                ));
            } else {
                let Some(arg_type) = facts.r#type.get() else {
                    return Ok(false);
                };
                if !crate::compat::cpp_try!(self.deduce_argument(
                    element,
                    arg_type,
                    facts.category(),
                    depth,
                    arguments,
                )) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn builtin_initializer_list(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        use super::entity_records_h::{EntityKind, VariableEntity};
        use super::fundamental_type_h::FundamentalType;
        use super::semantic_graph_h::BindingKind;
        use super::semantic_types_h::Access;
        let entity_ref = entity.as_ref();
        let element = self
            .initializer_list_element(entity_ref.base.r#type.get())
            .must();
        let owner = entity.get_same_link(|e| &e.base.owner);
        let label = entity_ref.label.as_cstr().map(BorrowedCStr::new);
        let scope = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Class,
            owner,
            owner,
            Some(entity.upcast()),
            label,
        ));
        entity.set_same_link(|e| &e.scope, Some(scope));
        Scope::set_dumped(scope.as_ref(), false);
        entity_ref.complete.set(true);
        entity_ref.not_aggregate.set(true);
        let qualified = crate::compat::cpp_try!(self.types_.qualified(element, kConst));
        let types: [&'a Type; 2] = [
            crate::compat::cpp_try!(self.types_.pointer(qualified)),
            self.types_.fundamental_ref(FundamentalType::LongInt).must(),
        ];
        for (i, type_entry) in types.iter().enumerate() {
            let key = crate::compat::cpp_try!(self.builtin_list_key(i as u32));
            let member = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                Some(key),
                Some(scope),
                Some(*type_entry),
            ));
            member.member.set(true);
            crate::compat::cpp_try!(self.add_data_member(
                entity,
                member.upcast::<Entity>(),
                0,
                false,
                0,
                false,
            ));
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Variable,
                member.as_ref().base.name.borrow(),
                Some(member.upcast::<Entity>()),
                Some(*type_entry),
            ));
            binding.set_same_link(|b| &b.declared_in, Some(scope));
            binding.access.set(Access::Public);
            crate::compat::cpp_try!(self.names_.declare(scope.as_ref(), binding));
        }
        if self.semantic() {
            crate::compat::cpp_try!(self.declare_destructor(entity, 0));
            crate::compat::cpp_try!(self.classify_copy_members(entity));
            crate::compat::cpp_try!(self.virtual_facts(entity, 0));
        }
        Ok(())
    }

    pub(super) fn builtin_list_key(&self, member: u32) -> Result<&'a Identifier, AnalyzerFailure> {
        if let Some(key) = self.builtin_list_keys_.at(member as usize) {
            return Ok(key);
        }
        let key = crate::compat::cpp_try!(self.special_key_ref(if member == 0 {
            c"<initializer_list __begin>"
        } else {
            c"<initializer_list __size>"
        }));
        self.builtin_list_keys_.set_at(member as usize, Some(key));
        Ok(key)
    }

    #[inline(never)]
    pub(super) fn builtin_list_class(&self, entity: Option<&'a ClassEntity>) -> bool {
        let Some(entity) = entity else {
            return false;
        };
        let element = self.initializer_list_element(entity.base.r#type.get());
        element.is_some()
            && entity
                .templ
                .get()
                .and_then(|facts| facts.pattern.get())
                .and_then(|pattern| pattern.templ.get())
                .is_some_and(|templ| templ.definition.is_null())
    }

    #[inline(never)]
    pub(super) fn initializer_list_sequence(
        &self,
        list: Node<'a, BracedInitList>,
        parameter: &'a Type,
        element: &'a Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if parameter.is_reference()
            && parameter.kind == TypeKind::LValueReference
            && parameter.element_type().must().cv & (kConst | kVolatile) != kConst
        {
            return Ok(false);
        }
        let mut sequence = ConversionDraft::zeroed();
        sequence.form = ConversionForm::Standard;
        sequence.rank = ConversionRank::Exact;
        let list_ref = list.get();
        for i in 0..list_ref.elements.len() {
            let item = list_ref.elements.as_slice()[i as usize].get().must();
            let mut step = ConversionDraft::zeroed();
            if if item.kind == ExprKind::BracedInit {
                !crate::compat::cpp_try!(self.list_sequence(
                    Some(item.cast::<BracedInitList>()),
                    element,
                    &mut step,
                ))
            } else {
                !crate::compat::cpp_try!(self.implicit_sequence(item, element, &mut step))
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
        sequence.constructor = None;
        sequence.array_list = false;
        sequence.argument = None;
        sequence.after = None;
        sequence.initializer_list = true;
        sequence.target = Some(parameter);
        sequence.result = Some(if parameter.is_reference() {
            parameter.element_type().must()
        } else {
            parameter.unqualified_type()
        });
        if parameter.is_reference() {
            sequence.form = ConversionForm::Reference;
            sequence.rvalue_reference = parameter.kind == TypeKind::RValueReference;
            sequence.temporary = true;
        }
        *out = sequence;
        Ok(true)
    }

    pub(super) fn initializer_list_constructor(&self, constructor: &'a FunctionEntity) -> bool {
        let ty = constructor.base.r#type.get().must().canonical_type();
        if ty.param_count() == 0
            || self
                .initializer_list_element(Some(ty.param_list()[0]))
                .is_none()
        {
            return false;
        }
        for i in 1..ty.param_count() {
            if !constructor
                .default_arguments_slice()
                .is_some_and(|defaults| !defaults[i as usize].is_null())
            {
                return false;
            }
        }
        true
    }

    pub(super) fn list_constructor_phase(
        &self,
        entity: Option<&'a ClassEntity>,
        list: Node<'a, BracedInitList>,
        set: &mut Vec<ArenaNode<'a, FunctionEntity>>,
        chosen: &mut Candidate<'a>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let arguments = [Some(list.upcast())];
        crate::compat::cpp_try!(self.constructor_candidates(
            entity,
            &arguments,
            ConstructionKind::CopyList,
            set,
        ));
        let mut kept = 0;
        let mut i = 0;
        while i < set.len() {
            let candidate = set[i];
            if self.initializer_list_constructor(candidate.as_ref()) {
                set[kept] = candidate;
                kept += 1;
            }
            i += 1;
        }
        set.truncate(kept);
        if set.is_empty() {
            return Ok(None);
        }
        let resolution = crate::compat::cpp_try!(
            self.resolve_nodes(&arguments, set, None, chosen, entity, false,)
        );
        if resolution == Resolution::Ambiguous {
            return Err(Self::error(
                self,
                list.base_.location,
                Message::new(c"an ambiguous initializer-list constructor (13.3.1.7)"),
            ));
        }
        Ok(if resolution == Resolution::Selected {
            chosen.function
        } else {
            None
        })
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn implementation_template(
        &self,
        name: &[u8],
        parameters: u32,
    ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
        let mut spelling = crate::compat::cpp_try!(
            crate::compat::byte_string::ByteString::from_bytes(b"__cppgm_")
        );
        crate::compat::cpp_try!(spelling.append(name));
        let key = crate::compat::cpp_try!(self.special_key_ref(spelling.as_c_str()));
        let entry = self.names_.find(self.graph_.global_ref().must(), key);
        let found = entry
            .and_then(|entry| entry.r#type)
            .and_then(|binding| binding.as_ref().entity.get_as::<ClassEntity>());
        let Some(found) = found else {
            return Ok(None);
        };
        let Some(templ) = found.templ.get() else {
            return Ok(None);
        };
        if templ.role.get() != TemplateRole::Template
            || templ.definition.is_null()
            || templ
                .head
                .get()
                .is_none_or(|head| head.parameter_count() != parameters)
        {
            return Ok(None);
        }
        Ok(Some(found))
    }

    pub(super) fn declared_initializer_list(
        &self,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        use super::lookup_h::{LookupFilter, LookupResult};
        let space = crate::compat::cpp_try!(self.names_.qualified(
            self.graph_.global_ref().must(),
            self.std_key_.get().must(),
            LookupFilter::Namespace,
        ));
        let found = if let Some(ns) = space
            .binding
            .and_then(|binding| binding.as_ref().entity.get_as::<NamespaceEntity>())
        {
            crate::compat::cpp_try!(self.names_.qualified(
                ns.scope.get().must(),
                self.initializer_list_key_.get().must(),
                LookupFilter::Elaborated,
            ))
        } else {
            LookupResult::default()
        };
        let templ = if let Some(binding) = found.binding
            && !found.ambiguous
        {
            binding
                .as_ref()
                .entity
                .handle()
                .and_then(|entity| entity.downcast::<ClassEntity>())
                .and_then(|cls| {
                    let facts = cls.get().templ.get()?;
                    let role = facts.role.get();
                    if role == TemplateRole::Template {
                        Some(cls)
                    } else if role == TemplateRole::Specialization || role == TemplateRole::Partial
                    {
                        facts.pattern.handle()
                    } else {
                        None
                    }
                })
                .map(|handle| self.arena_.own_graph(handle))
        } else {
            None
        };
        let Some(templ) = templ else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"std::initializer_list used without its declaration (8.5.4p2)"),
            ));
        };
        if !self.is_initializer_list_template(Some(templ.as_ref())) {
            return Err(Self::error(
                self,
                location,
                Message::new(c"std::initializer_list used without its declaration (8.5.4p2)"),
            ));
        }
        Ok(Some(templ))
    }

    pub(super) fn initializer_list_of(
        &self,
        element: &'a Type,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let templ = crate::compat::cpp_try!(self.declared_initializer_list(location)).must();
        let mut arguments = TypeList::new();
        crate::compat::cpp_try!(arguments.push(Some(element.unqualified_type())));
        let specialization = crate::compat::cpp_try!(
            self.class_specialization_node(templ, &arguments, location, true,)
        );
        Ok(specialization.and_then(|s| s.as_ref().base.r#type.get()))
    }

    #[inline(never)]
    pub(super) fn list_deduced_type(
        &self,
        specifiers: &super::declaration_records_h::Specifiers<'a>,
        declared: &'a Type,
        list: Node<'a, BracedInitList>,
        scope: Option<ArenaNode<'a, Scope>>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::analysis_records_h::BodyContext;
        use super::expression_facts_h::{kImplicit, kOverloadSet};
        let mut element: Option<&'a Type> = None;
        let list_ref = list.get();
        for i in 0..list_ref.elements.len() {
            let item = list_ref.elements.as_slice()[i as usize].get().must();
            if item.kind == ExprKind::BracedInit {
                continue;
            }
            let mut ty: Option<&'a Type>;
            let mut category = ValueCategory::PRValue;
            if self.semantic() && self.template_depth_.get() == 0 {
                let had_body = !self.body_.is_null();
                let saved_initializing = self.initializing_.get();
                let scope_node = scope.must();
                let facts = crate::compat::cpp_try!(
                    self.with_body_context_if_null(BodyContext::zeroed, || {
                        self.typed_value(Some(item), scope_node)
                    })
                );
                self.initializing_.set(saved_initializing);
                let Some(facts) = facts else {
                    return Ok(Some(declared));
                };
                if had_body && facts.flags() & kOverloadSet == 0 {
                    facts.or_flags(kImplicit);
                }
                ty = facts.r#type.get();
                category = facts.category();
            } else {
                ty = crate::compat::cpp_try!(self.decltype_type(Some(item), scope));
                if self.template_depth_.get() != 0 && ty.is_some_and(|t| self.dependent_type(t)) {
                    return Ok(ty);
                }
                if let Some(t) = ty {
                    if t.kind == TypeKind::LValueReference || item.kind == ExprKind::Id {
                        category = ValueCategory::LValue;
                    }
                    if t.is_reference() {
                        ty = t.element_type();
                    }
                }
            }
            let mut deduced = TypeList::new();
            crate::compat::cpp_try!(deduced.push(None));
            let Some(item_ty) = ty else {
                return Err(Self::error(
                    self,
                    item.location,
                    Message::new(
                        c"auto deduction from a braced-init-list's elements fails (7.1.6.4p6)",
                    ),
                ));
            };
            if !crate::compat::cpp_try!(self.deduce_argument(
                self.auto_placeholder_ref().must(),
                item_ty,
                category,
                0,
                &mut deduced,
            )) || deduced.as_slice()[0].is_none()
                || element.is_some_and(|el| {
                    deduced.as_slice()[0].must().canonical.ptr() != el.canonical.ptr()
                })
            {
                return Err(Self::error(
                    self,
                    item.location,
                    Message::new(
                        c"auto deduction from a braced-init-list's elements fails (7.1.6.4p6)",
                    ),
                ));
            }
            element = deduced.as_slice()[0];
        }
        let Some(element) = element else {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"auto deduced from a braced-init-list without an element that deduces U (7.1.6.4p6)",
                ),
            ));
        };
        let replacing = crate::compat::cpp_try!(self.initializer_list_of(element, location)).must();
        if let Some(previous) = self.auto_deduced_.get()
            && replacing.canonical.ptr() != previous.canonical.ptr()
        {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"auto deduced as different types by one declaration's declarators (7.1.6.4p7)",
                ),
            ));
        }
        self.auto_deduced_.set(Some(replacing));
        if specifiers.type_specifier.is_some() {
            crate::compat::cpp_try!(self.check_placeholder_constraint(
                specifiers.type_specifier,
                Some(replacing),
                || scope,
                location,
            ));
        }
        Ok(Some(crate::compat::cpp_try!(self.replaced_auto(
            declared,
            replacing,
            specifiers.cv,
        ))))
    }

    #[inline(never)]
    pub(super) fn initializer_list_object(
        &self,
        list: Node<'a, BracedInitList>,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let Some(array) = crate::compat::cpp_try!(self.initializer_list_array(list, ty, scope))
        else {
            return Ok(None);
        };
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            list.upcast(),
            Some(ty.unqualified_type()),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kInitializerList);
        facts.set_tagged_p2(|f| &f.data, Some(array));
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn initializer_list_array(
        &self,
        list: Node<'a, BracedInitList>,
        mut ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let element = self.initializer_list_element(Some(ty)).must();
        if ty.is_reference() {
            ty = ty.element_type().must();
        }
        let cls = ty.unqualified_type().entity.get_as::<ClassEntity>();
        if !crate::compat::cpp_try!(self.require_complete(cls)) {
            return Err(Self::error(
                self,
                list.base_.location,
                Message::new(c"std::initializer_list of an incomplete specialization"),
            ));
        }
        let qualified = crate::compat::cpp_try!(self.types_.qualified(element, kConst));
        let list_ref = list.get();
        let array = crate::compat::cpp_try!(self.types_.array(
            qualified,
            u64::from(list_ref.elements.len()),
            None,
        ));
        self.empty_list_epoch_
            .set(self.empty_list_epoch_.get().wrapping_add(1));
        let mut next = 0;
        while next < list_ref.elements.len() {
            let item = list_ref.elements.as_slice()[next as usize].get().must();
            let mut conversion = ConversionDraft::zeroed();
            if item.kind != ExprKind::BracedInit
                && super::aggregates_h::IsSubaggregate(element)
                && !item.facts.is_null()
                && !super::aggregates_h::InitializesSubaggregate(element, item)
                && !crate::compat::cpp_try!(self.subaggregate_conversion(
                    element,
                    item,
                    &mut conversion,
                ))
            {
                return Err(Self::error(
                    self,
                    item.location,
                    Message::new(
                        c"an initializer_list element that does not convert to its element type",
                    ),
                ));
            }
            crate::compat::cpp_try!(self.aggregate_element(
                Some(list),
                &mut next,
                element,
                Some(scope),
                true,
            ));
            if self.failed() {
                return Ok(None);
            }
        }
        Ok(Some(array))
    }

    #[inline(never)]
    pub(super) fn select_list_constructor(
        &self,
        entity: Option<&'a ClassEntity>,
        facts: Option<&'a ExprFacts>,
        list: Node<'a, BracedInitList>,
        kind: ConstructionKind,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let mut set = SwapOverloadSet::new(&self.overload_set_);
        set.vec.clear();
        let mut chosen = Candidate::zeroed();
        let found = crate::compat::cpp_try!(self.list_constructor_phase(
            entity,
            list,
            &mut set.vec,
            &mut chosen,
        ));
        drop(set);
        let Some(found) = found else {
            return Ok(None);
        };
        let entity_ref = entity.must();
        let Some(selected) = crate::compat::cpp_try!(self.inherited_specialization(
            entity_ref,
            Some(found),
            1,
            location,
        )) else {
            return Ok(None);
        };
        if kind == ConstructionKind::CopyList && selected.is_explicit.get() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"copy-list-initialization selects an explicit constructor"),
                false,
            ));
            return Ok(None);
        }
        let selected_ref = selected.as_ref();
        crate::compat::cpp_try!(self.check_not_deleted(selected_ref, location));
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(selected_ref),
            Some(entity_ref),
            self.expression_scope_.get().map(ArenaNode::as_ref),
            location,
            None,
        ));
        let parameter = selected_ref
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_list()[0];
        let Some(array) =
            crate::compat::cpp_try!(self.initializer_list_array(list, parameter, scope))
        else {
            return Ok(None);
        };
        let facts = facts.must();
        facts.or_flags(kInitializerList);
        self.arena_
            .own_ref(facts)
            .set_tagged_p2(|f| &f.data, Some(array));
        crate::compat::cpp_try!(self.odr_use_node(selected, true, None));
        if !selected_ref.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        Ok(Some(selected))
    }
}
