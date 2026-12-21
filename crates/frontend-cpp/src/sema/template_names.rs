use super::analyzer_h::{AliasFact, Analyzer, AnalyzerFailure, EnclosingSpecializations};
use super::analyzer_keys_h::{PlaceholderKey, SpecializationKey};
use super::ast_expressions_h::{ExprKind, IdExpr};
use super::ast_names_h::{Name, NameComponentKind, TemplateArgument};
use super::ast_types_h::{DeclSpecKind, PackPosition};
use super::entity_records_h::{
    ClassEntity, Entity, EntityKind, IsPlaceholder, TemplateParameterEntity,
};
use super::identifier_table_h::Identifier;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind};
use super::small_list_h::SmallList;
use super::template_packs_h::kAnyDepth;
use super::template_records_h::{
    AliasTemplateEntity, ConstraintStatus, HasDefault, PackList, Substitution, TemplateHead,
    TemplateRole, TypeList,
};
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::arena_slice::{all_some_refs, refs_as_opt_refs};
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::{BadAlloc, vector};
use std::{ffi::c_void, ptr};

fn PointerWord(pointer: *const c_void) -> u64 {
    pointer.addr() as u64
}
const kShapeType: u64 = 0;
const kShapeValue: u64 = 1;
const kShapeTemplate: u64 = 2;
const kShapePack: u64 = 4;

#[derive(Clone, Copy)]
struct ExpandedParam<'a> {
    base: &'a TemplateParameterEntity,
    pack: bool,
    value_type: Option<&'a Type>,
}

enum HeadParams<'a, 'b> {
    Direct(&'a [&'a TemplateParameterEntity]),
    Expanded(&'b [ExpandedParam<'a>]),
}

