//! Translation of dev/src/sema/template_specializations.cpp.
//! Original specialization declarations, deduction, selection and instantiation.
#![forbid(unsafe_code)]

use super::analyzer_h::{
    Analyzer, AnalyzerFailure, DeclaratorUse, NamedInstantiation, SubstitutionContext,
};
use super::analyzer_keys_h::{EntityPair, SpecializationKey};
use super::ast_declarations_h::{
    ClassDecl, ClassSpecifier, DeclKind, ExplicitInstantiationDecl, IsTemplateDeclaration,
    SimpleDecl, SpecialMemberDecl, TemplateDecl,
};
use super::ast_names_h::{Name, NameComponent, NameComponentKind};
use super::declaration_records_h::{DeclaratorInfo, NamePrefix, Specifiers};
use super::entity_records_h::{
    ClassEntity, DirectBoundParameter, Entity, FactState, IsPlaceholder, NamespaceEntity,
    TemplateParameterEntity, VariableEntity,
};
use super::flat_map_h::FlatMapHash;
use super::function_records_h::{
    FunctionEffect, FunctionEntity, kLiteralOperatorPrefix, pattern_view,
};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::instantiation_context_h::SoftSubstitution;
use super::lookup_h::{LookupFilter, NameLookup};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind};
use super::small_list_h::SmallList;
use super::template_records_h::{PackList, Substitution, TemplateHead, TemplateRole, TypeList};
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::arena_slice::{ArenaSlice, refs_as_opt_refs};
use crate::compat::byte_string::{BorrowedCStr, ByteString};
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, RefNode};
use std::cell::Cell;
use std::ptr;

#[inline(always)]
fn head_of(function: &FunctionEntity) -> Option<&TemplateHead> {
    function.templ.get().and_then(|templ| templ.head.get())
}

fn IndexableArgument(head: &TemplateHead, argument: &Type, position: u32) -> bool {
    if argument.kind == TypeKind::Pack || argument.kind == TypeKind::Expansion {
        return false;
    }
    let Some(&parameter) = head.parameter_list().get(position as usize) else {
        return false;
    };
    if parameter.pack.get() {
        return false;
    }
    if argument.kind == TypeKind::Value {
        return parameter.value_type.get().is_some_and(|value_type| {
            argument.element.ptr() == value_type.unqualified_type().canonical.ptr()
        });
    }
    argument.kind != TypeKind::TemplateParameter
}

fn ArgumentTemplate<'a>(
    head: &TemplateHead,
    argument: &'a Type,
    position: u32,
) -> Option<&'a ClassEntity> {
    if argument.kind != TypeKind::Class || argument.cv != 0 {
        return None;
    }
    let parameter = head.parameter_list().get(position as usize)?;
    if parameter.pack.get() {
        return None;
    }
    let facts = argument.class_entity().must().templ.get()?;
    if facts.role.get() != TemplateRole::Specialization || !facts.dependent.get() {
        return None;
    }
    let pattern = facts.pattern.get().must();
    if pattern.templ.get().must().template_name.get().is_some() {
        return None;
    }
    if let Some(owner) = pattern.base.owner.get()
        && owner.kind == ScopeKind::Class
        && let Some(enclosing) = owner
            .entity
            .get_as::<ClassEntity>()
            .and_then(|class| class.templ.get())
        && (enclosing.role.get() == TemplateRole::Template
            || enclosing.role.get() == TemplateRole::Pattern
            || enclosing.role.get() == TemplateRole::Partial)
    {
        return None;
    }
    Some(pattern)
}

fn MarkDeduced(
    parameter: Option<&TemplateParameterEntity>,
    depth: u32,
    deduced: &mut SmallList<u8, 8>,
) {
    if let Some(parameter) = parameter
        && u32::from(parameter.depth.get()) == depth
        && let Some(slot) = deduced
            .as_mut_slice()
            .get_mut(usize::from(parameter.index.get()))
    {
        *slot = 1;
    }
}

#[derive(Clone, Copy)]
pub(super) struct PartialIndexKey<'a> {
    pub(super) position: u32,
    pub(super) by_template: bool,
    pub(super) target: &'a Type,
}

impl<'a> Analyzer<'a> {
    fn partial_index_entry(
        &self,
        templ: *const Entity,
        key: Option<PartialIndexKey<'a>>,
    ) -> (*const Entity, [Option<&'a Type>; 2], usize) {
        let Some(key) = key else {
            return (templ, [None, None], 0);
        };
        debug_assert!(key.position < 64);
        let code = key.position + if key.by_template { 64 } else { 0 };
        let hi = (code >> 5) as usize;
        let lo = (code & 31) as u8;
        let tag = if lo == 0 {
            None
        } else {
            self.types_.fundamental_ref(FundamentalType(lo - 1))
        };
        (templ.wrapping_byte_add(hi), [tag, Some(key.target)], 2)
    }

    pub(super) fn explicit_class_instantiations(&self) -> *const Vec<&'a ClassEntity> {
        self.explicit_class_instantiations_.raw().cast_const()
    }

    pub(super) fn explicit_class_instantiations_len(&self) -> usize {
        self.explicit_class_instantiations_.len()
    }