impl<'a> HeadParams<'a, '_> {
    #[inline(always)]
    fn len(&self) -> u32 {
        match *self {
            Self::Direct(s) => s.len() as u32,
            Self::Expanded(s) => s.len() as u32,
        }
    }

    #[inline(always)]
    fn at(&self, idx: usize) -> ExpandedParam<'a> {
        match *self {
            Self::Direct(s) => {
                let p = s[idx];
                ExpandedParam {
                    base: p,
                    pack: p.pack.get(),
                    value_type: p.value_type.get(),
                }
            }
            Self::Expanded(s) => s[idx],
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn check_type_packs(
        &self,
        ty: Option<&'a Type>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(ty) = ty else {
            return Ok(());
        };
        if !self.dependent_type(ty) {
            return Ok(());
        }
        let mut packs = PackList::new();
        let mut bound = TypeList::new();
        crate::compat::cpp_try!(Self::unexpanded_packs(
            Some(ty),
            kAnyDepth,
            &mut packs,
            Some(&mut bound),
            true,
        ));
        if !packs.is_empty() || !bound.is_empty() {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"a declaration names a parameter pack it does not expand (14.5.3p5)",
                ),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn specialization_binding(
        &self,
        r#type: &'a Type,
        templ_node: ArenaNode<'a, Entity>,
    ) -> Result<ArenaNode<'a, Binding>, BadAlloc> {
        let bare = r#type.unqualified_type();
        if r#type.cv == 0
            && bare.kind == TypeKind::Class
            && let Some(facts) = bare.class_entity().and_then(|cls| cls.templ.get())
            && facts.role.get() == TemplateRole::Specialization
            && !facts.binding.is_null()
        {
            return Ok(self
                .types_
                .class_node(bare)
                .must()
                .get_same_link(|c| &c.templ)
                .must()
                .get_same_link(|f| &f.binding)
                .must());
        }
        let key_arguments = [Some(r#type)];
        let probe = SpecializationKey {
            primary: ptr::null(),
            arguments: KeySlice::from_slice(&key_arguments),
        };
        if let Some(found) = self.alias_specializations_.find_by(&probe) {
            return Ok(found);
        }
        let templ = templ_node.as_ref();
        let entity = crate::compat::cpp_try!(self.new_entity_node::<Entity>(
            EntityKind::Typedef,
            templ.name.borrow(),
            templ_node.get_same_link(|e| &e.owner),
            Some(r#type),
        ));
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::TypeAlias,
            templ.name.borrow(),
            Some(entity),
            Some(r#type),
        ));
        crate::semantic_graph_h::Binding::set_hidden(binding.as_ref(), true);
        entity.copy_same_link(|e| &e.owner, binding, |b| &b.declared_in);
        let copied_arguments = crate::compat::cpp_try!(self.arena_.copy_slice(&key_arguments));
        let key = SpecializationKey {
            primary: ptr::null(),
            arguments: KeySlice::from_slice(copied_arguments),
        };
        crate::compat::cpp_try!(self.alias_specializations_.insert(&key, &binding));
        Ok(binding)
    }

    pub(super) fn named_parameters(
        &self,
        r#type: Option<&'a Type>,
        depth: u32,
        named: &mut u64,
        opaque: &mut bool,
        level: u32,
    ) -> Result<(), AnalyzerFailure> {
        if *opaque || level > 256 {
            *opaque = true;
            return Ok(());
        }
        let Some(r#type) = r#type else {
            return Ok(());
        };
        let next = level.wrapping_add(1);
        match r#type.kind {
            TypeKind::TemplateParameter | TypeKind::TemplateTemplateParameter => {
                let parameter = r#type.entity.get_as::<TemplateParameterEntity>().must();
                if !parameter.expression.is_null() || !parameter.pending.is_null() {
                    *opaque = true;
                } else if let Some(qualifier) = parameter.qualifier.get() {
                    self.named_parameters(Some(qualifier), depth, named, opaque, next)?;
                } else if parameter.depth.get() as u32 == depth && parameter.index.get() < 64 {
                    *named |= 1u64 << parameter.index.get();
                }
            }
            TypeKind::Class => {
                let Some(facts) = r#type.class_entity().and_then(|cls| cls.templ.get()) else {
                    if self.dependent_type(r#type) {
                        *opaque = true;
                    }
                    return Ok(());
                };
                if facts.role.get() != TemplateRole::Specialization || !facts.dependent.get() {
                    if self.dependent_type(r#type) {
                        *opaque = true;
                    }
                    return Ok(());
                }
                if let Some(template_name) = facts
                    .pattern
                    .get()
                    .must()
                    .templ
                    .get()
                    .must()
                    .template_name
                    .get()
                {
                    self.named_parameters(
                        template_name.base.r#type.get(),
                        depth,
                        named,
                        opaque,
                        next,
                    )?;
                }
                for &arg in facts.argument_types().unwrap_or(&[]) {
                    self.named_parameters(arg, depth, named, opaque, next)?;
                }
            }
            TypeKind::Enum => {
                if self.dependent_type(r#type) {
                    *opaque = true;
                }
            }
            TypeKind::Array | TypeKind::Vector => {
                if !r#type.owner.is_null() {
                    *opaque = true;
                }
                self.named_parameters(r#type.element_type(), depth, named, opaque, next)?;
            }
            TypeKind::MemberPointer => {
                self.named_parameters(r#type.owner_type(), depth, named, opaque, next)?;
                self.named_parameters(r#type.element_type(), depth, named, opaque, next)?;
            }
            TypeKind::Pointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Mode => {
                self.named_parameters(r#type.element_type(), depth, named, opaque, next)?;
            }
            TypeKind::Expansion => {
                let mut packs = PackList::new();
                Self::unexpanded_packs(r#type.element_type(), depth, &mut packs, None, true)?;
                for &index in packs.as_slice() {
                    if index < 64 {
                        *named |= 1u64 << index;
                    }
                }
            }
            TypeKind::Function | TypeKind::Pack => {
                for &param in r#type.param_list() {
                    self.named_parameters(Some(param), depth, named, opaque, next)?;
                }
                if r#type.kind == TypeKind::Function {
                    self.named_parameters(r#type.element_type(), depth, named, opaque, next)?;
                    if let Some(owner) = r#type.owner_type() {
                        self.named_parameters(Some(owner), depth, named, opaque, next)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn synthesized_argument(
        &self,
        parameter: &'a TemplateParameterEntity,
        index: u32,
    ) -> Result<&'a Type, BadAlloc> {
        if parameter.template_template.get() {
            return self.synthesized_template(index);
        }
        if !parameter.non_type.get() {
            return self.synthesized_type(index);
        }
        while self.synthesized_values_.len() <= index as usize {
            let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
                EntityKind::TemplateParameter,
                None,
                None,
                None,
            ));
            entity.non_type.set(true);
            entity.depth.set(0x7fff);
            entity.index.set(self.synthesized_values_.len() as u16);
            entity.set_same_link(|p| &p.canonical, Some(entity));
            let ty = crate::compat::cpp_try!(
                self.types_
                    .named(TypeKind::TemplateParameter, entity.upcast())
            );
            entity.set_link_ref(|p| &p.base.r#type, Some(ty));
            crate::compat::cpp_try!(self.synthesized_values_.push(ty));
        }
        Ok(self.synthesized_values_.at(index as usize))
    }

    pub(super) fn synthesized_template(&self, index: u32) -> Result<&'a Type, BadAlloc> {
        while self.synthesized_templates_.len() <= index as usize {
            let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
                EntityKind::TemplateParameter,
                None,
                None,
                None,
            ));
            entity.template_template.set(true);
            entity.depth.set(0x7fff);
            entity.index.set(self.synthesized_templates_.len() as u16);
            entity.set_same_link(|p| &p.canonical, Some(entity));
            let ty = crate::compat::cpp_try!(
                self.types_
                    .named(TypeKind::TemplateTemplateParameter, entity.upcast(),)
            );
            entity.set_link_ref(|p| &p.base.r#type, Some(ty));
            crate::compat::cpp_try!(self.synthesized_templates_.push(ty));
        }
        Ok(self.synthesized_templates_.at(index as usize))
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn stand_in_template(
        &self,
        name: ArenaNode<'a, TemplateParameterEntity>,
    ) -> Result<ArenaNode<'a, ClassEntity>, BadAlloc> {
        let canonical = name.get_same_link(|p| &p.canonical).must();
        if let Some(stand_in) = canonical.get_same_link(|p| &p.stand_in) {
            return Ok(stand_in);
        }
        let entity = crate::compat::cpp_try!(self.new_class(
            super::token_kind_h::TokenKind::KW_STRUCT,
            canonical.as_ref().base.name.borrow(),
            self.graph_.global_node(),
        ));
        let facts =
            crate::compat::cpp_try!(self.class_template_facts(entity, TemplateRole::Template));
        facts.set_link(|f| &f.template_name, Some(canonical));
        canonical.set_same_link(|p| &p.stand_in, Some(entity));
        Ok(entity)
    }

    pub(super) fn alias_stand_in(
        &self,
        alias: ArenaNode<'a, AliasTemplateEntity>,
    ) -> Result<ArenaNode<'a, ClassEntity>, BadAlloc> {
        if let Some(stand_in) = alias.get_same_link(|a| &a.stand_in) {
            return Ok(stand_in);
        }
        let entity = crate::compat::cpp_try!(self.new_class(
            super::token_kind_h::TokenKind::KW_STRUCT,
            alias.as_ref().base.name.borrow(),
            alias.get_same_link(|a| &a.base.owner),
        ));
        crate::compat::cpp_try!(self.class_template_facts(entity, TemplateRole::Template))
            .as_ref()
            .alias_stand_in
            .set(true);
        crate::compat::cpp_try!(
            self.alias_index_
                .set(entity.as_ptr().cast(), self.alias_facts_.len() as u32)
        );
        crate::compat::cpp_try!(self.alias_facts_.push(AliasFact::Alias(alias)));
        alias.set_same_link(|a| &a.stand_in, Some(entity));
        Ok(entity)
    }

    pub(super) fn stand_in_alias(
        &self,
        templ: Option<&'a ClassEntity>,
    ) -> Option<ArenaNode<'a, AliasTemplateEntity>> {
        let templ = templ?;
        if !templ.templ.get().is_some_and(|t| t.alias_stand_in.get()) {
            return None;
        }
        let index = self.alias_index_.find(ptr::from_ref(templ).cast());
        match self.alias_facts_.at(index as usize) {
            AliasFact::Alias(alias) => Some(alias),
            AliasFact::Type(_) => unreachable!("stand-in template must map to alias template"),
        }
    }

    pub(super) fn aliased_of(&self, r#type: &Type) -> Option<&'a Type> {
        let class = r#type.class_entity()?;
        let facts = class.templ.get()?;
        if facts.role.get() != TemplateRole::Specialization {
            return None;
        }
        let pattern = facts.pattern.get()?;
        if !pattern.templ.get().is_some_and(|t| t.alias_stand_in.get()) {
            return None;
        }
        let index = self.alias_index_.find(ptr::from_ref(class).cast());
        if index == PointerMap::kMissing {
            return None;
        }
        match self.alias_facts_.at(index as usize) {
            AliasFact::Type(ty) => Some(ty),
            AliasFact::Alias(_) => super::analyzer_calls_cpp::missing_invariant(),
        }
    }

    #[inline(always)]
    pub(super) fn aliased_class_type(&self, r#type: &'a Type) -> Result<&'a Type, BadAlloc> {
        let Some(aliased) = self.aliased_of(r#type.unqualified_type()) else {
            return Ok(r#type);
        };
        let resolved = crate::compat::cpp_try!(self.aliased_type(aliased));
        self.types_.qualified(resolved, r#type.cv)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn positional_template_parameter(
        &self,
        depth: u32,
        index: u32,
        pack: bool,
        head: ArenaNode<'a, TemplateHead>,
    ) -> Result<ArenaNode<'a, TemplateParameterEntity>, BadAlloc> {
        let mut words = SmallList::<u64, 16>::new();
        crate::compat::cpp_try!(words.push((depth as u64) << 32 | index as u64));
        crate::compat::cpp_try!(words.push(if pack { 1 } else { 0 }));
        for &parameter in head.as_ref().parameter_list() {
            let kind = if parameter.template_template.get() {
                kShapeTemplate
            } else if parameter.non_type.get() {
                kShapeValue
            } else {
                kShapeType
            };
            crate::compat::cpp_try!(
                words.push(kind | if parameter.pack.get() { kShapePack } else { 0 })
            );
            if parameter.template_template.get() {
                crate::compat::cpp_try!(words.push(PointerWord(parameter.canonical.ptr().cast())));
            } else if parameter.non_type.get() {
                let value_type = parameter.value_type.get().must();
                crate::compat::cpp_try!(words.push(PointerWord(
                    ptr::from_ref(value_type.canonical_type()).cast()
                )));
            }
        }
        if let Some(found) = self.template_template_parameters_.find_by(words.as_slice()) {
            return Ok(found);
        }
        let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
            EntityKind::TemplateParameter,
            None,
            None,
            None,
        ));
        let entity_ref = entity.as_ref();
        entity_ref.template_template.set(true);
        entity_ref.pack.set(pack);
        entity_ref.depth.set(depth as u16);
        entity_ref.index.set(index as u16);
        entity.set_same_link(|e| &e.canonical, Some(entity));
        entity.set_same_link(|e| &e.template_head, Some(head));
        let ty = crate::compat::cpp_try!(
            self.types_
                .named(TypeKind::TemplateTemplateParameter, entity.upcast(),)
        );
        entity.set_link_ref(|e| &e.base.r#type, Some(ty));
        let copied_words = crate::compat::cpp_try!(self.arena_.copy_slice(words.as_slice()));
        let key = KeySlice::from_slice(copied_words);
        crate::compat::cpp_try!(self.template_template_parameters_.insert(&key, &entity));
        Ok(entity)
    }

    #[inline(never)]
    pub(super) fn template_shape(
        &self,
        parameters: &[&'a TemplateParameterEntity],
    ) -> Result<&'a Type, BadAlloc> {
        let mut elements = SmallList::<&'a Type, 4>::new();
        for &parameter in parameters {
            let mut positional = parameter.canonical.get().must().base.r#type.get().must();
            if parameter.non_type.get()
                && let Some(value_type) = parameter.value_type.get()
            {
                let pair = [positional, value_type.canonical_type()];
                positional = crate::compat::cpp_try!(self.types_.pack(&pair));
            }
            crate::compat::cpp_try!(elements.push(positional));
        }
        self.types_.pack(elements.as_slice())
    }

    #[inline(never)]
    pub(super) fn template_name_type(
        &self,
        binding_node: ArenaNode<'a, Binding>,
        injected: bool,
    ) -> Result<Option<&'a Type>, BadAlloc> {
        let binding = binding_node.as_ref();
        let entity = binding_node.get_same_link(|b| &b.entity);
        if binding.kind == BindingKind::TypeAlias {
            if let Some(entity) = entity
                && entity.kind() == EntityKind::AliasTemplate
            {
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.named(TypeKind::Template, entity)
                )));
            }
            return Ok(binding.r#type.get().filter(|ty| {
                ty.kind == TypeKind::Template || ty.kind == TypeKind::TemplateTemplateParameter
            }));
        }
        if binding.kind != BindingKind::Type {
            return Ok(None);
        }
        let Some(entity) = entity else {
            return Ok(None);
        };
        if let Some(parameter) = entity.downcast::<TemplateParameterEntity>() {
            return Ok(if parameter.template_template.get() {
                parameter.as_ref().base.r#type.get()
            } else {
                None
            });
        }
        let Some(cls) = entity.downcast::<ClassEntity>() else {
            return Ok(None);
        };
        let Some(facts_node) = cls.get_same_link(|c| &c.templ) else {
            return Ok(None);
        };
        let facts = facts_node.as_ref();
        if Self::IsStandIn(Some(cls.as_ref())) {
            return Ok(None);
        }
        let own_name = facts.role.get() == TemplateRole::Template
            && binding.declared_in.ptr() != cls.scope.ptr();
        if !own_name && !injected {
            return Ok(None);
        }
        let role = facts.role.get();
        let templ = if role == TemplateRole::Template {
            Some(cls)
        } else if role == TemplateRole::Specialization || role == TemplateRole::Partial {
            facts_node.get_same_link(|f| &f.pattern)
        } else {
            None
        };
        match templ {
            Some(templ) => Ok(Some(crate::compat::cpp_try!(
                self.types_.named(TypeKind::Template, templ.upcast())
            ))),
            None => Ok(None),
        }
    }

    pub(super) fn PlainTemplateTypeName<'t>(
        r#type: &'t super::ast_types_h::TypeId,
        expansion: &mut bool,
    ) -> Option<RefNode<'t, Name>> {
        let [spec] = r#type.specifiers.as_slice() else {
            return None;
        };
        if spec.kind != DeclSpecKind::Name {
            return None;
        }
        if let Some(declarator) = r#type.declarator.get() {
            let declarator = declarator.get();
            if !declarator.pointers.empty()
                || !declarator.name.is_null()
                || !declarator.nested.is_null()
                || !declarator.suffixes.empty()
            {
                return None;
            }
            if declarator.pack.get() != PackPosition::None {
                *expansion = true;
            }
        }
        let name = spec.name()?;
        // A type-only parsing context can imply typename on a qualified
        // default. Only a written typename rules out a template name.
        if name.get().typename_keyword.get() && !name.get().typename_implied.get() {
            return None;
        }
        let last = name.get().last_component();
        if last.kind != NameComponentKind::Identifier || last.has_arguments {
            return None;
        }
        Some(name)
    }

    pub(super) fn PlainTemplateName<'t>(
        argument: &'t TemplateArgument,
        expansion: &mut bool,
    ) -> Option<RefNode<'t, Name>> {
        *expansion = argument.pack;
        if let Some(r#type) = argument.r#type.get() {
            return Self::PlainTemplateTypeName(r#type.get(), expansion);
        }
        // Kind Id exactly, as the C++ tests: a concept-id (kind Concept)
        // shares IdExpr's record and names no template.
        let id = argument
            .expression
            .get()
            .filter(|expr| expr.kind == ExprKind::Id)
            .and_then(|expr| expr.downcast::<IdExpr>())?;
        let name = id.get().name.get()?;
        let last = name.get().last_component();
        if last.kind != NameComponentKind::Identifier || last.has_arguments {
            return None;
        }
        Some(name)
    }

    pub(super) fn TemplateHeadOf(templ: Option<&Type>) -> Option<&TemplateHead> {
        let templ = templ?;
        if templ.kind == TypeKind::Template {
            if let Some(alias) = templ.entity.get_as::<AliasTemplateEntity>() {
                return alias.head.get();
            }
            return templ
                .entity
                .get_as::<ClassEntity>()
                .and_then(|cls| cls.templ.get())
                .and_then(|facts| facts.head.get());
        }
        templ
            .entity
            .get_as::<TemplateParameterEntity>()
            .and_then(|param| param.template_head.get())
    }

    pub(super) fn template_head_packs(
        &self,
        head: &'a TemplateHead,
        bound: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, 0));
        let mut parameters = PackList::new();
        for &parameter in head.parameter_list() {
            if parameter.pack.get() {
                continue;
            }
            if parameter.template_template.get()
                && let Some(nested) = parameter.template_head.get()
            {
                crate::compat::cpp_try!(self.template_head_packs(nested, bound));
            } else if let Some(value_type) = parameter.value_type.get() {
                crate::compat::cpp_try!(Self::unexpanded_packs(
                    Some(value_type),
                    kAnyDepth,
                    &mut parameters,
                    Some(bound),
                    true,
                ));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn matched_template_pack(
        &self,
        parameter: &'a TemplateParameterEntity,
        given: &[Option<&'a Type>],
        earlier: &TypeList<'a>,
        fatal: bool,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut bound = TypeList::new();
        crate::compat::cpp_try!(
            self.template_head_packs(parameter.template_head.get().must(), &mut bound,)
        );
        let mut concrete = given
            .iter()
            .all(|arg| arg.is_some_and(|ty| ty.kind != TypeKind::Expansion));
        for &item in bound.as_slice() {
            let pack = item.must().element_type().must();
            concrete = concrete
                && pack
                    .param_list()
                    .iter()
                    .all(|ty| ty.kind != TypeKind::Expansion);
        }
        if !bound.is_empty() && concrete && Self::BoundLength(&bound) != given.len() as i32 {
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"a template template-parameter expansion with a different number of arguments",
                    ),
                ));
            }
            return Ok(None);
        }
        let mut elements = SmallList::<&'a Type, 4>::new();
        for (i, &arg) in given.iter().enumerate() {
            let selection = Substitution {
                depth: parameter.depth.get() as u32,
                arguments: earlier.as_slice(),
                elements: &[],
                bound_element: Some(i as u32),
            };
            let Some(element) = crate::compat::cpp_try!(self.matched_template_element(
                parameter,
                arg,
                fatal,
                location,
                Some(&selection),
            )) else {
                return Ok(None);
            };
            crate::compat::cpp_try!(elements.push(element));
        }
        Ok(Some(crate::compat::cpp_try!(
            self.types_.pack(elements.as_slice())
        )))
    }

    #[inline(never)]
    pub(super) fn template_parameters_match(
        &self,
        p: &'a TemplateParameterEntity,
        a: &'a TemplateParameterEntity,
        selection: Option<&Substitution<'_, 'a>>,
        match_argument: bool,
    ) -> Result<bool, AnalyzerFailure> {
        self.template_parameters_match_with_type(
            p,
            p.value_type.get(),
            a,
            selection,
            match_argument,
        )
    }

    fn template_parameters_match_with_type(
        &self,
        p: &'a TemplateParameterEntity,
        p_value_type: Option<&'a Type>,
        a: &'a TemplateParameterEntity,
        selection: Option<&Substitution<'_, 'a>>,
        match_argument: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if p.template_template.get() != a.template_template.get()
            || p.non_type.get() != a.non_type.get()
        {
            return Ok(false);
        }
        if p.template_template.get() {
            let (Some(p_head), Some(a_head)) = (p.template_head.get(), a.template_head.get())
            else {
                return Ok(true);
            };
            return self.template_heads_match(p_head, a_head, selection, match_argument);
        }
        if !p.non_type.get() {
            return Ok(true);
        }
        let first = match selection {
            None => p_value_type,
            Some(sel) => crate::compat::cpp_try!(self.substitute(p_value_type, sel)),
        };
        let Some(first) = first else {
            return Ok(false);
        };
        let first = first.canonical_type();
        let second = a.value_type.get().must().canonical_type();
        if ptr::eq(first, second) {
            return Ok(true);
        }
        let own_type_parameter = |r#type: &Type, depth: u32| {
            r#type.kind == TypeKind::TemplateParameter
                && r#type.cv == 0
                && r#type
                    .entity
                    .get_as::<TemplateParameterEntity>()
                    .is_some_and(|entity| {
                        !IsPlaceholder(entity)
                            && entity.depth.get() as u32 == depth
                            && !entity.non_type.get()
                    })
        };
        if own_type_parameter(first, p.depth.get() as u32)
            != own_type_parameter(second, a.depth.get() as u32)
        {
            return Ok(true);
        }
        if first.kind != TypeKind::TemplateParameter
            || second.kind != TypeKind::TemplateParameter
            || first.cv != second.cv
        {
            return Ok(false);
        }
        let x = first.entity.get_as::<TemplateParameterEntity>().must();
        let y = second.entity.get_as::<TemplateParameterEntity>().must();
        Ok(!IsPlaceholder(x)
            && !IsPlaceholder(y)
            && x.depth.get() == p.depth.get()
            && y.depth.get() == a.depth.get()
            && x.index.get() == y.index.get()
            && x.non_type.get() == y.non_type.get()
            && x.pack.get() == y.pack.get())
    }

    #[inline(never)]
    pub(super) fn template_heads_match(
        &self,
        parameter: &'a TemplateHead,
        argument: &'a TemplateHead,
        selection: Option<&Substitution<'_, 'a>>,
        match_argument: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut expanded = Vec::<ExpandedParam<'a>>::new();
        let mut changed = false;
        let param_list = parameter.parameter_list();
        for (i, &p) in param_list.iter().enumerate() {
            let mut packs = PackList::new();
            let mut bound = TypeList::new();
            if p.pack.get() && p.non_type.get() {
                crate::compat::cpp_try!(Self::unexpanded_packs(
                    p.value_type.get(),
                    kAnyDepth,
                    &mut packs,
                    Some(&mut bound),
                    true,
                ));
            }
            if bound.is_empty() {
                if changed {
                    crate::compat::cpp_try!(vector::push(
                        &mut expanded,
                        ExpandedParam {
                            base: p,
                            pack: p.pack.get(),
                            value_type: p.value_type.get(),
                        },
                    ));
                }
                continue;
            }
            if !changed {
                for &earlier in &param_list[..i] {
                    crate::compat::cpp_try!(vector::push(
                        &mut expanded,
                        ExpandedParam {
                            base: earlier,
                            pack: earlier.pack.get(),
                            value_type: earlier.value_type.get(),
                        },
                    ));
                }
            }
            let mut types = TypeList::new();
            let pattern = crate::compat::cpp_try!(self.types_.expansion(p.value_type.get().must()));
            let pattern_slice = [Some(pattern)];
            crate::compat::cpp_try!(self.substitute_list(
                &pattern_slice,
                &Substitution {
                    depth: p.depth.get() as u32,
                    arguments: &[],
                    elements: &[],
                    bound_element: None,
                },
                &mut types,
            ));
            for &ty in types.as_slice() {
                if ty.is_none_or(|ty| ty.kind == TypeKind::Expansion) {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(
                    &mut expanded,
                    ExpandedParam {
                        base: p,
                        pack: false,
                        value_type: ty,
                    },
                ));
            }
            changed = true;
        }
        let params = if changed {
            HeadParams::Expanded(expanded.as_slice())
        } else {
            HeadParams::Direct(param_list)
        };
        self.match_head_params(params, argument, selection, match_argument)
    }

    fn match_head_params(
        &self,
        params: HeadParams<'a, '_>,
        argument: &'a TemplateHead,
        selection: Option<&Substitution<'_, 'a>>,
        match_argument: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let param_count = params.len();
        let mut next = 0u32;
        let mut i = 0u32;
        let arg_list = argument.parameter_list();
        let arg_count = argument.parameter_count();
        while i < arg_count {
            let argument_parameter = arg_list[i as usize];
            let flexible = match_argument
                && self.cxx17_.get()
                && argument_parameter.pack.get()
                && i + 1 == arg_count;
            if next == param_count {
                if !match_argument {
                    return Ok(false);
                }
                while i < arg_count {
                    if !HasDefault(argument, i)
                        && !(self.cxx17_.get()
                            && arg_list[i as usize].pack.get()
                            && i + 1 == arg_count)
                    {
                        return Ok(false);
                    }
                    i += 1;
                }
                return Ok(true);
            }
            let p = params.at(next as usize);
            let parameter_view = p.base;
            let mut matching = crate::compat::cpp_try!(self.template_parameters_match_with_type(
                parameter_view,
                p.value_type,
                argument_parameter,
                selection,
                match_argument,
            ));
            if !matching
                && parameter_view.non_type.get()
                && argument_parameter.non_type.get()
                && !parameter_view.template_template.get()
                && !argument_parameter.template_template.get()
            {
                let mut corresponding = TypeList::new();
                for &corresponding_parameter in arg_list {
                    let canonical = corresponding_parameter.canonical.get().must();
                    crate::compat::cpp_try!(corresponding.push(canonical.base.r#type.get()));
                }
                let ty = match selection {
                    None => p.value_type,
                    Some(sel) => crate::compat::cpp_try!(self.substitute(p.value_type, sel)),
                };
                let rebound = match ty {
                    None => None,
                    Some(ty) => crate::compat::cpp_try!(self.substitute(
                        Some(ty),
                        &Substitution {
                            depth: parameter_view.depth.get() as u32,
                            arguments: corresponding.as_slice(),
                            elements: &[],
                            bound_element: None,
                        },
                    )),
                };
                matching = rebound.is_some_and(|rebound| {
                    ptr::eq(
                        rebound.canonical_type(),
                        argument_parameter.value_type.get().must().canonical_type(),
                    )
                });
            }
            if !matching || (argument_parameter.pack.get() && !p.pack && !flexible) {
                return Ok(false);
            }
            if !p.pack {
                next = next.wrapping_add(1);
                if flexible {
                    continue;
                }
            }
            i += 1;
        }
        Ok(next == param_count
            || (next.wrapping_add(1) == param_count && params.at(next as usize).pack))
    }

    #[inline(never)]
    pub(super) fn dependent_template_name(
        &self,
        qualifier: &'a Type,
        name: &'a Identifier,
    ) -> Result<&'a Type, BadAlloc> {
        let key = PlaceholderKey { qualifier, name };
        if let Some(found) = self.template_name_placeholders_.find(&key) {
            return Ok(found.as_ref().base.r#type.get().must());
        }
        let canonical_qualifier = qualifier.canonical_type();
        let canonical = if !ptr::eq(canonical_qualifier, qualifier) {
            let dep_ty =
                crate::compat::cpp_try!(self.dependent_template_name(canonical_qualifier, name));
            self.types_.template_param_node(dep_ty)
        } else {
            None
        };
        let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
            EntityKind::TemplateParameter,
            Some(name),
            None,
            None,
        ));
        entity.as_ref().template_template.set(true);
        entity.set_link_ref(|e| &e.qualifier, Some(qualifier));
        if let Some(canonical) = canonical {
            entity.set_same_link(|e| &e.canonical, Some(canonical));
        } else {
            entity.set_same_link(|e| &e.canonical, Some(entity));
        }
        let ty = crate::compat::cpp_try!(
            self.types_
                .named(TypeKind::TemplateTemplateParameter, entity.upcast(),)
        );
        entity.set_link_ref(|e| &e.base.r#type, Some(ty));
        crate::compat::cpp_try!(self.template_name_placeholders_.insert(&key, &entity));
        Ok(ty)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn EnclosingTemplateLists(qualifier: Option<&Scope>) -> u32 {
        let mut lists = 0u32;
        let mut current = qualifier;
        while let Some(scope) = current
            && (scope.kind == ScopeKind::Class || scope.kind == ScopeKind::TemplateParameters)
        {
            if scope.kind == ScopeKind::Class
                && let Some(cls) = scope.entity.get_as::<ClassEntity>()
                && let Some(facts) = cls.templ.get()
                && (facts.role.get() == TemplateRole::Template
                    || facts.role.get() == TemplateRole::Partial)
            {
                lists = lists.wrapping_add(1);
            }
            current = scope.parent.get();
        }
        lists
    }

    pub(super) fn MemberTemplateLists(qualifier: Option<&Scope>, scope: Option<&Scope>) -> bool {
        let mut lists = 0u32;
        let mut current = scope;
        while let Some(s) = current
            && s.kind == ScopeKind::TemplateParameters
        {
            lists = lists.wrapping_add(1);
            current = s.parent.get();
        }
        lists > Self::EnclosingTemplateLists(qualifier)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn member_template_frame(
        &self,
        function: ArenaNode<'a, super::function_records_h::FunctionEntity>,
        definition_node: ArenaNode<'a, super::function_records_h::FunctionEntity>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let definition = definition_node.as_ref();
        let owner_node = function.get_same_link(|f| &f.base.owner).must();
        let cls_node = owner_node
            .get_same_link(|s| &s.entity)
            .must()
            .cast::<ClassEntity>();
        let cls = cls_node.as_ref();
        let args = function
            .as_ref()
            .templ
            .get()
            .map_or(&[][..], |t| t.argument_list());
        let count = definition
            .templ
            .get()
            .and_then(|t| t.head.get())
            .must()
            .parameter_count() as usize;
        let cls_scope = cls_node.get_same_link(|c| &c.scope).must();
        self.outside_frames(
            definition_node.get_same_link(|f| &f.template_parameters),
            refs_as_opt_refs(&args[..count]),
            cls,
            cls_scope,
            definition.scope.get().must().parent.get(),
        )
    }

    #[inline(never)]
    pub(super) fn outside_frames(
        &self,
        own: Option<ArenaNode<'a, Scope>>,
        arguments: &[Option<&'a Type>],
        cls: &'a ClassEntity,
        scope: ArenaNode<'a, Scope>,
        bridge: Option<&'a Scope>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let mut headers = SmallList::<ArenaNode<'a, Scope>, 4>::new();
        let mut header = if !arguments.is_empty() {
            own.must().get_same_link(|s| &s.parent)
        } else {
            own
        };
        while let Some(h) = header
            && h.as_ref().kind == ScopeKind::TemplateParameters
        {
            crate::compat::cpp_try!(headers.push(h).map_err(AnalyzerFailure::Allocation));
            header = h.get_same_link(|s| &s.parent);
        }
        let mut enclosing = EnclosingSpecializations::new();
        crate::compat::cpp_try!(
            Self::enclosing_specializations(Some(cls), &mut enclosing)
                .map_err(AnalyzerFailure::Allocation)
        );
        let mut frame_node: Option<ArenaNode<'a, Scope>> = None;
        let lists = headers.len().min(enclosing.len());
        let mut k = lists;
        while k != 0 {
            k -= 1;
            let given = self.enclosing_arguments(enclosing[k]);
            let parent = frame_node.unwrap_or(scope);
            let next = crate::compat::cpp_try!(
                self.instantiation_frame(headers[k], given, parent, bridge, None,)
            );
            super::semantic_graph_h::Scope::set_bridge(next.as_ref(), true);
            frame_node = Some(next);
        }
        if !arguments.is_empty() {
            let parent = frame_node.unwrap_or(scope);
            let next = crate::compat::cpp_try!(self.instantiation_frame(
                own.must(),
                arguments,
                parent,
                bridge,
                None,
            ));
            super::semantic_graph_h::Scope::set_bridge(next.as_ref(), true);
            frame_node = Some(next);
        }
        Ok(frame_node.must())
    }

    pub(super) fn enclosing_arguments(
        &self,
        facts: &'a super::template_records_h::ClassTemplateFacts,
    ) -> &'a [Option<&'a Type>] {
        if let Some(partial) = facts.partial.get()
            && partial
                .templ
                .get()
                .is_some_and(|t| t.role.get() == TemplateRole::Partial)
        {
            let found = self
                .partial_deduced_index_
                .find(ptr::from_ref(facts).cast());
            if found != PointerMap::kMissing {
                return self.partial_deduced_.at(found as usize);
            }
        }
        facts.argument_types().unwrap_or(&[])
    }

    pub(super) fn enclosing_specializations(
        cls: Option<&'a ClassEntity>,
        out: &mut EnclosingSpecializations<'a>,
    ) -> Result<(), BadAlloc> {
        let mut current = cls;
        while let Some(c) = current
            && let Some(facts) = c.templ.get()
        {
            if facts.role.get() == TemplateRole::Specialization {
                crate::compat::cpp_try!(out.push(facts));
                let owner = facts.pattern.get().and_then(|p| p.base.owner.get());
                current = if let Some(owner) = owner
                    && owner.kind == ScopeKind::Class
                {
                    owner.entity.get_as::<ClassEntity>()
                } else {
                    None
                };
            } else if facts.role.get() == TemplateRole::MemberInstance {
                current = facts.enclosing.get();
            } else {
                break;
            }
        }
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn deduce_stand_in(
        &self,
        pattern: &'a super::template_records_h::ClassTemplateFacts,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        #[allow(non_snake_case)]
        let Allocation = AnalyzerFailure::Allocation;
        let Some(actual) = a.class_entity().and_then(|cls| cls.templ.get()) else {
            return Ok(false);
        };
        if actual.role.get() != TemplateRole::Specialization {
            return Ok(false);
        }
        let name = pattern
            .pattern
            .get()
            .must()
            .templ
            .get()
            .must()
            .template_name
            .get()
            .must();
        let templ = if Self::IsStandIn(actual.pattern.get()) {
            actual
                .pattern
                .get()
                .must()
                .templ
                .get()
                .must()
                .template_name
                .get()
                .must()
                .base
                .r#type
                .get()
                .must()
        } else {
            let pat = actual.pattern.get().must();
            let pat_node = self.types_.class_node(pat.base.r#type.get().must()).must();
            crate::compat::cpp_try!(
                self.types_
                    .named(TypeKind::Template, pat_node.upcast())
                    .map_err(Allocation)
            )
        };
        if !crate::compat::cpp_try!(self.deduce_type(
            name.base.r#type.get().must(),
            templ,
            depth,
            arguments,
            false,
        )) {
            return Ok(false);
        }
        let mut given = TypeList::new();
        let actual_args = actual.argument_types().unwrap_or(&[]);
        let pattern_args = pattern.argument_types().unwrap_or(&[]);
        let mut count = actual.argument_count();
        if !Self::IsStandIn(actual.pattern.get())
            && count > pattern.argument_count()
            && !pattern_args
                .last()
                .and_then(|t| *t)
                .is_some_and(|t| t.kind == TypeKind::Expansion)
        {
            let pat_ref = actual.pattern.get().must();
            let head_node = self
                .types_
                .class_node(pat_ref.base.r#type.get().must())
                .must()
                .get_same_link(|c| &c.templ)
                .must()
                .get_same_link(|t| &t.head)
                .must();
            let head = head_node.as_ref();
            if !self.ordering_template_defaults_.is_null()
                && u32::from(name.depth.get()) == depth
                && (name.index.get() as usize) < arguments.len()
                && count <= head.parameter_count()
            {
                let mut first = count;
                while first > pattern.argument_count() && HasDefault(head, first - 1) {
                    first -= 1;
                }
                if first == pattern.argument_count() {
                    let tail_slice =
                        all_some_refs(&actual_args[first as usize..count as usize]).must();
                    let tail = crate::compat::cpp_try!(self.types_.pack(tail_slice));
                    let ok = crate::compat::cpp_try!(
                        self.ordering_template_defaults_
                            .with_top_mut(|defaults_list| -> Result<bool, BadAlloc> {
                                crate::compat::cpp_try!(
                                    defaults_list.try_resize(arguments.len(), None)
                                );
                                let slot = &mut defaults_list[name.index.get() as usize];
                                if let Some(existing) = *slot
                                    && !ptr::eq(existing, tail)
                                {
                                    return Ok(false);
                                }
                                *slot = Some(tail);
                                Ok(true)
                            })
                            .must()
                    );
                    if !ok {
                        return Ok(false);
                    }
                    count = first;
                }
            }
            if count > pattern.argument_count()
                && crate::compat::cpp_try!(
                    self.qualifier_arguments_node(head_node, &actual_args[..count as usize])
                ) <= pattern.argument_count()
            {
                count = pattern.argument_count();
            }
        }
        crate::compat::cpp_try!(
            Self::flattened_arguments(&actual_args[..count as usize], &mut given)
                .map_err(Allocation)
        );
        if let Some(own) = name.template_head.get() {
            for (&parameter, &arg_opt) in own.parameter_list().iter().zip(given.as_slice().iter()) {
                if parameter.pack.get() {
                    break;
                }
                let argument = arg_opt.must();
                if parameter.non_type.get()
                    && argument.kind == TypeKind::Value
                    && !super::template_addresses_cpp::AddressArgument(argument)
                    && let Some(value_type) = parameter.value_type.get()
                    && !self.dependent_type(value_type)
                    && !ptr::eq(
                        argument.element_type().must().canonical_type(),
                        value_type.canonical_type().unqualified_type(),
                    )
                {
                    return Ok(false);
                }
            }
        }
        let p_slice = all_some_refs(pattern_args).must();
        let p = crate::compat::cpp_try!(self.types_.pack(p_slice).map_err(Allocation));
        let actual_slice = all_some_refs(given.as_slice()).must();
        let actual_pack =
            crate::compat::cpp_try!(self.types_.pack(actual_slice).map_err(Allocation));
        self.deduce_pack(p, actual_pack, depth, arguments)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn pattern_member_template(
        &self,
        templ: &'a ClassEntity,
    ) -> Result<Option<&'a ClassEntity>, BadAlloc> {
        use super::lookup_h::LookupFilter;
        let Some(owner) = templ.base.owner.get() else {
            return Ok(None);
        };
        if !Self::instance_class(Some(owner))
            || templ
                .templ
                .get()
                .is_some_and(|t| t.explicit_specialization.get())
        {
            return Ok(None);
        }
        let facts = owner
            .entity
            .get_as::<ClassEntity>()
            .must()
            .templ
            .get()
            .must();
        let pattern_class = facts.partial.get().or_else(|| facts.pattern.get());
        let Some(pattern_scope) = pattern_class.and_then(|c| c.scope.get()) else {
            return Ok(None);
        };
        let found = crate::compat::cpp_try!(self.names_.own(
            pattern_scope,
            templ.base.name.borrow().must(),
            LookupFilter::Elaborated,
        ));
        let pattern = if let Some(binding) = found.binding
            && binding.kind == BindingKind::Type
        {
            Self::class_template_of(binding.as_ref().entity.handle())
        } else {
            None
        };
        Ok(pattern.filter(|&p| {
            !ptr::eq(p, templ)
                && p.templ
                    .get()
                    .is_some_and(|t| t.role.get() == TemplateRole::Template)
        }))
    }

    pub(super) fn outside_member_template(
        &self,
        templ: &'a ClassEntity,
    ) -> Result<Option<&'a ClassEntity>, BadAlloc> {
        let mut pattern = crate::compat::cpp_try!(self.original_member_template(templ));
        let mut level = 0u32;
        while let Some(p) = pattern
            && p.templ.get().is_some_and(|t| t.definition.is_null())
            && level < 64
        {
            let outer = crate::compat::cpp_try!(self.original_member_template(p));
            pattern = outer.filter(|&o| !ptr::eq(o, p));
            level = level.wrapping_add(1);
        }
        Ok(pattern.filter(|&p| {
            p.templ.get().is_some_and(|t| !t.definition.is_null()) && !p.scope.is_null()
        }))
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn substitute_template_name(
        &self,
        r#type: &'a Type,
        substitution: &super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::lookup_h::{LookupFilter, LookupResult};
        let parameter = r#type.entity.get_as::<TemplateParameterEntity>().must();
        if let Some(orig_qualifier) = parameter.qualifier.get() {
            let qualifier =
                crate::compat::cpp_try!(self.substitute(Some(orig_qualifier), substitution));
            let Some(qualifier) = qualifier else {
                return Ok(None);
            };
            if ptr::eq(qualifier, orig_qualifier) {
                return Ok(Some(r#type));
            }
            let param_name = parameter.base.name.borrow().must();
            if self.dependent_type(qualifier) {
                return Ok(Some(crate::compat::cpp_try!(
                    self.dependent_template_name(qualifier, param_name)
                )));
            }
            let cls = qualifier.unqualified_type().class_entity();
            let found = if let Some(cls) = cls
                && crate::compat::cpp_try!(self.require_complete(Some(cls)))
            {
                crate::compat::cpp_try!(self.names_.qualified(
                    cls.scope.get().must(),
                    param_name,
                    LookupFilter::Ordinary,
                ))
            } else {
                LookupResult::default()
            };
            let templ = if let Some(binding) = found.binding {
                crate::compat::cpp_try!(self.template_name_type(binding, true))
            } else {
                None
            };
            if templ.is_none() && self.soft_substitution_.get() == 0 {
                return Err(Self::error(
                    self,
                    0,
                    super::analyzer_h::Message::new(
                        c"a dependent template-name names no template in its instantiated qualifier",
                    ),
                ));
            }
            return Ok(templ);
        }
        let idx = parameter.index.get() as usize;
        let Some(mut argument) = (u32::from(parameter.depth.get()) == substitution.depth)
            .then(|| substitution.arguments.get(idx).copied().flatten())
            .flatten()
        else {
            return Ok(Some(r#type));
        };
        if parameter.pack.get()
            && argument.kind == TypeKind::Pack
            && let Some(&elem_idx) = substitution.elements.get(idx)
            && elem_idx >= 0
        {
            argument = argument.param_list()[elem_idx as usize];
            if argument.kind == TypeKind::Expansion {
                argument = argument.element_type().must();
            }
        }
        Ok(Some(argument))
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn template_name_argument(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
        injected: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::declaration_records_h::NamePrefix;
        use super::lookup_h::LookupFilter;
        let scope_ref = scope.as_ref();
        let last = name.last_component();
        let last_ident = last.identifier().must();

        let mut prefix = NamePrefix::empty();
        let result = if !name.qualified() {
            crate::compat::cpp_try!(self.names_.unqualified(
                scope_ref,
                last_ident,
                LookupFilter::Ordinary,
            ))
        } else {
            prefix = crate::compat::cpp_try!(self.name_prefix_of(name, scope, false));
            let ident = crate::compat::cpp_try!(
                self.identifiers_.intern_bytes(last_ident.spelling_bytes())
            );
            if let Some(dep) = prefix.dependent {
                return Ok(if last.template_keyword {
                    Some(crate::compat::cpp_try!(
                        self.dependent_template_name(dep, ident)
                    ))
                } else {
                    None
                });
            }
            crate::compat::cpp_try!(self.lookup_in(&prefix, ident, LookupFilter::Ordinary,))
        };
        let Some(binding) = result.binding else {
            return Ok(None);
        };
        if result.ambiguous && !result.injected_template {
            return Ok(None);
        }
        let templ = crate::compat::cpp_try!(
            self.template_name_type(binding, injected || result.injected_template)
        );
        if templ.is_none() || !self.semantic() || self.template_depth_.get() != 0 {
            return Ok(templ);
        }
        if let Some(ps) = prefix.scope
            && ps.kind == ScopeKind::Class
        {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(binding.as_ref()),
                ps.get().entity.get_as::<ClassEntity>(),
                None,
                Some(scope_ref),
                name.location,
            ));
        } else if !name.qualified() {
            crate::compat::cpp_try!(Self::check_unqualified_access(
                self,
                binding.as_ref(),
                Some(scope_ref),
                name.location,
            ));
        }
        Ok(templ)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn declared_type(&self, ty: &'a Type) -> Result<&'a Type, AnalyzerFailure> {
        let canonical = ty.canonical_type();
        if (self.alias_facts_.is_empty() && self.representatives_.is_empty())
            || !self.dependent_type(canonical)
        {
            return Ok(canonical);
        }
        Ok(crate::compat::cpp_try!(self.without_stand_ins(canonical)).canonical_type())
    }

    pub(super) fn without_stand_ins(&self, ty: &'a Type) -> Result<&'a Type, AnalyzerFailure> {
        if !self.dependent_type(ty) {
            return Ok(ty);
        }
        crate::compat::cpp_try!(Self::check_stack(self, 0));
        match ty.kind {
            TypeKind::Class => {
                if let Some(aliased) = self.aliased_of(ty.unqualified_type()) {
                    let replaced = crate::compat::cpp_try!(self.without_stand_ins(aliased));
                    return Ok(crate::compat::cpp_try!(
                        self.types_.qualified(replaced, ty.cv)
                    ));
                }
                let Some(facts) = ty.class_entity().and_then(|cls| cls.templ.get()) else {
                    return Ok(ty);
                };
                if facts.role.get() != TemplateRole::Specialization
                    || !facts.dependent.get()
                    || Self::IsStandIn(facts.pattern.get())
                {
                    return Ok(ty);
                }
                let mut given = TypeList::new();
                let mut arguments = TypeList::new();
                crate::compat::cpp_try!(Self::flattened_arguments(
                    facts.argument_types().unwrap_or(&[]),
                    &mut given,
                ));
                let mut changed = false;
                for &arg_opt in given.as_slice() {
                    let argument = arg_opt.must();
                    let replaced = crate::compat::cpp_try!(self.without_stand_ins(argument));
                    crate::compat::cpp_try!(arguments.push(Some(replaced)));
                    changed = changed || !ptr::eq(replaced, argument);
                }
                let specialization = if changed {
                    crate::compat::cpp_try!(self.class_specialization_ref(
                        facts.pattern.get().must(),
                        &arguments,
                        0,
                        false,
                    ))
                } else {
                    None
                };
                match specialization {
                    Some(specialization) => Ok(crate::compat::cpp_try!(
                        self.types_
                            .qualified(specialization.as_ref().base.r#type.get().must(), ty.cv,)
                    )),
                    None => Ok(ty),
                }
            }
            TypeKind::Mode => {
                let element =
                    crate::compat::cpp_try!(self.without_stand_ins(ty.element_type().must()));
                let mode = crate::compat::cpp_try!(self.apply_mode(
                    element,
                    ty.fundamental,
                    0,
                    ty.bound != 0,
                ))
                .must();
                Ok(crate::compat::cpp_try!(self.types_.qualified(mode, ty.cv)))
            }
            TypeKind::Pointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Expansion
            | TypeKind::Array
            | TypeKind::Vector => {
                let orig_element = ty.element_type().must();
                let element = crate::compat::cpp_try!(self.without_stand_ins(orig_element));
                if ptr::eq(element, orig_element) {
                    return Ok(ty);
                }
                if ty.kind == TypeKind::Pointer {
                    let p = crate::compat::cpp_try!(self.types_.pointer(element));
                    return Ok(crate::compat::cpp_try!(self.types_.qualified(p, ty.cv)));
                }
                if ty.kind == TypeKind::Expansion {
                    return Ok(crate::compat::cpp_try!(self.types_.expansion(element)));
                }
                if ty.kind == TypeKind::Array {
                    return Ok(crate::compat::cpp_try!(self.types_.array(
                        element,
                        ty.bound,
                        ty.owner_type(),
                    )));
                }
                if ty.kind == TypeKind::Vector {
                    let v = crate::compat::cpp_try!(self.types_.vector_with_kind(
                        element,
                        ty.bound,
                        ty.owner_type(),
                        ty.variadic,
                        ty.extended_vector(),
                    ));
                    return Ok(crate::compat::cpp_try!(self.types_.qualified(v, ty.cv)));
                }
                Ok(crate::compat::cpp_try!(
                    self.types_
                        .reference(element, ty.kind == TypeKind::RValueReference)
                ))
            }
            TypeKind::TemplateParameter => {
                let index = self
                    .placeholder_representatives_
                    .find(ty.unqualified_type().entity.ptr().cast());
                if index == PointerMap::kMissing {
                    Ok(ty)
                } else {
                    let representative = self.representatives_.at(index as usize);
                    Ok(crate::compat::cpp_try!(
                        self.types_
                            .qualified(representative.base.r#type.get().must(), ty.cv,)
                    ))
                }
            }
            TypeKind::MemberPointer => {
                let orig_owner = ty.owner_type().must();
                let orig_element = ty.element_type().must();
                let owner = crate::compat::cpp_try!(self.without_stand_ins(orig_owner));
                let element = crate::compat::cpp_try!(self.without_stand_ins(orig_element));
                if ptr::eq(owner, orig_owner) && ptr::eq(element, orig_element) {
                    return Ok(ty);
                }
                let member = crate::compat::cpp_try!(
                    self.types_
                        .member_pointer(owner.unqualified_type(), element)
                );
                Ok(crate::compat::cpp_try!(
                    self.types_.qualified(member, ty.cv)
                ))
            }
            TypeKind::Function | TypeKind::Pack => {
                let mut parameters = SmallList::<&'a Type, 4>::new();
                let mut changed = false;
                for &parameter in ty.param_list() {
                    let replaced = crate::compat::cpp_try!(self.without_stand_ins(parameter));
                    crate::compat::cpp_try!(parameters.push(replaced));
                    changed = changed || !ptr::eq(replaced, parameter);
                }
                if ty.kind == TypeKind::Pack {
                    return if changed {
                        Ok(crate::compat::cpp_try!(
                            self.types_.pack(parameters.as_slice())
                        ))
                    } else {
                        Ok(ty)
                    };
                }
                let orig_result = ty.element_type().must();
                let result = crate::compat::cpp_try!(self.without_stand_ins(orig_result));
                if !changed && ptr::eq(result, orig_result) {
                    return Ok(ty);
                }
                Ok(crate::compat::cpp_try!(
                    self.types_.function_with_exception(
                        result,
                        parameters.as_slice(),
                        ty.variadic,
                        ty.function_cv,
                        ty.r#ref,
                        ty.owner_type(),
                    )
                ))
            }
            _ => Ok(ty),
        }
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn explicit_value(
        &self,
        condition: Node<'a, super::ast_expressions_h::Expr>,
        scope: ArenaNode<'a, super::semantic_graph_h::Scope>,
        converted: bool,
    ) -> Result<bool, AnalyzerFailure> {
        use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf, Representable};
        use super::semantic_types_h::Constant;
        let mut value = Constant::zero();
        if self.semantic() {
            self.with_body_context_if_null(
                super::analysis_records_h::BodyContext::zeroed,
                || -> Result<(), AnalyzerFailure> {
                    let facts = crate::compat::cpp_try!(self.typed_value(Some(condition), scope));
                    let source = if converted
                        && let Some(facts) = facts
                        && let Some(ty) = facts.r#type.get()
                    {
                        Some(ty.unqualified_type())
                    } else {
                        None
                    };
                    let mut kind = IntegralKind::new(0, false, false, false);
                    if let Some(source) = source
                        && source.class_entity().is_none()
                        && !self.failed()
                    {
                        if !IntegralKindOf(source, &mut kind) {
                            return Err(Self::error(
                                self,
                                condition.location,
                                super::analyzer_h::Message::new(
                                    c"an explicit-specifier's condition of a type no converted constant expression of type bool converts (5.19p3)",
                                ),
                            ));
                        }
                        let mut before = Constant::zero();
                        IntegralKindOf(
                            self.types_
                                .fundamental_ref(super::fundamental_type_h::FundamentalType::Bool)
                                .must(),
                            &mut kind,
                        );
                        if crate::compat::cpp_try!(self.constant_value(
                            Some(condition),
                            Some(scope),
                            &mut before,
                            true,
                        )) && !Representable(&before, kind)
                        {
                            return Err(Self::error(
                                self,
                                condition.location,
                                super::analyzer_h::Message::new(
                                    c"an explicit-specifier's condition narrowed by conversion to bool (8.5.4p7)",
                                ),
                            ));
                        }
                    }
                    crate::compat::cpp_try!(self.convert_to_bool(condition));
                    Ok(())
                },
            )?;
            if self.failed() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.converted_constant(Some(condition), &mut value, true));
        } else {
            crate::compat::cpp_try!(self.constant_value(
                Some(condition),
                Some(scope),
                &mut value,
                true,
            ));
        }
        Ok(value.bits != 0)
    }

    #[inline(never)]
    pub(super) fn specialized_explicit(
        &self,
        pending: super::analyzer_h::PendingExplicit<'a>,
        arguments: &TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::ast_clone_h::SyntaxCloner;
        use super::instantiation_context_h::InstantiationContext;
        use super::template_packs_h::FrameExpander;
        let frame = crate::compat::cpp_try!(self.instantiation_frame(
            pending.scope,
            arguments.as_slice(),
            pending.scope.get_same_link(|s| &s.parent).must(),
            None,
            None,
        ));
        let mut expander = crate::compat::cpp_try!(FrameExpander::new(self, Some(frame.as_ref())));
        let mut cloner = SyntaxCloner::<AnalyzerFailure>::new(
            self.arena_.as_discard_arena(),
            true,
            expander.get(),
        );
        let copy = crate::compat::cpp_try!(cloner.expr(Some(pending.condition)).map_err(|e| {
            match e.into_kind() {
                super::ast_clone_h::CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                super::ast_clone_h::CloneFailureKind::Expansion(e) => e,
            }
        }))
        .must();
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            copy.location,
        ));
        InstantiationContext::with(self, depth, true, 0, || {
            self.explicit_value(copy, frame, true)
        })
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn specialize_template(
        &self,
        templ: &'a Type,
        arguments: &mut TypeList<'a>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.specialize_template_with_template(templ, arguments, location, false)
    }

    pub(super) fn specialize_template_with_template(
        &self,
        templ: &'a Type,
        arguments: &mut TypeList<'a>,
        location: u32,
        substituted_template: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if templ.kind == TypeKind::Template {
            let templ_entity = self.types_.entity_node(templ).must();
            if let Some(alias) = templ_entity.downcast::<AliasTemplateEntity>() {
                return self.alias_specialization(alias, arguments, location);
            }
            let cls_node = templ_entity.downcast::<ClassEntity>().must();
            let head = cls_node
                .get_same_link(|c| &c.templ)
                .must()
                .get_same_link(|t| &t.head)
                .must();
            crate::compat::cpp_try!(self.default_template_arguments_with_template(
                head,
                arguments,
                location,
                None,
                substituted_template,
            ));
            if self.failed() {
                return Ok(None);
            }
            let specialization = crate::compat::cpp_try!(self.class_specialization_node(
                cls_node,
                arguments,
                location,
                self.soft_substitution_.get() == 0,
            ));
            if specialization.is_none() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"template arguments that do not match their template's parameters"
                    ),
                    false,
                ));
            }
            return Ok(specialization.and_then(|spec| spec.as_ref().base.r#type.get()));
        }
        let stand_in = crate::compat::cpp_try!(
            self.stand_in_template(self.types_.template_param_node(templ).must(),)
        );
        Ok(crate::compat::cpp_try!(
            self.class_specialization_node(stand_in, arguments, location, true,)
        )
        .must()
        .as_ref()
        .base
        .r#type
        .get())
    }

    #[inline(never)]
    pub(super) fn substitute_stand_in(
        &self,
        ty: &'a Type,
        substitution: &super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let facts = ty
            .unqualified_type()
            .class_entity()
            .must()
            .templ
            .get()
            .must();
        let templ_name_ty = facts
            .pattern
            .get()
            .must()
            .templ
            .get()
            .must()
            .template_name
            .get()
            .must()
            .base
            .r#type
            .get()
            .must();
        let templ =
            crate::compat::cpp_try!(self.substitute_template_name(templ_name_ty, substitution));
        let mut arguments = TypeList::new();
        crate::compat::cpp_try!(self.substitute_list(
            facts.argument_types().unwrap_or(&[]),
            substitution,
            &mut arguments,
        ));
        let Some(templ) = templ else {
            return Ok(None);
        };
        if Self::AnyNull(&arguments) {
            return Ok(None);
        }
        let result = crate::compat::cpp_try!(self.specialize_template_with_template(
            templ,
            &mut arguments,
            0,
            true,
        ));
        Ok(match result {
            Some(r) => Some(crate::compat::cpp_try!(self.types_.qualified(r, ty.cv))),
            None => None,
        })
    }

    #[inline(never)]
    pub(super) fn enclosing_substitution(
        &self,
        pattern: &[Option<&'a Type>],
        instance: &'a ClassEntity,
        out: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let mut enclosing = EnclosingSpecializations::new();
        crate::compat::cpp_try!(Self::enclosing_specializations(
            Some(instance),
            &mut enclosing,
        ));
        out.truncate(0);
        for &item in pattern {
            crate::compat::cpp_try!(out.push(item));
        }
        for (level, &facts) in enclosing.as_slice().iter().rev().enumerate() {
            let given = self.enclosing_arguments(facts);
            let substitution = Substitution {
                depth: level as u32,
                arguments: given,
                elements: &[],
                bound_element: None,
            };
            for slot in out.as_mut_slice().iter_mut() {
                *slot = crate::compat::cpp_try!(self.substitute(*slot, &substitution));
            }
        }
        Ok(())
    }

    pub(super) fn pending_alias_specialization(
        &self,
        alias_node: ArenaNode<'a, AliasTemplateEntity>,
        arguments: &TypeList<'a>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let alias = alias_node.as_ref();
        let stand_in = crate::compat::cpp_try!(self.alias_stand_in(alias_node));
        let pending = crate::compat::cpp_try!(
            self.class_specialization_node(stand_in, arguments, location, true,)
        )
        .must();
        let pending_type = pending.as_ref().base.r#type.get();
        if self.alias_index_.find(pending.as_ptr().cast()) != PointerMap::kMissing {
            return Ok(pending_type);
        }
        let Some(ty) = alias.base.r#type.get() else {
            return Ok(pending_type);
        };
        if ty.kind != TypeKind::Class || ty.cv != 0 {
            return Ok(pending_type);
        }
        let Some(facts) = ty.class_entity().and_then(|cls| cls.templ.get()) else {
            return Ok(pending_type);
        };
        if facts.role.get() != TemplateRole::Specialization {
            return Ok(pending_type);
        }
        let Some(target) = facts.pattern.get() else {
            return Ok(pending_type);
        };
        let target_facts = target.templ.get().must();
        let Some(head) = target_facts.head.get() else {
            return Ok(pending_type);
        };
        let alias_head = alias.head.get().must();
        if target_facts.role.get() != TemplateRole::Template
            || head.parameter_count() != alias_head.parameter_count()
            || !crate::compat::cpp_try!(
                self.own_arguments(alias_head, facts.argument_types().unwrap_or(&[]))
            )
        {
            return Ok(pending_type);
        }
        for (i, (&from, &to)) in alias_head
            .parameter_list()
            .iter()
            .zip(head.parameter_list().iter())
            .enumerate()
        {
            if from.non_type.get()
                || to.non_type.get()
                || from.template_template.get()
                || to.template_template.get()
                || from.pack.get() != to.pack.get()
                || HasDefault(alias_head, i as u32)
                || HasDefault(head, i as u32)
            {
                return Ok(pending_type);
            }
        }
        let associated = crate::compat::cpp_try!(
            self.class_specialization_ref(target, arguments, location, true)
        )
        .must();
        crate::compat::cpp_try!(
            self.alias_index_
                .set(pending.as_ptr().cast(), self.alias_facts_.len() as u32)
        );
        crate::compat::cpp_try!(self.alias_facts_.push(AliasFact::Type(
            associated.as_ref().base.r#type.get().must()
        )));
        Ok(pending_type)
    }

    #[inline(never)]
    pub(super) fn alias_specialization(
        &self,
        alias_node: ArenaNode<'a, AliasTemplateEntity>,
        arguments: &mut TypeList<'a>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let alias = alias_node.as_ref();
        let head_node = alias_node.get_same_link(|a| &a.head).must();
        let head = head_node.as_ref();
        crate::compat::cpp_try!(
            self.default_template_arguments(head_node, arguments, location, None)
        );
        if self.failed() {
            return Ok(None);
        }
        let mut canonical = TypeList::new();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            arguments.as_slice(),
            &mut canonical,
            self.soft_substitution_.get() == 0,
            location,
            false,
        )) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"template arguments that do not match the alias template's parameters"
                ),
                false,
            ));
            return Ok(None);
        }
        let predicate = if self.cxx20_.get() {
            self.template_constraint(Some(head))
        } else {
            None
        };
        let status = match predicate {
            None => ConstraintStatus::Satisfied,
            Some(predicate) => {
                crate::compat::cpp_try!(self.predicate_result(predicate, &canonical, location,))
            }
        };
        if status == ConstraintStatus::Unsatisfied {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                super::analyzer_h::Message::new(c"alias template constraints are not satisfied"),
                false,
            ));
            return Ok(None);
        }
        let probe = SpecializationKey {
            primary: ptr::from_ref(&alias.base),
            arguments: KeySlice::from_slice(canonical.as_slice()),
        };
        if let Some(found) = self.alias_specializations_.find_by(&probe) {
            return Ok(found.as_ref().r#type.get());
        }
        let mut pending = canonical.len() != head.parameter_count() as usize;
        if !pending {
            for (&param, &arg) in head
                .parameter_list()
                .iter()
                .zip(canonical.as_slice().iter())
            {
                if !param.pack.get() && arg.is_some_and(|t| t.kind == TypeKind::Expansion) {
                    pending = true;
                    break;
                }
            }
        }
        if pending {
            return self.pending_alias_specialization(alias_node, arguments, location);
        }
        let pack_element = self
            .type_pack_element_
            .get()
            .is_some_and(|builtin| ptr::eq(alias, builtin));
        if pack_element
            && let [Some(index), Some(pack), ..] = canonical.as_slice()
            && !self.dependent_type(index)
            && !self.dependent_type(pack)
        {
            if index.kind != TypeKind::Value
                || pack.kind != TypeKind::Pack
                || index.bound >= u64::from(pack.param_count())
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"a __type_pack_element index outside its pack"
                    ),
                    false,
                ));
                return Ok(None);
            }
            let element = pack.param_list()[index.bound as usize];
            let copied_arguments =
                crate::compat::cpp_try!(self.arena_.copy_slice(canonical.as_slice()));
            let key = SpecializationKey {
                primary: ptr::from_ref(&alias.base),
                arguments: KeySlice::from_slice(copied_arguments),
            };
            let binding =
                crate::compat::cpp_try!(self.specialization_binding(element, alias_node.upcast()));
            crate::compat::cpp_try!(self.alias_specializations_.insert(&key, &binding));
            return Ok(Some(element));
        }
        let enclosing_location = self.substitution_location_.get();
        if location != 0 {
            self.substitution_location_.set(location);
        }
        let ty = if crate::compat::cpp_try!(self.own_arguments(head, canonical.as_slice())) {
            alias.base.r#type.get()
        } else {
            let substitution = Self::substitution_of(head, canonical.as_slice());
            crate::compat::cpp_try!(self.substitute(alias.base.r#type.get(), &substitution))
        };
        self.substitution_location_.set(enclosing_location);
        let Some(mut ty) = ty else {
            return Ok(None);
        };
        let mut keep_alias = pack_element || status == ConstraintStatus::Dependent;
        if !keep_alias {
            let discarded = alias.discarded.get();
            for (i, &arg) in canonical.as_slice().iter().enumerate().take(64) {
                if ((discarded >> i) & 1) != 0 && arg.is_some_and(|t| self.dependent_type(t)) {
                    keep_alias = true;
                    break;
                }
            }
        }
        if keep_alias {
            let stand_in = crate::compat::cpp_try!(self.alias_stand_in(alias_node));
            let specialization = crate::compat::cpp_try!(
                self.class_specialization_node(stand_in, &canonical, location, true,)
            )
            .must();
            if self.alias_index_.find(specialization.as_ptr().cast()) == PointerMap::kMissing {
                crate::compat::cpp_try!(self.alias_index_.set(
                    specialization.as_ptr().cast(),
                    self.alias_facts_.len() as u32,
                ));
                crate::compat::cpp_try!(self.alias_facts_.push(AliasFact::Type(ty)));
            }
            ty = specialization.as_ref().base.r#type.get().must();
        }
        let binding = crate::compat::cpp_try!(self.specialization_binding(ty, alias_node.upcast()));
        let copied_arguments =
            crate::compat::cpp_try!(self.arena_.copy_slice(canonical.as_slice()));
        let key = SpecializationKey {
            primary: ptr::from_ref(&alias.base),
            arguments: KeySlice::from_slice(copied_arguments),
        };
        crate::compat::cpp_try!(self.alias_specializations_.insert(&key, &binding));
        Ok(Some(ty))
    }

    #[inline(never)]
    pub(super) fn declare_alias_template(
        &self,
        decl: Node<'a, super::ast_declarations_h::AliasDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        use super::declaration_records_h::Specifiers;
        let syntax = decl.get();
        if scope.as_ref().parent.get().must().kind == ScopeKind::TemplateParameters {
            return Err(Self::error(
                self,
                syntax.base_.location,
                super::analyzer_h::Message::new(
                    c"an alias template has extra template parameter lists",
                ),
            ));
        }
        let written_type = syntax.r#type.get().must().get();
        let mut specifiers = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            written_type.specifiers.view(),
            scope,
            &mut specifiers,
            false,
            false,
        ));
        if specifiers.r#type.is_none() {
            return Err(Self::error(
                self,
                syntax.base_.location,
                super::analyzer_h::Message::new(c"alias-declaration without a type"),
            ));
        }
        if specifiers.declared.is_some() && specifiers.defines {
            return Err(Self::error(
                self,
                syntax.base_.location,
                super::analyzer_h::Message::new(
                    c"a class or enumeration defined in an alias template",
                ),
            ));
        }
        if !specifiers.mode_specifiers.is_empty() {
            self.filter_mode_alias(&mut specifiers);
        }
        let info = crate::compat::cpp_try!(self.declarator(
            written_type.declarator.get().map(RefNode::get),
            specifiers.r#type,
            scope,
            syntax.base_.location,
            if specifiers.mode_specifiers.is_empty() {
                None
            } else {
                Some(&specifiers)
            },
            super::analyzer_h::DeclaratorUse::TypeId,
        ));
        if specifiers.r#type.is_some_and(|ty| {
            let ty_ptr = ptr::from_ref(ty);
            ty_ptr == self.auto_placeholder() || ty_ptr == self.decltype_auto_placeholder()
        }) && self.holds_auto(info.r#type)
        {
            return Err(Self::error(
                self,
                syntax.base_.location,
                super::analyzer_h::Message::new(c"alias-declaration without a type"),
            ));
        }
        crate::compat::cpp_try!(self.check_type_packs(info.r#type, syntax.base_.location));
        if info.virt_suffix.is_some() || specifiers.is_virtual {
            return Err(Self::error(
                self,
                syntax.base_.location,
                super::analyzer_h::Message::new(
                    c"a virt-specifier or virtual in an alias-declaration",
                ),
            ));
        }
        if !self.cxx17_.get()
            && Self::DeclaratorSpecifiesExceptions(written_type.declarator.get().map(RefNode::get))
        {
            return Err(Self::error(
                self,
                syntax.base_.location,
                super::analyzer_h::Message::new(
                    c"an exception-specification in an alias-declaration",
                ),
            ));
        }
        let where_ = self.declaration_scope_node(scope);
        let name_opt = syntax.name.get();
        crate::compat::cpp_try!(self.check_template_parameter_name(
            Some(scope.as_ref()),
            name_opt,
            syntax.base_.location,
        ));
        let mut entities = SmallList::<ArenaNode<'a, TemplateParameterEntity>, 8>::new();
        for i in 0..self.template_entities_.len() {
            crate::compat::cpp_try!(entities.push(self.template_entities_.at(i)));
        }
        let head = crate::compat::cpp_try!(self.template_head(
            self.template_list_.get().must().get(),
            self.template_scope_.get().must(),
            entities.as_slice(),
        ));
        let head_ref = head.as_ref();
        let shape = crate::compat::cpp_try!(self.template_shape(head_ref.parameter_list()));
        head.set_link_ref(|h| &h.shape, Some(shape));
        let name_ident = name_opt.must();
        let entry = self.names_.find(where_.as_ref(), name_ident);
        if let Some(earlier_binding) = entry.and_then(|entry| entry.r#type)
            && let Some(alias) = earlier_binding
                .as_ref()
                .entity
                .handle()
                .and_then(|entity| entity.downcast::<AliasTemplateEntity>())
            && where_.as_ref().kind != ScopeKind::Class
            && entry
                .must()
                .value
                .is_none_or(|value| crate::semantic_graph_h::Binding::invisible(value.as_ref()))
        {
            if self.cxx20_.get()
                && !crate::compat::cpp_try!(self.template_constraints_equivalent(
                    alias.get().head.get(),
                    self.current_template_constraint(),
                    self.template_list_.get().map(RefNode::get),
                    self.template_scope_.get(),
                ))
            {
                return Err(Self::error(
                    self,
                    syntax.base_.location,
                    super::analyzer_h::Message::new(
                        c"an alias template redeclared with different associated constraints",
                    ),
                ));
            }
            if alias.head.get().must().shape.ptr() != head_ref.shape.ptr()
                || !ptr::eq(
                    alias.base.r#type.get().must().canonical_type(),
                    info.r#type.must().canonical_type(),
                )
            {
                return Err(Self::error(
                    self,
                    syntax.base_.location,
                    super::analyzer_h::Message::new(
                        c"an alias template redeclared with a different template or type",
                    ),
                ));
            }
            self.arena_.set_ast_link_graph(
                decl,
                |d| &d.declared,
                Some(earlier_binding.as_graph_ref()),
            );
            return Ok(());
        }
        if entry.is_some_and(|entry| {
            entry.r#type.is_some()
                || entry.value.is_some_and(|value| {
                    !crate::semantic_graph_h::Binding::invisible(value.as_ref())
                })
        }) {
            return Err(Self::error(
                self,
                syntax.base_.location,
                super::analyzer_h::Message::new(c"an alias template redeclares a name"),
            ));
        }
        let entity = crate::compat::cpp_try!(self.new_entity_node::<AliasTemplateEntity>(
            EntityKind::AliasTemplate,
            Some(name_ident),
            Some(where_),
            info.r#type,
        ));
        let entity_ref = entity.as_ref();
        entity.set_same_link(|e| &e.head, Some(head));
        for &parameter in head_ref.parameter_list() {
            if parameter.pack.get() {
                crate::compat::cpp_try!(
                    self.alias_pack_parameters_
                        .set(ptr::from_ref(parameter).cast(), 1)
                );
            }
        }
        let mut named = 0u64;
        let mut opaque = false;
        if let Some(&first_param) = head_ref.parameter_list().first() {
            crate::compat::cpp_try!(self.named_parameters(
                info.r#type,
                u32::from(first_param.depth.get()),
                &mut named,
                &mut opaque,
                0,
            ));
        }
        let mut i = 0u32;
        while i < head_ref.parameter_count() && i < 64 && !opaque {
            let operand = if (named >> i & 1) == 0 { 1u64 << i } else { 0 };
            entity_ref
                .discarded
                .set(entity_ref.discarded.get() | operand);
            i += 1;
        }
        crate::compat::cpp_try!(self.check_template_defaults(head_ref, syntax.base_.location));
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::TypeAlias,
            Some(name_ident),
            Some(entity.upcast()),
            info.r#type,
        ));
        crate::semantic_graph_h::Binding::set_hidden(binding.as_ref(), true);
        crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
        self.arena_
            .set_ast_link_graph(decl, |d| &d.declared, Some(binding.as_graph_ref()));
        if self.hosted_.get()
            && self
                .graph_
                .global
                .get()
                .is_some_and(|g| ptr::eq(where_.as_ref(), g))
            && self
                .type_pack_element_key_
                .get()
                .is_some_and(|k| ptr::eq(name_ident, k))
            && let [first, second] = head_ref.parameter_list()
            && first.non_type.get()
            && second.pack.get()
            && self.type_pack_element_.get().is_none()
        {
            self.type_pack_element_.set(Some(entity_ref));
        }
        Ok(())
    }
}