    pub(super) fn explicit_class_instantiation_at(&self, index: usize) -> &'a ClassEntity {
        self.explicit_class_instantiations_.at(index)
    }

    pub(super) fn definition_point(&self) -> u32 {
        if self.names_.limit() != NameLookup::kNoLimit {
            self.names_.limit()
        } else {
            self.graph_.bindings.get()
        }
    }

    #[inline(never)]
    pub(super) fn declaration_pattern(
        &self,
        pattern: &'a Type,
        declared: &'a Type,
        depth: u32,
    ) -> Result<&'a Type, BadAlloc> {
        if pattern.kind != TypeKind::Function || declared.kind != TypeKind::Function {
            return Ok(pattern);
        }
        let forwarding = |parameter: &Type| {
            if parameter.kind != TypeKind::RValueReference {
                return false;
            }
            let elem = parameter.element_type().must();
            if elem.kind != TypeKind::TemplateParameter || elem.cv != 0 {
                return false;
            }
            let entity = elem.entity.get_as::<TemplateParameterEntity>().must();
            u32::from(entity.depth.get()) == depth && !IsPlaceholder(entity)
        };
        let mut parameters = SmallList::<&'a Type, 4>::new();
        // Only the outer declaration may omit its exception specification.
        let mut adjusted = pattern.owner.ptr() != declared.owner.ptr();
        let pattern_params = pattern.param_list();
        let declared_params = declared.param_list();
        for (i, &orig_parameter) in pattern_params.iter().enumerate() {
            let mut parameter = orig_parameter;
            if parameter.kind == TypeKind::Expansion
                && i.wrapping_add(1) == pattern_params.len()
                && forwarding(parameter.element_type().must())
            {
                let lvalues = declared_params.len() > i
                    && declared_params[i..]
                        .iter()
                        .all(|t| t.kind == TypeKind::LValueReference);
                if lvalues {
                    parameter = crate::compat::cpp_try!(
                        self.types_
                            .expansion(parameter.element_type().must().element_type().must(),)
                    );
                    adjusted = true;
                }
            } else if let Some(&decl_param) = declared_params.get(i)
                && forwarding(parameter)
                && decl_param.kind == TypeKind::LValueReference
            {
                parameter = parameter.element_type().must();
                adjusted = true;
            }
            crate::compat::cpp_try!(parameters.push(parameter));
        }
        if !adjusted {
            return Ok(pattern);
        }
        Ok(crate::compat::cpp_try!(self.types_.function_with_exception(
            pattern.element_type().must(),
            parameters.as_slice(),
            pattern.variadic,
            pattern.function_cv,
            pattern.r#ref,
            declared.owner.borrow(),
        ))
        .canonical_type())
    }

    pub(super) fn deduced_parameters_list(
        &self,
        types: &[Option<&'a Type>],
        template_arguments: bool,
        depth: u32,
        deduced: &mut SmallList<u8, 8>,
    ) {
        let count = types.len();
        let mut pass = if template_arguments { 0u32 } else { 1u32 };
        while pass < 2 {
            for (i, &entry_opt) in types.iter().enumerate() {
                let Some(entry) = entry_opt else {
                    continue;
                };
                let elems: &[&'a Type] = if entry.kind == TypeKind::Pack {
                    entry.param_list()
                } else {
                    std::slice::from_ref(&entry)
                };
                let last_outer = i.wrapping_add(1) == count;
                for (j, &r#type) in elems.iter().enumerate() {
                    let trailing = last_outer && j.wrapping_add(1) == elems.len();
                    if pass == 0 && r#type.kind == TypeKind::Expansion && !trailing {
                        return;
                    }
                    if pass == 1 && (r#type.kind != TypeKind::Expansion || trailing) {
                        self.deduced_parameters(Some(r#type), depth, deduced);
                    }
                }
            }
            pass = pass.wrapping_add(1);
        }
    }

    pub(super) fn deduced_parameters(
        &self,
        mut r#type: Option<&'a Type>,
        depth: u32,
        deduced: &mut SmallList<u8, 8>,
    ) {
        while let Some(type_ref) = r#type {
            match type_ref.kind {
                TypeKind::TemplateParameter | TypeKind::TemplateTemplateParameter => {
                    let parameter = type_ref.entity.get_as::<TemplateParameterEntity>().must();
                    if parameter.qualifier.is_null()
                        && !parameter.expression.is_null()
                        && parameter.non_type.get()
                    {
                        MarkDeduced(parameter.named.get(), depth, deduced);
                    } else if !IsPlaceholder(parameter) {
                        MarkDeduced(Some(parameter), depth, deduced);
                    }
                    return;
                }
                TypeKind::Class => {
                    let facts = type_ref.class_entity().must().templ.get();
                    if let Some(aliased) = self.aliased_of(type_ref) {
                        r#type = Some(aliased);
                        continue;
                    }
                    let Some(facts) = facts else {
                        return;
                    };
                    if facts.role.get() != TemplateRole::Specialization || !facts.dependent.get() {
                        return;
                    }
                    let name = facts
                        .pattern
                        .get()
                        .must()
                        .templ
                        .get()
                        .must()
                        .template_name
                        .get();
                    if let Some(name) = name {
                        if !name.qualifier.is_null() {
                            return;
                        }
                        self.deduced_parameters(name.base.r#type.get(), depth, deduced);
                    }
                    self.deduced_parameters_list(
                        facts.argument_types().unwrap_or(&[]),
                        true,
                        depth,
                        deduced,
                    );
                    return;
                }
                TypeKind::Array | TypeKind::Vector => {
                    if let Some(owner) = type_ref.owner.borrow() {
                        MarkDeduced(DirectBoundParameter(owner), depth, deduced);
                    }
                    r#type = type_ref.element_type();
                }
                TypeKind::MemberPointer => {
                    self.deduced_parameters(type_ref.owner.borrow(), depth, deduced);
                    r#type = type_ref.element_type();
                }
                TypeKind::Pointer
                | TypeKind::LValueReference
                | TypeKind::RValueReference
                | TypeKind::Expansion
                | TypeKind::Mode => {
                    r#type = type_ref.element_type();
                }
                TypeKind::Function => {
                    self.deduced_parameters_list(
                        refs_as_opt_refs(type_ref.param_list()),
                        false,
                        depth,
                        deduced,
                    );
                    if let Some(owner) = type_ref.owner.borrow() {
                        self.deduced_parameters(Some(owner), depth, deduced);
                    }
                    r#type = type_ref.element_type();
                }
                TypeKind::Pack => {
                    self.deduced_parameters_list(
                        refs_as_opt_refs(type_ref.param_list()),
                        true,
                        depth,
                        deduced,
                    );
                    return;
                }
                _ => return,
            }
        }
    }

    #[inline(never)]
    pub(super) fn partial_index_key(
        &self,
        head: &'a TemplateHead,
        arguments: &[Option<&'a Type>],
    ) -> Option<PartialIndexKey<'a>> {
        let bounded = &arguments[..arguments.len().min(64)];
        for (position, &arg_opt) in bounded.iter().enumerate() {
            let argument = arg_opt.must();
            if IndexableArgument(head, argument, position as u32) && !self.dependent_type(argument)
            {
                return Some(PartialIndexKey {
                    position: position as u32,
                    by_template: false,
                    target: argument,
                });
            }
        }
        for (position, &arg_opt) in bounded.iter().enumerate() {
            let mut argument = arg_opt.must();
            let mut aliased = if argument.cv == 0 {
                self.aliased_of(argument)
            } else {
                None
            };
            while let Some(next) = aliased {
                argument = next;
                aliased = if argument.cv == 0 {
                    self.aliased_of(argument)
                } else {
                    None
                };
            }
            if let Some(templ) = ArgumentTemplate(head, argument, position as u32) {
                return Some(PartialIndexKey {
                    position: position as u32,
                    by_template: true,
                    target: templ.base.r#type.get().must(),
                });
            }
        }
        None
    }

    #[inline(never)]
    pub(super) fn index_partial(
        &self,
        templ: &'a Entity,
        partial: ArenaNode<'a, Entity>,
        key: Option<PartialIndexKey<'a>>,
        first: Option<ArenaNode<'a, Entity>>,
        positions: &Cell<u64>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        if let Some(key) = key {
            positions.set(positions.get() | (1u64 << (key.position & 63)));
        } else if first.is_none() {
            return Ok(None);
        }
        let (primary, entry, len) = self.partial_index_entry(ptr::from_ref(templ), key);
        let probe = SpecializationKey {
            primary,
            arguments: KeySlice::from_slice(&entry[..len]),
        };
        if let Some(former) = self.partial_index_.replace_by(&probe, partial) {
            return Ok(Some(former));
        }
        let stored = SpecializationKey {
            primary,
            arguments: if len != 0 {
                KeySlice::from_slice(crate::compat::cpp_try!(self.arena_.copy_slice(&entry)))
            } else {
                KeySlice::empty()
            },
        };
        crate::compat::cpp_try!(self.partial_index_.insert(&stored, &partial));
        Ok(if key.is_some() { None } else { first })
    }

    #[inline(never)]
    pub(super) fn indexed_partials(
        &self,
        templ: &'a Entity,
        positions: u64,
        arguments: &[Option<&'a Type>],
        lists: &mut SmallList<ArenaNode<'a, Entity>, 4>,
    ) -> Result<(), BadAlloc> {
        let templ_ptr = ptr::from_ref(templ);
        for (position, &arg_opt) in arguments.iter().take(64).enumerate() {
            if (positions >> position & 1) == 0 {
                continue;
            }
            let position = position as u32;
            let argument = arg_opt.must().canonical_type();
            let (primary, entry, len) = self.partial_index_entry(
                templ_ptr,
                Some(PartialIndexKey {
                    position,
                    by_template: false,
                    target: argument,
                }),
            );
            let probe = SpecializationKey {
                primary,
                arguments: KeySlice::from_slice(&entry[..len]),
            };
            if let Some(first) = self.partial_index_.find_by(&probe) {
                crate::compat::cpp_try!(lists.push(first));
            }
            if argument.kind != TypeKind::Class || argument.cv != 0 {
                continue;
            }
            let Some(facts) = argument.entity.get_as::<ClassEntity>().must().templ.get() else {
                continue;
            };
            if facts.role.get() != TemplateRole::Specialization {
                continue;
            }
            let target = facts.pattern.get().must().base.r#type.get().must();
            let (primary, entry, len) = self.partial_index_entry(
                templ_ptr,
                Some(PartialIndexKey {
                    position,
                    by_template: true,
                    target,
                }),
            );
            let probe = SpecializationKey {
                primary,
                arguments: KeySlice::from_slice(&entry[..len]),
            };
            if let Some(first) = self.partial_index_.find_by(&probe) {
                crate::compat::cpp_try!(lists.push(first));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn partial_of_arguments(
        &self,
        templ: &'a ClassEntity,
        arguments: &[Option<&'a Type>],
        scope: ArenaNode<'a, Scope>,
        redeclaration: bool,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let templ_facts = templ.templ.get().must();
        if templ_facts.partials.is_null() && templ_facts.partial_positions.get() == 0 {
            return Ok(None);
        }
        let probe = SpecializationKey {
            primary: ptr::from_ref(&templ.base),
            arguments: KeySlice::from_slice(arguments),
        };
        let mut entity = self.partial_arguments_.find_by(&probe);
        if !self.cxx20_.get() {
            return Ok(entity);
        }
        while let Some(current) = entity {
            let matches = if redeclaration {
                crate::compat::cpp_try!(self.template_constraints_equivalent(
                    current.as_ref().templ.get().must().head.get(),
                    self.current_template_constraint(),
                    self.template_list_.get().map(RefNode::get),
                    Some(scope),
                ))
            } else {
                self.current_instantiation(current.as_ref(), Some(scope.as_ref()))
            };
            if matches {
                return Ok(Some(current));
            }
            let previous = self
                .partial_argument_predecessor_index_
                .find(current.as_ptr().cast());
            entity = if previous == PointerMap::kMissing {
                None
            } else {
                Some(self.partial_argument_predecessors_.at(previous as usize))
            };
        }
        Ok(None)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn specialization_key(
        &self,
        name: &'a Name,
    ) -> Result<Option<&'a Identifier>, AnalyzerFailure> {
        let last = name.last_component();
        if !last.has_arguments {
            return Ok(crate::compat::cpp_try!(
                self.declared_name(name, self.graph_.global.get().must())
            )
            .key);
        }
        let mut bare_last = DraftVal::<'a, NameComponent>::copy_of(last);
        bare_last.update_tagged_head(|c| &c.head, |h| h.has_arguments = false);
        bare_last.set_list(|c| &c.arguments, ArenaSlice::empty());
        match bare_last.kind {
            NameComponentKind::Identifier => return Ok(last.identifier()),
            NameComponentKind::Decltype => {
                return Err(Self::error(
                    self,
                    name.location,
                    super::analyzer_h::Message::new(
                        c"a decltype-specifier does not name a declaration",
                    ),
                ));
            }
            _ => {}
        }
        let mut label = crate::compat::cpp_try!(super::ast_render_cpp::RenderNameParts(
            false,
            false,
            false,
            std::slice::from_ref(&*bare_last),
        ));
        if bare_last.kind == NameComponentKind::Conversion {
            let mut end = 0;
            let chars = label.as_mut_bytes();
            for i in 0..chars.len() {
                if chars[i] != b' ' {
                    chars[end] = chars[i];
                    end += 1;
                }
            }
            label.erase_suffix(end);
        }
        let _ = crate::compat::cpp_try!(self.copy_label_bytes(label.as_bytes()));
        match bare_last.kind {
            NameComponentKind::Destructor => Ok(self.destructor_key_.get()),
            NameComponentKind::Conversion => Ok(Some(crate::compat::cpp_try!(
                self.special_key_ref(c"operator <conversion>")
            ))),
            NameComponentKind::Operator => {
                let mut key = crate::compat::cpp_try!(ByteString::from_bytes(b"operator"));
                crate::compat::cpp_try!(
                    key.append(super::token_kind_cpp::TokenKindSpelling(bare_last.op).to_bytes())
                );
                crate::compat::cpp_try!(key.append(if bare_last.array_form { b"[]" } else { b"" }));
                Ok(Some(crate::compat::cpp_try!(
                    self.identifiers_.intern_bytes(key.as_bytes())
                )))
            }
            _ => {
                let mut key =
                    crate::compat::cpp_try!(ByteString::from_bytes(&kLiteralOperatorPrefix[..11]));
                crate::compat::cpp_try!(key.append(last.identifier().must().spelling_bytes(),));
                Ok(Some(crate::compat::cpp_try!(
                    self.identifiers_.intern_bytes(key.as_bytes())
                )))
            }
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn Excluded(function: &FunctionEntity) -> bool {
        let pattern = pattern_view(function);
        function.excluded_instantiation().get()
            || pattern.is_some_and(|p| p.excluded_instantiation().get())
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn check_partial_arguments(
        &self,
        primary: &'a TemplateHead,
        head: &'a TemplateHead,
        arguments: &[Option<&'a Type>],
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if let Some(list) = self.template_list_.get() {
            for param_child in list.parameters.as_slice() {
                let parameter = param_child.get().must();
                if !parameter.default_type.is_null() || !parameter.default_value.is_null() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"a default template argument in a partial specialization's template parameter list",
                        ),
                    ));
                }
            }
        }
        let head_params = head.parameter_list();
        let mut own = arguments.len() == head_params.len();
        if own {
            for (&arg_opt, &p) in arguments.iter().zip(head_params.iter()) {
                let mut parameter = p.canonical.get().must().base.r#type.get().must();
                if p.pack.get() {
                    let expansion = crate::compat::cpp_try!(self.types_.expansion(parameter));
                    parameter = crate::compat::cpp_try!(self.types_.pack(&[expansion]));
                }
                if !arg_opt.is_some_and(|arg| ptr::eq(arg, parameter)) {
                    own = false;
                    break;
                }
            }
        }
        if own
            && !(crate::compat::cpp_try!(self.constraints_subsume(Some(head), Some(primary)))
                && !crate::compat::cpp_try!(self.constraints_subsume(Some(primary), Some(head))))
        {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"a partial specialization whose arguments are its template's own parameters",
                ),
            ));
        }
        let count = arguments.len();
        for (i, &arg_opt) in arguments.iter().enumerate() {
            let argument_type = arg_opt.must();
            let elems: &[&'a Type] = if argument_type.kind == TypeKind::Pack {
                argument_type.param_list()
            } else {
                std::slice::from_ref(&argument_type)
            };
            for (j, &element) in elems.iter().enumerate() {
                let mut packs = PackList::new();
                if element.kind != TypeKind::Expansion {
                    crate::compat::cpp_try!(Self::unexpanded_packs(
                        Some(element),
                        super::template_packs_h::kAnyDepth,
                        &mut packs,
                        None,
                        true,
                    ));
                } else if i.wrapping_add(1) != count || j.wrapping_add(1) != elems.len() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"a pack expansion other than a partial specialization's last argument",
                        ),
                    ));
                } else if (i as u32) < primary.trailing_pack.get() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"a partial specialization that is not more specialized than its primary",
                        ),
                    ));
                }
                if !packs.is_empty() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"a partial specialization's argument names an unexpanded parameter pack",
                        ),
                    ));
                }
            }
        }
        let depth = head_params
            .first()
            .map_or(0, |param| u32::from(param.depth.get()));
        let mut deduced =
            crate::compat::cpp_try!(SmallList::<u8, 8>::try_with_len(head_params.len(), 0));
        self.deduced_parameters_list(arguments, true, depth, &mut deduced);
        if self.cxx17_.get() {
            for i in (0..head_params.len()).rev() {
                let parameter = head_params[i];
                if let Some(ty) = parameter.value_type.get()
                    && deduced.as_slice()[i] != 0
                    && !parameter.pack.get()
                    && !self.holds_auto(Some(ty))
                {
                    self.deduced_parameters(Some(ty), depth, &mut deduced);
                }
            }
        }
        if deduced.as_slice().contains(&0) {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"a partial specialization's template parameter that its arguments do not deduce",
                ),
            ));
        }
        for (&arg_opt, &parameter) in arguments.iter().zip(primary.parameter_list().iter()) {
            let Some(value_type) = parameter.value_type.get() else {
                continue;
            };
            if parameter.pack.get() || !self.dependent_type(value_type) {
                continue;
            }
            let argument = arg_opt.must();
            let mut named = if argument.kind == TypeKind::TemplateParameter {
                argument.entity.get_as::<TemplateParameterEntity>()
            } else {
                None
            };
            if let Some(n) = named
                && let Some(inner) = n.named.get()
            {
                named = Some(inner);
            }
            if let Some(n) = named
                && !IsPlaceholder(n)
                && u32::from(n.depth.get()) == depth
            {
                continue;
            }
            let ty = crate::compat::cpp_try!(
                self.substitute(Some(value_type), &Self::substitution_of(primary, arguments),)
            );
            let mut dependent = depth == 0 && ty.is_some_and(|t| self.dependent_type(t));
            if depth != 0 {
                let mut named =
                    crate::compat::cpp_try!(SmallList::<u8, 8>::try_with_len(head_params.len(), 0));
                self.deduced_parameters_list(&[ty], false, depth, &mut named);
                dependent = dependent || named.as_slice().iter().any(|&mark| mark != 0);
            }
            if dependent {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"a specialized non-type argument for a parameter whose type depends on the partial specialization's parameters",
                    ),
                ));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn deduce_partial_arguments(
        &self,
        head: &'a TemplateHead,
        pattern: &[Option<&'a Type>],
        arguments: &[Option<&'a Type>],
        deduced: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if pattern.len() != arguments.len() {
            return Ok(false);
        }
        deduced.truncate(0);
        for _ in 0..head.parameter_count() {
            crate::compat::cpp_try!(deduced.push(None));
        }
        let head_params = head.parameter_list();
        let depth = head_params
            .first()
            .map_or(0, |param| u32::from(param.depth.get()));
        for (&pat_opt, &arg_opt) in pattern.iter().zip(arguments.iter()) {
            if !crate::compat::cpp_try!(self.deduce_type(
                pat_opt.must(),
                arg_opt.must(),
                depth,
                deduced,
                false,
            )) {
                return Ok(false);
            }
        }
        if self.cxx17_.get() {
            for i in (0..head_params.len()).rev() {
                if let Some(ty) = head_params[i].value_type.get()
                    && let Some(value) = deduced.as_slice().get(i).copied().flatten()
                    && value.kind == TypeKind::Value
                    && !self.holds_auto(Some(ty))
                    && self.dependent_type(ty)
                    && !crate::compat::cpp_try!(self.deduce_type(
                        ty,
                        value.element_type().must(),
                        depth,
                        deduced,
                        false,
                    ))
                {
                    return Ok(false);
                }
            }
        }
        for (i, &param) in head_params.iter().enumerate() {
            if deduced.as_slice().get(i).copied().flatten().is_none() && param.pack.get() {
                let pack = crate::compat::cpp_try!(self.types_.pack(&[]));
                if let Some(slot) = deduced.as_mut_slice().get_mut(i) {
                    *slot = Some(pack);
                }
            }
            if deduced.as_slice().get(i).copied().flatten().is_none() {
                return Ok(false);
            }
        }
        let mut converted = TypeList::new();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            deduced.as_slice(),
            &mut converted,
            false,
            0,
            false,
        )) {
            return Ok(false);
        }
        crate::compat::cpp_try!(deduced.try_clone_from(&converted));
        let substitution = Self::substitution_of(head, deduced.as_slice());
        for (&pat_opt, &arg_opt) in pattern.iter().zip(arguments.iter()) {
            let soft = SoftSubstitution::new(self);
            let substituted = crate::compat::cpp_try!(self.substitute(pat_opt, &substitution));
            if soft.failed()
                || substituted.is_none_or(|sub| {
                    !ptr::eq(sub.canonical_type(), arg_opt.must().canonical_type())
                })
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn partial_ordered(
        &self,
        first: &'a Entity,
        head: &'a TemplateHead,
        pattern: &[Option<&'a Type>],
        second: &'a Entity,
        other: &'a TemplateHead,
        other_pattern: &[Option<&'a Type>],
    ) -> Result<bool, AnalyzerFailure> {
        let key = EntityPair {
            first: ptr::from_ref(first),
            second: ptr::from_ref(second),
        };
        if let Some(known) = self.partial_orderings_.find(&key) {
            return Ok(known);
        }
        let mut ordered = crate::compat::cpp_try!(self.arguments_at_least_as_specialized(
            head,
            pattern,
            other,
            other_pattern,
        ));
        if ordered
            && self.cxx20_.get()
            && (self.template_constraint(Some(head)).is_some()
                || self.template_constraint(Some(other)).is_some())
            && crate::compat::cpp_try!(self.arguments_at_least_as_specialized(
                other,
                other_pattern,
                head,
                pattern,
            ))
        {
            ordered = crate::compat::cpp_try!(self.constraints_subsume(Some(head), Some(other)));
        }
        if !self.partial_orderings_.contains(&key) {
            crate::compat::cpp_try!(self.partial_orderings_.insert(&key, &ordered));
        }
        Ok(ordered)
    }

    pub(super) fn arguments_at_least_as_specialized(
        &self,
        head: &'a TemplateHead,
        pattern: &[Option<&'a Type>],
        other: &'a TemplateHead,
        other_pattern: &[Option<&'a Type>],
    ) -> Result<bool, AnalyzerFailure> {
        let mut unique = TypeList::new();
        for (i, &param) in head.parameter_list().iter().enumerate() {
            let arg = crate::compat::cpp_try!(self.synthesized_argument(param, i as u32));
            if param.pack.get() {
                crate::compat::cpp_try!(unique.push(Some(arg)));
                let expansion = crate::compat::cpp_try!(self.types_.expansion(arg));
                let pack = crate::compat::cpp_try!(self.types_.pack(&[expansion]));
                if let Some(slot) = unique.as_mut_slice().get_mut(i) {
                    *slot = Some(pack);
                }
            } else {
                crate::compat::cpp_try!(unique.push(Some(arg)));
            }
        }
        let substitution = Self::substitution_of(head, unique.as_slice());
        if pattern.len() != other_pattern.len() {
            return Ok(false);
        }
        let other_params = other.parameter_list();
        let mut deduced = crate::compat::cpp_try!(TypeList::try_with_len(other_params.len(), None));
        let depth = other_params
            .first()
            .map_or(0, |param| u32::from(param.depth.get()));
        for (&pat_opt, &other_pat_opt) in pattern.iter().zip(other_pattern.iter()) {
            let given = crate::compat::cpp_try!(self.substitute(pat_opt, &substitution)).must();
            if !crate::compat::cpp_try!(self.deduce_type(
                other_pat_opt.must(),
                given.canonical_type(),
                depth,
                &mut deduced,
                false,
            )) {
                return Ok(false);
            }
        }
        let check = Self::substitution_of(other, deduced.as_slice());
        for (&pat_opt, &other_pat_opt) in pattern.iter().zip(other_pattern.iter()) {
            if !Self::names_placeholder(other_pat_opt, 0) {
                continue;
            }
            let soft = SoftSubstitution::new(self);
            let checked = crate::compat::cpp_try!(self.substitute(other_pat_opt, &check));
            let given = crate::compat::cpp_try!(self.substitute(pat_opt, &substitution));
            if soft.failed()
                || checked.is_none()
                || given.is_none()
                || !crate::compat::cpp_try!(self.same_ordering_type(checked, given, false))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn member_template_type_hash(
        &self,
        ty: Option<&'a Type>,
    ) -> Result<u32, AnalyzerFailure> {
        let Some(ty) = ty else {
            return Ok(0);
        };
        let ty = ty.canonical_type();
        let ty_ptr = ptr::from_ref(ty);
        let cached = self.member_template_type_hashes_.find(ty_ptr.cast());
        if cached != PointerMap::kMissing {
            return Ok(cached);
        }
        crate::compat::cpp_try!(Self::check_stack(self, 0));
        let mut hash = u64::from(ty.kind.0);
        let mut mix = |part: u64| {
            hash = (hash ^ part).wrapping_mul(0x100000001b3);
        };
        mix(u64::from(ty.cv)
            | (u64::from(ty.function_cv) << 8)
            | (u64::from(ty.r#ref.0) << 16)
            | (u64::from(ty.variadic) << 24));
        mix(ty.bound);
        mix(u64::from(ty.param_count()));
        match ty.kind {
            TypeKind::TemplateParameter => {
                let param = ty.entity.get_as::<TemplateParameterEntity>().must();
                if let Some(qualifier) = param.qualifier.get() {
                    mix(param.base.name.get().addr() as u64);
                    mix(u64::from(crate::compat::cpp_try!(
                        self.member_template_type_hash(Some(qualifier))
                    )));
                } else if let Some(key) = param.key.get() {
                    if param.pending.is_null() {
                        mix(key.word_bits(0) & 1);
                        mix(key.word_bits(1) & 1);
                        mix(key.fnv_hash_from(2));
                    } else {
                        mix(key.fnv_hash());
                    }
                } else {
                    mix(ty_ptr.addr() as u64);
                }
            }
            TypeKind::Class => {
                let facts = ty.class_entity().must().templ.get();
                if let Some(facts) = facts
                    && facts.role.get() == TemplateRole::Specialization
                {
                    mix(facts.pattern.ptr().addr() as u64);
                    mix(facts.enclosing.ptr().addr() as u64);
                    mix(u64::from(facts.argument_count()));
                    for &arg in facts.argument_types().unwrap_or(&[]) {
                        mix(u64::from(crate::compat::cpp_try!(
                            self.member_template_type_hash(arg)
                        )));
                    }
                } else {
                    mix(ty_ptr.addr() as u64);
                }
            }
            TypeKind::Pointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Expansion
            | TypeKind::Array
            | TypeKind::Vector
            | TypeKind::MemberPointer
            | TypeKind::Function
            | TypeKind::Pack => {
                mix(u64::from(crate::compat::cpp_try!(
                    self.member_template_type_hash(ty.element_type())
                )));
                mix(u64::from(crate::compat::cpp_try!(
                    self.member_template_type_hash(ty.owner.borrow())
                )));
                for &param in ty.param_list() {
                    mix(u64::from(crate::compat::cpp_try!(
                        self.member_template_type_hash(Some(param))
                    )));
                }
            }
            _ => mix(ty_ptr.addr() as u64),
        }
        let folded = (hash ^ (hash >> 32)) as u32;
        let result = if folded == PointerMap::kMissing {
            0
        } else {
            folded
        };
        crate::compat::cpp_try!(self.member_template_type_hashes_.set(ty_ptr.cast(), result));
        Ok(result)
    }

    #[inline(never)]
    pub(super) fn same_ordering_type(
        &self,
        first: Option<&'a Type>,
        second: Option<&'a Type>,
        member_hiding: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if first.map(ptr::from_ref) == second.map(ptr::from_ref) {
            return Ok(true);
        }
        let (Some(first), Some(second)) = (first, second) else {
            return Ok(false);
        };
        let first = first.canonical_type();
        let second = second.canonical_type();
        if ptr::eq(first, second) {
            return Ok(true);
        }
        if first.kind != second.kind
            || first.cv != second.cv
            || first.function_cv != second.function_cv
            || first.r#ref != second.r#ref
            || first.variadic != second.variadic
            || first.bound != second.bound
            || first.param_count() != second.param_count()
        {
            return Ok(false);
        }
        crate::compat::cpp_try!(Self::check_stack(self, 0));
        match first.kind {
            TypeKind::TemplateParameter => {
                let x = first.entity.get_as::<TemplateParameterEntity>().must();
                let y = second.entity.get_as::<TemplateParameterEntity>().must();
                if !x.qualifier.is_null() && !y.qualifier.is_null() {
                    return Ok(x.base.name.get() == y.base.name.get()
                        && crate::compat::cpp_try!(self.same_ordering_type(
                            x.qualifier.get(),
                            y.qualifier.get(),
                            member_hiding,
                        )));
                }
                if member_hiding
                    && x.pending.is_null()
                    && y.pending.is_null()
                    && let Some(left) = x.key.get()
                    && let Some(right) = y.key.get()
                    && left.len() == right.len()
                    && (left.word_bits(0) ^ right.word_bits(0)) & 1 == 0
                    && (left.word_bits(1) ^ right.word_bits(1)) & 1 == 0
                {
                    return Ok(left.tail_eq(right, 2));
                }
                let (Some(x_key), Some(y_key)) = (x.key.get(), y.key.get()) else {
                    return Ok(false);
                };
                let (Some(x_pending), Some(y_pending)) = (x.pending.get(), y.pending.get()) else {
                    return Ok(false);
                };
                if !x_pending.earlier.is_null()
                    || !y_pending.earlier.is_null()
                    || x.non_type.get() != y.non_type.get()
                    || (x_pending.whole_index != 0
                        && Self::names_placeholder(
                            Some(
                                self.pending_whole_arguments_
                                    .at(x_pending.whole_index as usize - 1),
                            ),
                            0,
                        ))
                    || (y_pending.whole_index != 0
                        && Self::names_placeholder(
                            Some(
                                self.pending_whole_arguments_
                                    .at(y_pending.whole_index as usize - 1),
                            ),
                            0,
                        ))
                    || Self::names_placeholder(x_pending.arguments.get(), 0)
                    || Self::names_placeholder(y_pending.arguments.get(), 0)
                {
                    return Ok(false);
                }
                Ok(x_key == y_key)
            }
            TypeKind::Class => {
                let x = first.class_entity().must().templ.get();
                let y = second.class_entity().must().templ.get();
                let (Some(x), Some(y)) = (x, y) else {
                    return Ok(false);
                };
                if x.role.get() != TemplateRole::Specialization
                    || y.role.get() != TemplateRole::Specialization
                    || x.pattern.ptr() != y.pattern.ptr()
                    || x.enclosing.ptr() != y.enclosing.ptr()
                    || x.argument_count() != y.argument_count()
                {
                    return Ok(false);
                }
                for (&xa, &ya) in x
                    .argument_types()
                    .unwrap_or(&[])
                    .iter()
                    .zip(y.argument_types().unwrap_or(&[]).iter())
                {
                    if !crate::compat::cpp_try!(self.same_ordering_type(xa, ya, member_hiding)) {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            TypeKind::Pointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Expansion
            | TypeKind::Array
            | TypeKind::Vector
            | TypeKind::MemberPointer
            | TypeKind::Function
            | TypeKind::Pack => {
                if !crate::compat::cpp_try!(self.same_ordering_type(
                    first.element_type(),
                    second.element_type(),
                    member_hiding,
                )) || !crate::compat::cpp_try!(self.same_ordering_type(
                    first.owner.borrow(),
                    second.owner.borrow(),
                    member_hiding,
                )) {
                    return Ok(false);
                }
                for (&fp, &sp) in first.param_list().iter().zip(second.param_list().iter()) {
                    if !crate::compat::cpp_try!(self.same_ordering_type(
                        Some(fp),
                        Some(sp),
                        member_hiding,
                    )) {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn SpecializedEnclosing(qualifier: Option<&Scope>) -> Result<u32, BadAlloc> {
        let Some(qualifier) = qualifier else {
            return Ok(0);
        };
        if qualifier.kind != ScopeKind::Class {
            return Ok(0);
        }
        let Some(cls) = qualifier.entity.get_as::<ClassEntity>() else {
            return Ok(0);
        };
        let mut enclosing = super::analyzer_h::EnclosingSpecializations::new();
        crate::compat::cpp_try!(Analyzer::enclosing_specializations(
            Some(cls),
            &mut enclosing,
        ));
        let mut count = 0u32;
        for &facts in enclosing.as_slice() {
            count = count.wrapping_add(u32::from(!facts.explicit_specialization.get()));
        }
        Ok(count)
    }

    #[inline(never)]
    pub(super) fn specialized_class(
        &self,
        name: &'a Name,
        key: TokenKind,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let saved_deferral = self.access_deferral_.get();
        let pending = self.pending_access_.len();
        self.access_deferral_.set(if self.semantic() {
            Some(scope.as_ref())
        } else {
            None
        });
        let result =
            crate::compat::cpp_try!(self.lookup_name(name, scope, LookupFilter::Elaborated));
        self.pending_access_.truncate(pending);
        self.access_deferral_.set(saved_deferral);
        let binding = result.binding.must();
        let Some(entity_handle) = (binding.kind == BindingKind::Type)
            .then(|| binding.as_ref().entity.handle()?.downcast::<ClassEntity>())
            .flatten()
        else {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization names no class template specialization",
                ),
            ));
        };
        let entity = entity_handle.get();
        let Some(facts) = entity
            .templ
            .get()
            .filter(|f| f.role.get() == TemplateRole::Specialization)
        else {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization names no class template specialization",
                ),
            ));
        };
        let home = self.declaration_scope(scope.as_ref());
        let pattern_owner = facts.pattern.get().must().base.owner.get();
        let member = home.kind == ScopeKind::Class
            && pattern_owner.is_some_and(|owner| ptr::eq(owner, home));
        if facts.dependent.get() && !member {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization names no class template specialization",
                ),
            ));
        }
        if !facts.explicit_specialization.get()
            && facts.definition_state.get() != FactState::NotStarted
        {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization after the specialization's instantiation",
                ),
            ));
        }
        if (key == TokenKind::KW_UNION) != (entity.key.get() == TokenKind::KW_UNION) {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(c"class-key does not agree with the template's"),
            ));
        }
        if (home.kind == ScopeKind::Class && !member) || !Self::encloses(Some(home), pattern_owner)
        {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization outside its template's namespace",
                ),
            ));
        }
        facts.explicit_specialization.set(true);
        facts.definition_state.set(FactState::Done);
        Ok(Some(self.arena_.own_graph(entity_handle)))
    }

    pub(super) fn class_explicit_specialization(
        &self,
        specifier: RefNode<'a, ClassSpecifier>,
        scope: ArenaNode<'a, Scope>,
        out: &mut Specifiers<'a>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        self.explicit_specialization_.set(false);
        let spec_name = specifier.get().name.get().must().get();
        let Some(entity) =
            crate::compat::cpp_try!(self.specialized_class(spec_name, specifier.key, scope))
        else {
            return Ok(None);
        };
        let entity_ref = entity.as_ref();
        if !entity_ref.scope.is_null() {
            return Err(Self::error(
                self,
                spec_name.location,
                super::analyzer_h::Message::new(c"class redefinition"),
            ));
        }
        out.declared_binding = entity
            .get_same_link(|c| &c.templ)
            .must()
            .get_same_link(|t| &t.binding);
        self.visibility_attributes(
            entity.as_graph_ref().upcast(),
            specifier.get().attributes.get(),
            false,
        )?;
        let owner = entity.get_same_link(|c| &c.base.owner);
        crate::compat::cpp_try!(self.class_body(entity, specifier, owner, Some(scope)));
        Ok(Some(entity.upcast()))
    }

    #[inline(never)]
    pub(super) fn partial_specialization(
        &self,
        name: &'a Name,
        key: TokenKind,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let result =
            crate::compat::cpp_try!(self.lookup_bare_name(name, scope, LookupFilter::Elaborated,));
        let binding = result.binding.must();
        let primary = if binding.kind == BindingKind::Type {
            Self::class_template_of(binding.as_ref().entity.handle())
        } else {
            None
        };
        let class = match primary {
            Some(class)
                if {
                    let template = class.templ.get().must();
                    template.role.get() == TemplateRole::Template && !template.head.is_null()
                } =>
            {
                class
            }
            _ => {
                return Err(Self::error(
                    self,
                    name.location,
                    super::analyzer_h::Message::new(
                        c"a partial specialization of no class template",
                    ),
                ));
            }
        };
        if (key == TokenKind::KW_UNION) != (class.key.get() == TokenKind::KW_UNION) {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(c"class-key does not agree with the template's"),
            ));
        }
        if !Self::encloses(
            Some(self.declaration_scope(scope.as_ref().parent.get().must())),
            class.base.owner.get(),
        ) {
            return Err(Self::error(
                self,
                name.location,
                super::analyzer_h::Message::new(
                    c"a partial specialization outside its template's scope",
                ),
            ));
        }
        let class_node = self
            .types_
            .class_node(class.base.r#type.get().must())
            .must();
        let class_templ = class_node.get_same_link(|c| &c.templ).must();
        let class_head_node = class_templ.get_same_link(|t| &t.head).must();
        let class_head = class_head_node.as_ref();
        let mut given = TypeList::new();
        crate::compat::cpp_try!(self.template_arguments(
            name.last_component(),
            scope,
            &mut given,
            Some(class_head),
            None,
        ));
        crate::compat::cpp_try!(self.default_template_arguments(
            class_head_node,
            &mut given,
            name.location,
            None,
        ));
        let mut arguments = TypeList::new();
        crate::compat::cpp_try!(self.match_template_arguments(
            class_head,
            given.as_slice(),
            &mut arguments,
            true,
            name.location,
            false,
        ));
        if let Some(earlier) = crate::compat::cpp_try!(self.partial_of_arguments(
            class,
            arguments.as_slice(),
            scope,
            true,
        )) {
            let earlier_head = earlier.as_ref().templ.get().must().head.get().must();
            crate::compat::cpp_try!(self.merge_template_head(
                earlier_head,
                self.template_list_.get().must().get(),
                self.template_scope_.get().must(),
                name.location,
            ));
            crate::compat::cpp_try!(self.check_partial_arguments(
                class_head,
                earlier_head,
                arguments.as_slice(),
                name.location,
            ));
            return Ok(Some(earlier));
        }
        let mut params = SmallList::<ArenaNode<'a, TemplateParameterEntity>, 8>::new();
        for i in 0..self.template_entities_.len() {
            crate::compat::cpp_try!(params.push(self.template_entities_.at(i)));
        }
        let head = crate::compat::cpp_try!(self.template_head(
            self.template_list_.get().must().get(),
            self.template_scope_.get().must(),
            params.as_slice(),
        ));
        crate::compat::cpp_try!(self.check_partial_arguments(
            class_head,
            head.as_ref(),
            arguments.as_slice(),
            name.location,
        ));
        let entity = crate::compat::cpp_try!(self.new_class(
            class.key.get(),
            class.base.name.borrow(),
            class_node.get_same_link(|c| &c.base.owner),
        ));
        let facts =
            crate::compat::cpp_try!(self.class_template_facts(entity, TemplateRole::Partial));
        facts.set_same_link(|f| &f.pattern, Some(class_node));
        facts.set_same_link(|f| &f.head, Some(head));
        let stored_arguments =
            crate::compat::cpp_try!(self.arena_.copy_slice(arguments.as_slice()));
        facts.set_nullable_array(|f| &f.argument_record, Some(stored_arguments));
        facts.set_same_link(|f| &f.definition_parameters, Some(scope));
        facts.dependent.set(true);
        entity.set_cstr_link(|c| &c.label, class.label.as_cstr().map(BorrowedCStr::new));
        let key = SpecializationKey {
            primary: ptr::from_ref(&class.base),
            arguments: KeySlice::from_slice(stored_arguments),
        };
        if let Some(previous) = self.partial_arguments_.find_by(&key) {
            crate::compat::cpp_try!(self.partial_argument_predecessor_index_.set(
                entity.as_ptr().cast(),
                self.partial_argument_predecessors_.len() as u32,
            ));
            crate::compat::cpp_try!(self.partial_argument_predecessors_.push(previous));
            let _ = self.partial_arguments_.replace_by(&key, entity);
        } else {
            crate::compat::cpp_try!(self.partial_arguments_.insert(&key, &entity));
        }
        let index_key =
            self.partial_index_key(class_head, facts.as_ref().argument_types().unwrap_or(&[]));
        let former = crate::compat::cpp_try!(
            self.index_partial(
                &class.base,
                entity.upcast::<Entity>(),
                index_key,
                class_templ
                    .get_same_link(|f| &f.partials)
                    .map(ArenaNode::upcast),
                &class_templ.as_ref().partial_positions,
            )
        )
        .and_then(ArenaNode::downcast::<ClassEntity>);
        if index_key.is_some() {
            facts.set_same_link(|f| &f.next_partial, former);
        } else if let Some(former) = former {
            former
                .get_same_link(|c| &c.templ)
                .must()
                .set_same_link(|f| &f.next_partial, Some(entity));
        } else {
            class_templ.set_same_link(|f| &f.partials, Some(entity));
        }
        Ok(Some(entity))
    }

    #[inline(never)]
    pub(super) fn class_partial_specialization(
        &self,
        specifier: RefNode<'a, ClassSpecifier>,
        scope: ArenaNode<'a, Scope>,
        out: &mut Specifiers<'a>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let spec_name = specifier.get().name.get().must().get();
        if self.explicit_specialization_.get() {
            self.explicit_specialization_.set(false);
            let saved_deferral = self.access_deferral_.get();
            let pending = self.pending_access_.len();
            self.access_deferral_.set(if self.semantic() {
                Some(scope.as_ref())
            } else {
                None
            });
            let qualifier = if spec_name.qualified() {
                crate::compat::cpp_try!(self.name_prefix_of(spec_name, scope, true))
                    .scope
                    .map(GraphRef::get)
            } else {
                None
            };
            self.pending_access_.truncate(pending);
            self.access_deferral_.set(saved_deferral);
            if qualifier.is_none() || !Self::instance_class(qualifier) {
                return Err(Self::error(
                    self,
                    spec_name.location,
                    super::analyzer_h::Message::new(
                        c"a partial specialization under template<> of no member template of a class template specialization",
                    ),
                ));
            }
            if self.specialization_levels_.get()
                != crate::compat::cpp_try!(Self::SpecializedEnclosing(qualifier))
            {
                return Err(Self::error(
                    self,
                    spec_name.location,
                    super::analyzer_h::Message::new(
                        c"a member template's partial specialization with the wrong number of template<>",
                    ),
                ));
            }
        }
        let Some(entity) =
            crate::compat::cpp_try!(self.partial_specialization(spec_name, specifier.key, scope))
        else {
            return Ok(None);
        };
        let facts = entity.get_same_link(|c| &c.templ).must();
        if !facts.as_ref().definition.is_null() {
            return Err(Self::error(
                self,
                spec_name.location,
                super::analyzer_h::Message::new(c"class redefinition"),
            ));
        }
        facts.set_link_ref_node(|f| &f.definition, Some(specifier));
        facts.set_same_link(|f| &f.definition_parameters, Some(scope));
        self.visibility_attributes(
            entity.as_graph_ref().upcast(),
            specifier.get().attributes.get(),
            false,
        )?;
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Type,
            entity.as_ref().base.name.borrow(),
            Some(entity.upcast()),
            entity.as_ref().base.r#type.get(),
        ));
        Binding::set_hidden(binding.as_ref(), true);
        binding.key.set(specifier.key);
        facts.set_same_link(|f| &f.binding, Some(binding));
        out.declared_binding = Some(binding);
        let owner_node_opt = entity.get_same_link(|c| &c.base.owner);
        let owner_ref = owner_node_opt.map(ArenaNode::as_ref);
        if !spec_name.qualified() && Self::WithinInstance(owner_ref) {
            let stored = crate::compat::cpp_try!(self.member_partial_pattern(specifier));
            facts.set_same_link(|f| &f.partial, stored);
            facts.set_link_ref_node(|f| &f.definition, None);
            return Ok(Some(entity.upcast()));
        }
        if owner_ref.is_some_and(|owner| owner.kind == ScopeKind::Class) {
            crate::compat::cpp_try!(self.member_partial_definitions_.set(
                specifier.as_ptr().cast(),
                self.member_partial_patterns_.len() as u32,
            ));
            crate::compat::cpp_try!(self.member_partial_patterns_.push(entity));
        }
        let parent = if spec_name.qualified() {
            let owner_node = owner_node_opt.must();
            crate::compat::cpp_try!(self.qualified_lookup_scope(owner_node, scope))
        } else {
            scope
        };
        crate::compat::cpp_try!(self.class_body(entity, specifier, Some(parent), Some(scope),));
        let stored = self.definition_point();
        facts.as_ref().definition_ordinal().set(stored);
        Ok(Some(entity.upcast()))
    }

    pub(super) fn member_partial_pattern(
        &self,
        specifier: RefNode<'a, ClassSpecifier>,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, BadAlloc> {
        let Some(active) = self.class_instantiations_.last() else {
            return Ok(None);
        };
        let pattern_members = active.pattern.get().members.as_slice();
        let copy_members = active.copy.get().members.as_slice();
        let idx = active.declared as usize;
        if idx >= pattern_members.len() {
            return Ok(None);
        }
        let mut declaration = pattern_members[idx].get().must();
        let mut copy = copy_members[idx].get().must();
        while IsTemplateDeclaration(declaration.kind) && IsTemplateDeclaration(copy.kind) {
            declaration = declaration
                .cast::<TemplateDecl>()
                .get()
                .declaration
                .get()
                .must();
            copy = copy.cast::<TemplateDecl>().get().declaration.get().must();
        }
        if declaration.kind != DeclKind::Class
            || copy.kind != DeclKind::Class
            || copy
                .cast::<ClassDecl>()
                .specifier
                .class_specifier_ptr()
                .cast_const()
                != specifier.as_ptr().cast_const()
        {
            return Ok(None);
        }
        let source = declaration
            .cast::<ClassDecl>()
            .specifier
            .class_specifier_ptr();
        let index = self.member_partial_definitions_.find(source.cast());
        if index == PointerMap::kMissing {
            return Ok(None);
        }
        crate::compat::cpp_try!(
            self.member_partial_definitions_
                .set(specifier.as_ptr().cast(), index)
        );
        Ok(Some(self.member_partial_patterns_.at(index as usize)))
    }

    #[inline(never)]
    pub(super) fn matching_partial(
        &self,
        templ_node: ArenaNode<'a, ClassEntity>,
        arguments: &[Option<&'a Type>],
        deduced: &mut TypeList<'a>,
        instance: Option<&'a ClassEntity>,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let templ = templ_node.as_ref();
        let mut lists = SmallList::<ArenaNode<'a, Entity>, 4>::new();
        let templ_facts_node = templ_node.get_same_link(|c| &c.templ).must();
        let templ_facts = templ_facts_node.as_ref();
        if let Some(partials) = templ_facts_node.get_same_link(|t| &t.partials) {
            crate::compat::cpp_try!(lists.push(partials.upcast()));
        }
        crate::compat::cpp_try!(self.indexed_partials(
            &templ.base,
            templ_facts.partial_positions.get(),
            arguments,
            &mut lists,
        ));
        let mut matches = SmallList::<ArenaNode<'a, ClassEntity>, 4>::new();
        let mut best: Option<ArenaNode<'a, ClassEntity>> = None;
        for &list_head in lists.as_slice() {
            let mut partial = Some(list_head.cast::<ClassEntity>());
            while let Some(current) = partial {
                let current_facts_node = current.get_same_link(|c| &c.templ).must();
                let current_facts = current_facts_node.as_ref();
                if instance.is_some()
                    && let Some(def_params) = current_facts.definition_parameters.get()
                    && self.declaration_scope(def_params).kind == ScopeKind::Class
                {
                    partial = current_facts_node.get_same_link(|t| &t.next_partial);
                    continue;
                }
                let mut trial = TypeList::new();
                if !crate::compat::cpp_try!(self.deduce_partial(
                    current.as_ref(),
                    arguments,
                    &mut trial,
                    instance,
                )) {
                    partial = current_facts_node.get_same_link(|t| &t.next_partial);
                    continue;
                }
                crate::compat::cpp_try!(matches.push(current));
                let replace = match best {
                    None => true,
                    Some(b) => {
                        crate::compat::cpp_try!(
                            self.partial_at_least_as_specialized(current.as_ref(), b.as_ref())
                        ) && !crate::compat::cpp_try!(
                            self.partial_at_least_as_specialized(b.as_ref(), current.as_ref())
                        )
                    }
                };
                if replace {
                    best = Some(current);
                    crate::compat::cpp_try!(deduced.try_clone_from(&trial));
                }
                partial = current_facts_node.get_same_link(|t| &t.next_partial);
            }
        }
        if let Some(best_node) = best {
            for &other in matches.as_slice() {
                if other != best_node
                    && (!crate::compat::cpp_try!(
                        self.partial_at_least_as_specialized(best_node.as_ref(), other.as_ref())
                    ) || crate::compat::cpp_try!(
                        self.partial_at_least_as_specialized(other.as_ref(), best_node.as_ref())
                    ))
                {
                    return Err(Self::error(
                        self,
                        0,
                        super::analyzer_h::Message::new(
                            c"a specialization matches several partial specializations, none more specialized",
                        ),
                    ));
                }
            }
        }
        Ok(best)
    }

    pub(super) fn deduce_partial(
        &self,
        partial: &'a ClassEntity,
        arguments: &[Option<&'a Type>],
        deduced: &mut TypeList<'a>,
        instance: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .partial_candidates
                .set(self.graph_.partial_candidates.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .partial_candidates
                .update(|mut counter| *counter.pre_increment());
        }
        let facts = partial.templ.get().must();
        let saved = self.substitution_context_.get();
        self.substitution_context_
            .set(facts.pattern.get().map(SubstitutionContext::Class));
        let head = facts.head.get().must();
        let matched = if let Some(instance) = instance {
            let mut pattern = TypeList::new();
            crate::compat::cpp_try!(self.enclosing_substitution(
                facts.argument_types().unwrap_or(&[]),
                instance,
                &mut pattern,
            ));
            crate::compat::cpp_try!(self.deduce_partial_arguments(
                head,
                pattern.as_slice(),
                arguments,
                deduced,
            ))
        } else {
            crate::compat::cpp_try!(self.deduce_partial_arguments(
                head,
                facts.argument_types().unwrap_or(&[]),
                arguments,
                deduced,
            ))
        };
        self.substitution_context_.set(saved);
        Ok(matched
            && (!self.cxx20_.get()
                || crate::compat::cpp_try!(self.template_constraints_satisfied(
                    Some(head),
                    deduced,
                    0,
                ))))
    }

    pub(super) fn partial_at_least_as_specialized(
        &self,
        first: &'a ClassEntity,
        second: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let first_facts = first.templ.get().must();
        let second_facts = second.templ.get().must();
        self.partial_ordered(
            &first.base,
            first_facts.head.get().must(),
            first_facts.argument_types().unwrap_or(&[]),
            &second.base,
            second_facts.head.get().must(),
            second_facts.argument_types().unwrap_or(&[]),
        )
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn explicit_specialization(
        &self,
        decl: Node<'a, TemplateDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let home = self.declaration_scope(scope.as_ref()).kind;
        if home != ScopeKind::Namespace && home != ScopeKind::Class {
            return Err(Self::error(
                self,
                decl.base_.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization outside namespace or class scope",
                ),
            ));
        }
        if self.template_depth_.get() != 0 && home != ScopeKind::Class {
            return Err(Self::error(
                self,
                decl.base_.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization in a template is not supported",
                ),
            ));
        }
        if decl.declaration.get().is_some_and(Self::FriendDeclaration) {
            return Err(Self::error(
                self,
                decl.base_.location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization declaration cannot be a friend",
                ),
            ));
        }
        let saved = self.explicit_specialization_.get();
        let saved_levels = self.specialization_levels_.get();
        self.explicit_specialization_.set(true);
        self.specialization_levels_
            .set(self.specialization_levels_.get().wrapping_add(1));
        crate::compat::cpp_try!(self.declaration(decl.get().declaration.get().must(), scope));
        self.explicit_specialization_.set(saved);
        self.specialization_levels_.set(saved_levels);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn explicit_function_specialization(
        &self,
        specifiers: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        definition: bool,
        location: u32,
        deleted: bool,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        self.explicit_specialization_.set(false);
        let info_name = info.name.must().get();
        let info_type = info.r#type.must();
        let last = info_name.last_component();
        let mut function: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut key: Option<&'a Identifier> = None;
        if let Some(qualifier) = info.qualifier
            && Self::instance_class(Some(qualifier.as_ref()))
            && !last.has_arguments
        {
            let where_ = crate::compat::cpp_try!(self.declarator_target(
                Some(info_name),
                Some(qualifier),
                scope,
                location,
            ));
            let name = crate::compat::cpp_try!(self.declared_name(info_name, where_.as_ref()));
            key = name.key;
            crate::compat::cpp_try!(self.implicit_members_for(where_.as_ref(), key));
            let signature = if name.kind == NameComponentKind::Conversion {
                info_type.canonical_type()
            } else {
                crate::compat::cpp_try!(self.signature_of(info_type))
            };
            let same = key.and_then(|k| {
                self.names_
                    .overload(where_.as_ref(), k, ptr::from_ref(signature), ptr::null())
            });
            if let Some(same) = same
                && same.binding.get().must().entity.get().must().owner.ptr() == where_.as_ptr()
            {
                if self.specialization_levels_.get()
                    != crate::compat::cpp_try!(Self::SpecializedEnclosing(Some(where_.as_ref())))
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicit specialization of a member with the wrong number of template<>",
                        ),
                    ));
                }
                let found_node = same
                    .get_same_link(|s| &s.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                if !found_node.explicit_specialization.get()
                    && (!found_node.instantiated.get()
                        || found_node.instantiation.get() != FactState::NotStarted)
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicit specialization after the member's instantiation",
                        ),
                    ));
                }
                function = Some(found_node);
            }
        }
        let of_template = function.is_none();
        let function = match function {
            Some(function) => function,
            None => {
                key = crate::compat::cpp_try!(self.specialization_key(info_name));
                let Some(found) =
                    crate::compat::cpp_try!(self.declared_specialization(info, scope, location))
                else {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicit specialization matches no function template",
                        ),
                    ));
                };
                if self.specialization_levels_.get()
                    != crate::compat::cpp_try!(Self::SpecializedEnclosing(
                        info.qualifier.map(ArenaNode::as_ref)
                    ))
                    .wrapping_add(1)
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicit specialization of a function template with the wrong number of template<>",
                        ),
                    ));
                }
                if if found.explicit_specialization.get() {
                    definition && found.defined.get()
                } else {
                    found.instantiation.get() != FactState::NotStarted
                } {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicit specialization after the specialization's instantiation or definition",
                        ),
                    ));
                }
                found
            }
        };
        let home = self.declaration_scope(scope.as_ref());
        let home_ptr = ptr::from_ref(home);
        if home.kind == ScopeKind::Class
            && function.as_ref().base.owner.ptr().cast_const() != home_ptr
        {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization outside its primary template's definition scope",
                ),
            ));
        }
        crate::compat::cpp_try!(
            self.check_specialization_namespace(info, function, home, location)
        );
        if deleted && function.explicit_specialization.get() {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"deleted definition of a specialization declared before",
                ),
            ));
        }
        if definition && function.defined.get() && function.explicit_specialization.get() {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"redefinition of a function"),
            ));
        }
        if self.semantic() && self.template_depth_.get() == 0 {
            crate::compat::cpp_try!(self.check_redeclared_exceptions(
                function.as_ref(),
                info,
                info.after.unwrap_or(scope),
                location,
            ));
        }
        if let Some(params) = info.parameters {
            for param_child in params.parameters.as_slice() {
                if !param_child.get().must().default_argument.is_null() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"a default argument in an explicit specialization",
                        ),
                    ));
                }
            }
        }
        if !function.explicit_specialization.get() {
            function.defined.set(false);
            function.set_identity_link(|f| &f.body, None);
            function.inline_member.set(false);
        }
        function
            .deleted
            .set((function.explicit_specialization.get() && function.deleted.get()) || deleted);
        if of_template && !function.explicit_specialization.get() {
            function.noreturn().set(false);
            function.effects.set(FunctionEffect::Default);
            function.returns_nonnull.set(false);
            function.noalias_result.set(false);
            function.no_inline.set(false);
            function.cold.set(false);
            function.naked().set(false);
        }
        function.is_inline.set(
            (function.explicit_specialization.get() && function.is_inline.get())
                || specifiers.is_inline
                || specifiers.is_constexpr,
        );
        function.explicit_specialization.set(true);
        function.instantiated.set(false);
        function.is_constexpr.set(specifiers.is_constexpr);
        function.is_consteval().set(specifiers.is_consteval);
        function
            .placeholder_result
            .set(self.holds_auto(info_type.element_type()));
        function
            .defined
            .set(function.defined.get() || definition || deleted);
        if let Some(params) = info.parameters {
            function.set_link_ref_node(|f| &f.parameters, Some(params));
        }
        if self.semantic() {
            crate::compat::cpp_try!(self.check_operator_declaration(
                function.as_ref(),
                location,
                None,
            ));
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Function,
            key,
            Some(function.upcast()),
            Some(info_type),
        ));
        Binding::set_hidden(binding.as_ref(), true);
        function.copy_same_link(|f| &f.base.owner, binding, |b| &b.declared_in);
        Ok(Some(binding))
    }

    fn check_specialization_namespace(
        &self,
        info: &DeclaratorInfo<'a>,
        function: ArenaNode<'a, FunctionEntity>,
        home: &'a Scope,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if home.kind == ScopeKind::Namespace {
            let target = info.qualifier.map_or(home, ArenaNode::as_ref);
            let target_ptr = ptr::from_ref(target);
            let mut owner = function.as_ref().base.owner.get();
            while owner.map(ptr::from_ref) != Some(target_ptr)
                && let Some(owner_scope) = owner
                && owner_scope.kind == ScopeKind::Namespace
                && owner_scope
                    .entity
                    .get_as::<NamespaceEntity>()
                    .is_some_and(|ns| ns.is_inline.get())
            {
                owner = owner_scope.parent.get();
            }
            if owner.map(ptr::from_ref) != Some(target_ptr)
                || !Self::encloses(Some(home), Some(target))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"an explicit specialization outside its primary template's definition scope",
                    ),
                ));
            }
        }

        Ok(())
    }

    #[inline(never)]
    pub(super) fn declared_specialization(
        &self,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let info_name = info.name.must().get();
        let info_type = info.r#type.must();
        let last = info_name.last_component();
        let mut key = crate::compat::cpp_try!(self.specialization_key(info_name));
        if let Some(qualifier) = info.qualifier
            && qualifier.as_ref().kind == ScopeKind::Class
            && let Some(qual_entity) = qualifier.as_ref().entity.get()
            && last.kind == NameComponentKind::Identifier
            && qual_entity.name.borrow().map(ptr::from_ref) == key.map(ptr::from_ref)
        {
            key = self.constructor_key_.get();
        }
        let mut explicit_arguments = TypeList::new();
        let saved_class = self.declaration_class_.get();
        if let Some(qualifier) = info.qualifier
            && qualifier.as_ref().kind == ScopeKind::Class
            && scope_ref.kind == ScopeKind::Namespace
        {
            self.declaration_class_.set(Some(qualifier.as_ref()));
        }
        if last.has_arguments {
            crate::compat::cpp_try!(self.template_arguments(
                last,
                scope,
                &mut explicit_arguments,
                None,
                None,
            ));
        }
        self.declaration_class_.set(saved_class);
        let key = key.must();
        let found = if let Some(qualifier) = info.qualifier {
            crate::compat::cpp_try!(self.names_.qualified(
                qualifier.as_ref(),
                key,
                LookupFilter::Ordinary,
            ))
        } else {
            crate::compat::cpp_try!(
                self.names_
                    .unqualified(scope_ref, key, LookupFilter::Ordinary,)
            )
        };
        let mut function: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut node = found.functions;
        while let Some(current) = node {
            let primary_node = current
                .get_same_link(|n| &n.binding)
                .must()
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            if !primary_node.templated.get() {
                node = current.get_same_link(|n| &n.next);
                continue;
            }
            let candidate = {
                let soft = SoftSubstitution::new(self);
                let candidate = crate::compat::cpp_try!(self.deduce_for_declaration(
                    primary_node,
                    Some(&explicit_arguments),
                    info_type,
                ));
                if soft.failed() { None } else { candidate }
            };
            let Some(candidate) = candidate else {
                node = current.get_same_link(|n| &n.next);
                continue;
            };
            if function.is_some_and(|f| f == candidate) {
                node = current.get_same_link(|n| &n.next);
                continue;
            }
            if let Some(prev) = function {
                let cand_primary = candidate.as_ref().primary.get().must();
                let prev_primary = prev.as_ref().primary.get().must();
                let forward = crate::compat::cpp_try!(self.at_least_as_specialized(
                    cand_primary,
                    prev_primary,
                    info_type.param_count(),
                    super::analysis_records_h::Ordering::Call,
                ));
                let backward = crate::compat::cpp_try!(self.at_least_as_specialized(
                    prev_primary,
                    cand_primary,
                    info_type.param_count(),
                    super::analysis_records_h::Ordering::Call,
                ));
                if forward == backward {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"a declaration matches several function templates",
                        ),
                    ));
                }
                if !forward {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
            }
            function = Some(candidate);
            node = current.get_same_link(|n| &n.next);
        }
        Ok(function)
    }

    #[inline(never)]
    pub(super) fn explicit_function_instantiation(
        &self,
        decl: Node<'a, ExplicitInstantiationDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let inner = decl.get().declaration.get().must();
        let mut specifiers = Specifiers::zeroed();

        let attributes;
        let declarator_form;
        let saved_deferral = self.access_deferral_.get();
        let pending = self.pending_access_.len();
        self.access_deferral_.set(if self.semantic() {
            Some(scope.as_ref())
        } else {
            None
        });
        let info = if inner.kind == DeclKind::Simple {
            let simple = inner.cast::<SimpleDecl>();
            let decls = simple.get().declarators.as_slice();
            if decls.len() != 1 || !decls[0].initializer.is_null() {
                return Err(Self::error(
                    self,
                    inner.location,
                    super::analyzer_h::Message::new(
                        c"an explicit instantiation declares one function or variable",
                    ),
                ));
            }
            specifiers = Specifiers::zeroed();
            crate::compat::cpp_try!(self.specifiers(
                simple.get().specifiers.view(),
                scope,
                &mut specifiers,
                false,
                false,
            ));
            let Some(spec_ty) = specifiers.r#type else {
                return Err(Self::error(
                    self,
                    inner.location,
                    super::analyzer_h::Message::new(c"an explicit instantiation without a type"),
                ));
            };
            attributes = simple.get().attributes.get();
            declarator_form = decls[0].declarator.get();
            crate::compat::cpp_try!(self.declarator(
                declarator_form.map(RefNode::get),
                Some(spec_ty),
                scope,
                inner.location,
                Some(&specifiers),
                DeclaratorUse::Declaration,
            ))
        } else if inner.kind == DeclKind::SpecialMember {
            let member = inner.cast::<SpecialMemberDecl>();
            if member.definition || !member.initializer.is_null() {
                return Err(Self::error(
                    self,
                    inner.location,
                    super::analyzer_h::Message::new(c"an explicit instantiation with a definition"),
                ));
            }
            let member_name = member.get().name.get().must().get();
            let last = member_name.last_component();
            let mut result = self.types_.fundamental_ref(FundamentalType::Void);
            if last.kind == NameComponentKind::Conversion {
                let prefix = if member_name.qualified() {
                    crate::compat::cpp_try!(self.name_prefix_of(member_name, scope, true))
                } else {
                    NamePrefix {
                        scope: Some(self.declaration_scope_node(scope).as_graph_ref()),
                        entity: None,
                        dependent: None,
                    }
                };
                let prefix_scope = prefix.scope.map_or(scope, |s| self.arena_.own_graph(s));
                result = crate::compat::cpp_try!(
                    self.type_id(last.conversion().must().get(), prefix_scope,)
                );
            }
            attributes = member.get().attributes.get();
            declarator_form = member.get().declarator.get();
            crate::compat::cpp_try!(self.declarator(
                declarator_form.map(RefNode::get),
                result,
                scope,
                inner.location,
                None,
                DeclaratorUse::Declaration,
            ))
        } else {
            return Err(Self::error(
                self,
                inner.location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation of no class, function or variable",
                ),
            ));
        };
        let Some(info_name) = info.name else {
            return Err(Self::error(
                self,
                inner.location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation of no function or variable",
                ),
            ));
        };
        let variable = if info.r#type.must().kind != TypeKind::Function {
            crate::compat::cpp_try!(self.lookup_name(
                info_name.get(),
                scope,
                LookupFilter::Ordinary,
            ))
            .binding
        } else {
            None
        };
        let function = if variable.is_none() {
            crate::compat::cpp_try!(self.instantiated_function(&info, scope, inner.location))
        } else {
            None
        };
        self.pending_access_.truncate(pending);
        self.access_deferral_.set(saved_deferral);
        if let Some(variable) = variable {
            return self.explicit_variable_instantiation(
                decl,
                &info,
                &specifiers,
                variable.as_ref(),
                scope,
            );
        }
        let function = function.must();
        if specifiers.is_inline
            || specifiers.is_constexpr
            || specifiers.is_static
            || specifiers.is_extern
        {
            return Err(Self::error(
                self,
                inner.location,
                super::analyzer_h::Message::new(
                    c"a specifier an explicit instantiation may not have",
                ),
            ));
        }
        if !Self::encloses(
            Some(self.declaration_scope(scope.as_ref())),
            function
                .as_ref()
                .base
                .owner
                .get()
                .map(Self::enclosing_namespace),
        ) {
            return Err(Self::error(
                self,
                inner.location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation outside its template's namespace",
                ),
            ));
        }
        if self.semantic() {
            crate::compat::cpp_try!(self.check_operator_declaration(
                function.as_ref(),
                inner.location,
                None,
            ));
        }
        if function.explicit_specialization.get() {
            return Ok(());
        }
        self.visibility_attributes(function.as_graph_ref().upcast(), attributes, false)?;
        let mut part = declarator_form;
        while let Some(current) = part {
            self.visibility_attributes(
                function.as_graph_ref().upcast(),
                current.get().attributes.get(),
                false,
            )?;
            part = current.get().nested.get();
        }
        if decl.is_extern {
            if function.explicit_instantiation.get() {
                return Err(Self::error(
                    self,
                    inner.location,
                    super::analyzer_h::Message::new(
                        c"an explicit instantiation declaration after the definition",
                    ),
                ));
            }
            function.extern_instantiation.set(true);
            return Ok(());
        }
        if function.explicit_instantiation.get() {
            return Err(Self::error(
                self,
                inner.location,
                super::analyzer_h::Message::new(c"a specialization explicitly instantiated twice"),
            ));
        }
        function.explicit_instantiation.set(true);
        crate::compat::cpp_try!(self.explicit_instantiations_.push(function.as_ref()));
        crate::compat::cpp_try!(self.named_instantiations_.push(NamedInstantiation {
            function,
            location: inner.location,
        }));
        Ok(())
    }

    pub(super) fn explicit_variable_instantiation(
        &self,
        decl: Node<'a, ExplicitInstantiationDecl>,
        info: &DeclaratorInfo<'a>,
        specifiers: &Specifiers<'a>,
        found: &'a Binding,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let location = decl.declaration.get().must().location;
        let variable = if found.kind == BindingKind::Variable {
            found.entity.get_as::<VariableEntity>()
        } else {
            None
        };
        let Some(variable) = variable else {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation names no static data member or variable template specialization",
                ),
            ));
        };
        let Some(facts) = variable.templ.get() else {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation names no static data member or variable template specialization",
                ),
            ));
        };
        if facts.pattern.is_null() {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation names no static data member or variable template specialization",
                ),
            ));
        }
        if !ptr::eq(
            variable.base.r#type.get().must().canonical_type(),
            info.r#type.must().canonical_type(),
        ) {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation's type differs from the variable's",
                ),
            ));
        }
        if specifiers.is_inline
            || specifiers.is_constexpr
            || specifiers.is_static
            || specifiers.is_extern
        {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"a specifier an explicit instantiation may not have",
                ),
            ));
        }
        if !Self::encloses(
            Some(self.declaration_scope(scope.as_ref())),
            variable.base.owner.get().map(Self::enclosing_namespace),
        ) {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation outside its template's namespace",
                ),
            ));
        }
        if decl.is_extern {
            return Ok(());
        }
        if !crate::compat::cpp_try!(self.instantiate_variable(variable)) {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation of a variable whose template's definition is not available",
                ),
            ));
        }
        facts.explicit_definition.set(true);
        if !facts.demanded.get() {
            facts.demanded.set(true);
            crate::compat::cpp_try!(self.demanded_variables_.push(variable));
        }
        Ok(())
    }

    pub(super) fn instantiated_function(
        &self,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let info_name = info.name.must().get();
        let info_type = info.r#type.must();
        let last = info_name.last_component();
        if let Some(qualifier) = info.qualifier
            && Self::instance_class(Some(qualifier.as_ref()))
            && !last.has_arguments
        {
            let name = crate::compat::cpp_try!(self.declared_name(info_name, qualifier.as_ref()));
            crate::compat::cpp_try!(self.implicit_members_for(qualifier.as_ref(), name.key));
            let signature = if name.kind == NameComponentKind::Conversion {
                info_type.canonical_type()
            } else {
                crate::compat::cpp_try!(self.signature_of(info_type))
            };
            let same = name.key.and_then(|k| {
                self.names_
                    .overload(qualifier.as_ref(), k, ptr::from_ref(signature), ptr::null())
            });
            if let Some(same) = same
                && same.binding.get().must().entity.get().must().owner.ptr() == qualifier.as_ptr()
            {
                let function_node = same
                    .get_same_link(|s| &s.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                let function = function_node.as_ref();
                if !ptr::eq(
                    function
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .element_type()
                        .must(),
                    info_type.canonical_type().element_type().must(),
                ) {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicit instantiation's return type differs from the member's",
                        ),
                    ));
                }
                if !function.instantiated.get() && !function.explicit_specialization.get() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicit instantiation of a member that is not instantiated",
                        ),
                    ));
                }
                return Ok(Some(function_node));
            }
        }
        let Some(function) =
            crate::compat::cpp_try!(self.declared_specialization(info, scope, location))
        else {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit instantiation matches no function template specialization",
                ),
            ));
        };
        Ok(Some(function))
    }

    pub(super) fn InstantiationSuppressed_function(function: &FunctionEntity) -> bool {
        if !function.instantiated.get()
            || function.explicit_instantiation.get()
            || function.is_inline.get()
            || Self::Excluded(function)
        {
            return false;
        }
        let pattern = pattern_view(function);
        if function.always_inline().get()
            || pattern.is_some_and(|p| p.always_inline().get())
            || function
                .primary
                .get()
                .is_some_and(|p| p.always_inline().get())
        {
            return false;
        }
        if function.extern_instantiation.get() {
            return true;
        }
        let Some(owner) = function.base.owner.get() else {
            return false;
        };
        if pattern.is_none() || owner.kind != ScopeKind::Class {
            return false;
        }
        let Some(facts) = owner
            .entity
            .get_as::<ClassEntity>()
            .and_then(|c| c.templ.get())
        else {
            return false;
        };
        facts.extern_instantiation.get() && !facts.explicit_instantiation.get()
    }

    pub(super) fn InstantiationSuppressed_variable(variable: &VariableEntity) -> bool {
        let Some(facts) = variable.templ.get() else {
            return false;
        };
        if facts.pattern.is_null() || facts.argument_types().is_some() {
            return false;
        }
        let Some(owner_scope) = variable.base.owner.get() else {
            return false;
        };
        if owner_scope.kind != ScopeKind::Class {
            return false;
        }
        let Some(owner) = owner_scope
            .entity
            .get_as::<ClassEntity>()
            .and_then(|c| c.templ.get())
        else {
            return false;
        };
        owner.extern_instantiation.get() && !owner.explicit_instantiation.get()
    }

    pub fn OriginalStorageAvailable(variable: &VariableEntity) -> bool {
        let Some(owner) = variable.base.owner.get() else {
            return false;
        };
        if variable.base.r#type.get().must().is_reference()
            || (owner.kind != ScopeKind::Namespace && owner.kind != ScopeKind::Class)
        {
            return false;
        }
        variable.defined.get()
            || variable
                .templ
                .get()
                .and_then(|def| def.pattern.get())
                .is_some_and(|pat| {
                    pat.defined.get() && !Self::InstantiationSuppressed_variable(variable)
                })
    }

    #[inline(never)]
    pub(super) fn member_template_specialization(
        &self,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        definition: bool,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        self.explicit_specialization_.set(false);
        let Some(qualifier) = info
            .qualifier
            .filter(|q| Self::instance_class(Some(q.as_ref())))
        else {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization of a member template outside a class template specialization",
                ),
            ));
        };
        let info_name = info.name.must().get();
        let info_type = info.r#type.must();
        let name = crate::compat::cpp_try!(self.declared_name(info_name, qualifier.as_ref()));
        let declared = crate::compat::cpp_try!(self.declared_type(info_type));
        let mut params = SmallList::<&'a TemplateParameterEntity, 8>::new();
        for i in 0..self.template_entities_.len() {
            crate::compat::cpp_try!(params.push(self.template_entities_.at(i).as_ref()));
        }
        let shape = crate::compat::cpp_try!(self.template_shape(params.as_slice()));
        let same = name.key.and_then(|k| {
            self.names_.overload(
                qualifier.as_ref(),
                k,
                ptr::from_ref(declared),
                ptr::from_ref(shape),
            )
        });
        let Some(same) = same.filter(|same| {
            same.binding.get().must().entity.get().must().owner.ptr() == qualifier.as_ptr()
        }) else {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicit specialization matches no member template of the class template specialization",
                ),
            ));
        };
        let same_binding = same.get_same_link(|s| &s.binding).must();
        let function_node = same_binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<FunctionEntity>();
        let function = function_node.as_ref();
        if definition && function.explicit_specialization.get() && function.defined.get() {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"redefinition of a function"),
            ));
        }
        if function.explicit_specialization.get() && function.defined.get() && !definition {
            return Ok(Some(same_binding));
        }
        function.explicit_specialization.set(true);
        if definition {
            function_node.defined.set(true);
            function_node.set_identity_link(|f| &f.body, None);
            function_node.set_same_link(|f| &f.template_parameters, Some(scope));
            if let Some(params) = info.parameters {
                function_node.set_link_ref_node(|f| &f.parameters, Some(params));
            }
            crate::compat::cpp_try!(self.function_template_facts(function_node))
                .set_same_link(|f| &f.pattern, None);
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Function,
            name.key,
            Some(function_node.upcast()),
            Some(info_type),
        ));
        Binding::set_hidden(binding.as_ref(), true);
        function_node.copy_same_link(|f| &f.base.owner, binding, |b| &b.declared_in);
        Ok(Some(binding))
    }

    pub(super) fn deduce_for_declaration(
        &self,
        primary: ArenaNode<'a, FunctionEntity>,
        explicit_arguments: Option<&TypeList<'a>>,
        ty: &'a Type,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let primary_ref = primary.as_ref();
        let Some(head) = head_of(primary_ref) else {
            return Ok(None);
        };
        let mut declared = ty.canonical_type();
        let mut written = if primary_ref.placeholder_result.get()
            && let Some(def_ty) = primary_ref.templ.get().must().definition_type.get()
        {
            def_ty.canonical_type()
        } else {
            primary_ref.base.r#type.get().must().canonical_type()
        };
        let placeholder = self.holds_auto(declared.element_type());
        if if placeholder {
            written.element.ptr() != declared.element.ptr()
        } else {
            self.holds_auto(written.element_type())
        } {
            return Ok(None);
        }
        if placeholder {
            declared = crate::compat::cpp_try!(self.signature_of(declared));
            written = crate::compat::cpp_try!(self.signature_of(written));
        }
        let head_params = head.parameter_list();
        let mut arguments =
            crate::compat::cpp_try!(TypeList::try_with_len(head_params.len(), None));
        let mut converted = TypeList::new();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            explicit_arguments.map_or(&[][..], TypeList::as_slice),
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
        let depth = head_params
            .first()
            .map_or(0, |param| u32::from(param.depth.get()));
        let pattern = crate::compat::cpp_try!(self.declaration_pattern(written, declared, depth));
        for ((dst, &conv), &param) in arguments
            .as_mut_slice()
            .iter_mut()
            .zip(converted.as_slice().iter())
            .zip(head_params.iter())
        {
            if let Some(value) = conv
                && param.pack.get()
                && value.kind == TypeKind::Pack
            {
                *dst = None;
            }
        }
        let mut deduced = crate::compat::cpp_try!(self.deduce_type(
            pattern,
            declared,
            depth,
            &mut arguments,
            false
        ));
        for ((&arg_opt, &conv), &param) in arguments
            .as_slice()
            .iter()
            .zip(converted.as_slice().iter())
            .zip(head_params.iter())
        {
            if !deduced {
                break;
            }
            let Some(given) = conv else {
                continue;
            };
            if arg_opt.is_some_and(|found| ptr::eq(found, given))
                || !param.pack.get()
                || given.kind != TypeKind::Pack
            {
                continue;
            }
            deduced = arg_opt.is_some_and(|found| {
                found.kind == TypeKind::Pack
                    && found.param_count() >= given.param_count()
                    && found
                        .param_list()
                        .iter()
                        .zip(given.param_list().iter())
                        .all(|(&fp, &gp)| ptr::eq(fp.canonical_type(), gp.canonical_type()))
            });
        }
        if !deduced {
            if explicit_arguments.is_none_or(TypeList::is_empty) {
                return Ok(None);
            }
            let conv_slice = converted.as_slice();
            for (i, dst) in arguments.as_mut_slice().iter_mut().enumerate() {
                *dst = conv_slice.get(i).copied().flatten();
            }
            let saved = self.substitution_context_.get();
            self.substitution_context_.set(None);
            let soft = SoftSubstitution::new(self);
            let substituted = {
                let substitution = Substitution {
                    depth,
                    arguments: &arguments.as_slice()[..head_params.len()],
                    elements: &[],
                    bound_element: None,
                };
                crate::compat::cpp_try!(self.substitute(Some(written), &substitution))
            };
            self.substitution_context_.set(saved);
            let Some(substituted) = substituted.filter(|_| !soft.failed()) else {
                return Ok(None);
            };
            let retry_pattern = crate::compat::cpp_try!(self.declaration_pattern(
                substituted.canonical_type(),
                declared,
                depth,
            ));
            if !crate::compat::cpp_try!(self.deduce_type(
                retry_pattern,
                declared,
                depth,
                &mut arguments,
                false,
            )) {
                return Ok(None);
            }
        }
        if !crate::compat::cpp_try!(self.complete_deduction(primary, &mut arguments)) {
            return Ok(None);
        }
        let Some(function) = crate::compat::cpp_try!(self.specialize(primary, &arguments)) else {
            return Ok(None);
        };
        let func_type = function.as_ref().base.r#type.get().must();
        let specialized = if placeholder {
            crate::compat::cpp_try!(self.signature_of(func_type))
        } else {
            func_type.canonical_type()
        };
        Ok(
            if ptr::eq(
                crate::compat::cpp_try!(self.declaration_pattern(specialized, declared, depth)),
                declared,
            ) {
                Some(function)
            } else {
                None
            },
        )
    }

    pub(super) fn explicit_variable_specialization(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        has_initializer: bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        self.explicit_specialization_.set(false);
        if let Some(facts) = variable.get_same_link(|v| &v.templ) {
            if facts.state.get() != FactState::NotStarted {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"an explicit specialization after the member's instantiation",
                    ),
                ));
            }
            facts.set_same_link(|f| &f.pattern, None);
        }
        Ok(has_initializer)
    }
}
