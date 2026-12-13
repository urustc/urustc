//! Translation of dev/src/sema/template_packs.cpp.
//! Frame/expression/type pack discovery, structural substitution and argument
//! expansion retain the original owners and call/type deduction consumers.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_clone_h::{CloneFailureKind, PackExpander, SyntaxCloner};
use super::ast_expressions_h::{Expr, ExprKind, ParameterPack};
use super::ast_names_h::{NameComponentKind, TemplateArgument};
use super::ast_types_h::{PackPosition, ParameterClause, ParameterDeclaration};
use super::entity_records_h::{ClassEntity, EntityKind, TemplateParameterEntity, VariableEntity};
use super::expression_facts_h::{ValueCategory, kOverloadSet};
use super::identifier_table_h::Identifier;
use super::instantiation_context_h::SoftSubstitution;
use super::integral_arithmetic_h::IsSignedConstant;
use super::lookup_h::{LookupFilter, NameLookup};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Constant, Type, TypeKind, kConst};
use super::small_list_h::SmallList;
use super::template_packs_h::{FrameExpander, kAnyDepth};
use super::template_records_h::{PackList, Substitution, TemplateRole, TypeList};
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_slice::{all_some_refs, refs_as_opt_refs};
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::{BadAlloc, byte_string::ByteString, decimal, vector};
use std::ptr;

#[inline(always)]
fn req<T>(opt: Option<T>) -> T {
    match opt {
        Some(v) => v,
        None => super::analyzer_calls_cpp::missing_invariant(),
    }
}

fn DefinitionPack(binding: &Binding) -> Option<&Type> {
    if let Some(ty) = binding.r#type.get()
        && ty.kind == TypeKind::BoundPack
    {
        return Some(ty);
    }
    if binding.kind == BindingKind::Parameter
        && let Some(ty) = binding.r#type.get()
        && ty.kind == TypeKind::Expansion
    {
        return ty.element_type();
    }
    if (binding.kind == BindingKind::Type || binding.kind == BindingKind::TemplateValue)
        && let Some(parameter) = binding.entity.get_as::<TemplateParameterEntity>()
        && parameter.pack.get()
    {
        return parameter.canonical.get().must().base.r#type.get();
    }
    None
}

fn recover_pack_ident<'a>(
    parameter: &'a ParameterDeclaration,
    clause: &'a ParameterClause,
    target: *const Identifier,
) -> Option<&'a Identifier> {
    if target.is_null() {
        return None;
    }
    let find_in = |param: &'a ParameterDeclaration| -> Option<&'a Identifier> {
        let mut d = param.declarator.get();
        while let Some(cur) = d {
            let cur = cur.get();
            if let Some(name) = cur.name.get()
                && name.last_component().kind == NameComponentKind::Identifier
                && let Some(ident) = name.get().last_component().identifier()
                && ptr::eq(ident, target)
            {
                return Some(ident);
            }
            d = cur.nested.get();
        }
        None
    };
    if let Some(ident) = find_in(parameter) {
        return Some(ident);
    }
    for param_slot in clause.parameters.as_slice() {
        if let Some(param) = param_slot.get()
            && let Some(ident) = find_in(param.get())
        {
            return Some(ident);
        }
    }
    unreachable!("ParameterPack::first comes from its pattern ParameterClause")
}

// The source's local, borrowed PackExpander implementations. Reverse field
// order preserves member destruction; no owner or graph is copied into them.
pub(super) struct DefinitionPacks<'a> {
    scope_: &'a Scope,
    names_: &'a NameLookup<'a>,
}
impl<'a> DefinitionPacks<'a> {
    pub(super) fn new(names: &'a NameLookup<'a>, scope: &'a Scope) -> Self {
        Self {
            scope_: scope,
            names_: names,
        }
    }
}
impl<'ident> PackExpander<'ident> for DefinitionPacks<'_> {
    type Error = BadAlloc;
    fn pack_length(&mut self, name: &'ident Identifier) -> Result<i32, BadAlloc> {
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            self.scope_,
            name,
            LookupFilter::Ordinary,
        ));
        Ok(
            if let Some(binding) = found.binding
                && !found.ambiguous
                && DefinitionPack(binding.as_ref()).is_some()
            {
                0
            } else {
                -1
            },
        )
    }
    fn element_name(
        &mut self,
        name: &'ident Identifier,
        _: u32,
    ) -> Result<&'ident Identifier, BadAlloc> {
        Ok(name)
    }
    fn mismatch(&mut self, _: u32) -> Result<(), BadAlloc> {
        Ok(())
    }
}

pub(super) struct NamedDeclarations<'o, 'a> {
    out_: &'o mut Vec<Option<GraphRef<'a, Binding>>>,
    scope_: &'a Scope,
    names_: &'a NameLookup<'a>,
}
impl<'o, 'a> NamedDeclarations<'o, 'a> {
    pub(super) fn new(
        names: &'a NameLookup<'a>,
        scope: &'a Scope,
        out: &'o mut Vec<Option<GraphRef<'a, Binding>>>,
    ) -> Self {
        Self {
            out_: out,
            scope_: scope,
            names_: names,
        }
    }
}
impl<'ident> PackExpander<'ident> for NamedDeclarations<'_, '_> {
    type Error = BadAlloc;
    fn pack_length(&mut self, name: &'ident Identifier) -> Result<i32, BadAlloc> {
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            self.scope_,
            name,
            LookupFilter::Ordinary,
        ));
        if let Some(binding) = found.binding {
            crate::compat::cpp_try!(vector::push(
                self.out_,
                (!found.ambiguous).then_some(binding.as_graph_ref()),
            ));
        }
        Ok(-1)
    }
    fn element_name(
        &mut self,
        name: &'ident Identifier,
        _: u32,
    ) -> Result<&'ident Identifier, BadAlloc> {
        Ok(name)
    }
    fn mismatch(&mut self, _: u32) -> Result<(), BadAlloc> {
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn pack_expansion_type(
        &self,
        pattern: Option<&'a Type>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let pattern = pattern.must();
        if pattern.kind == TypeKind::BoundPack {
            return Ok(pattern.element_type());
        }
        let mut packs = PackList::new();
        let mut bound = TypeList::new();
        if self.template_depth_.get() != 0 {
            crate::compat::cpp_try!(
                Self::unexpanded_packs(
                    Some(pattern),
                    kAnyDepth,
                    &mut packs,
                    Some(&mut bound),
                    true
                )
                .map_err(AnalyzerFailure::Allocation)
            );
        }
        if packs.is_empty() && bound.is_empty() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a pack expansion that names no parameter pack"),
            ));
        }
        Ok(Some(crate::compat::cpp_try!(
            self.types_
                .expansion(pattern)
                .map_err(AnalyzerFailure::Allocation)
        )))
    }

    pub(super) fn deduce_elements<Deduce>(
        &self,
        pattern: &'a Type,
        (count, counted): (u32, bool),
        depth: u32,
        arguments: &mut TypeList<'a>,
        mut deduce: Deduce,
        prefixes: Option<&TypeList<'a>>,
    ) -> Result<bool, AnalyzerFailure>
    where
        Deduce: FnMut(u32, &mut TypeList<'a>) -> Result<bool, AnalyzerFailure>,
    {
        let mut packs = PackList::new();
        let mut bound = TypeList::new();
        crate::compat::cpp_try!(
            Self::unexpanded_packs(Some(pattern), depth, &mut packs, Some(&mut bound), true)
                .map_err(AnalyzerFailure::Allocation)
        );
        let packs_slice = packs.as_slice();
        if packs_slice.is_empty() {
            return Ok(true);
        }
        let has_bound = !bound.is_empty();
        if has_bound && counted && Self::BoundLength(&bound) != count as i32 {
            return Ok(false);
        }
        let prefixes_slice = prefixes.map(TypeList::as_slice);
        if let Some(prefixes_slice) = prefixes_slice {
            for &index in packs_slice {
                if let Some(&Some(prefix)) = prefixes_slice.get(index as usize)
                    && prefix.param_count() > count
                {
                    return Ok(false);
                }
            }
        }
        let mut collected: Vec<SmallList<&'a Type, 4>> = Vec::new();
        crate::compat::cpp_try!(
            vector::reserve_move(&mut collected, packs_slice.len())
                .map_err(AnalyzerFailure::Allocation)
        );
        for _ in 0..packs_slice.len() {
            crate::compat::cpp_try!(
                vector::push(&mut collected, SmallList::new()).map_err(AnalyzerFailure::Allocation)
            );
        }
        let mut trial = TypeList::new();
        let saved_element = self.deduced_element_.get();
        for j in 0..count {
            crate::compat::cpp_try!(
                trial
                    .try_clone_from(arguments)
                    .map_err(AnalyzerFailure::Allocation)
            );
            {
                let arg_slice = arguments.as_slice();
                let trial_slice = trial.as_mut_slice();
                for &index in packs_slice {
                    let index = index as usize;
                    let known = arg_slice[index];
                    let prefix = prefixes_slice.and_then(|p| p.get(index).copied().flatten());
                    let fixed = prefix.map_or(0, |prefix| prefix.param_count());
                    trial_slice[index] = if let Some(prefix) = prefix
                        && j < fixed
                    {
                        Some(prefix.param_list()[j as usize])
                    } else if let Some(known) = known
                        && known.kind == TypeKind::Pack
                        && j - fixed < known.param_count()
                    {
                        Some(known.param_list()[(j - fixed) as usize])
                    } else {
                        None
                    };
                }
            }
            self.deduced_element_
                .set(if !has_bound { -1 } else { j as i32 });
            let deduced = deduce(j, &mut trial)?;
            self.deduced_element_.set(saved_element);
            if !deduced {
                return Ok(false);
            }
            let trial_slice = trial.as_slice();
            for (collected_row, &index) in collected.iter_mut().zip(packs_slice.iter()) {
                let index = index as usize;
                let Some(deduced_type) = trial_slice[index] else {
                    return Ok(false);
                };
                let prefix = prefixes_slice.and_then(|p| p.get(index).copied().flatten());
                if prefix.is_none_or(|prefix| j >= prefix.param_count()) {
                    collected_row.push(deduced_type.canonical_type())?;
                }
            }
            for (i, (arg, &trial_val)) in arguments
                .as_mut_slice()
                .iter_mut()
                .zip(trial_slice.iter())
                .enumerate()
            {
                let mut pack = false;
                for &index in packs_slice {
                    pack = pack || index == i as u32;
                }
                if !pack && trial_val.is_some() {
                    *arg = trial_val;
                }
            }
        }
        let args = arguments.as_mut_slice();
        for (list, &index) in collected.iter().zip(packs_slice.iter()) {
            let pack = crate::compat::cpp_try!(
                self.types_
                    .pack(list.as_slice())
                    .map_err(AnalyzerFailure::Allocation)
            );
            let slot = &mut args[index as usize];
            if let Some(existing) = *slot
                && !ptr::eq(existing, pack)
            {
                return Ok(false);
            }
            *slot = Some(pack);
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn instantiation_dependent(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: &'a Scope,
        contextual_access: bool,
    ) -> Result<bool, BadAlloc> {
        let mut named = Vec::new();
        let mut finder = NamedDeclarations::new(self.names_, scope, &mut named);
        let mut names = Vec::new();
        let mut cloner = SyntaxCloner::new(self.arena_.as_discard_arena(), true, Some(&mut finder));
        crate::compat::cpp_try!(
            cloner
                .collect_packs(expr, &mut names, None)
                .map_err(|error| match error.into_kind() {
                    CloneFailureKind::Allocation(e) | CloneFailureKind::Expansion(e) => e,
                })
        );
        if cloner.nested_expansions() != 0
            || cloner.pack_sizes() != 0
            || (cloner.this_uses() != 0 && Self::TemplatedClassScope(Some(scope)))
        {
            return Ok(true);
        }
        for &binding in &named {
            let Some(binding) = binding else {
                return Ok(true);
            };
            let binding = binding.get();
            if Binding::dependent(binding)
                || Binding::value_dependent(binding)
                || binding
                    .entity
                    .get()
                    .is_some_and(|entity| entity.kind() == EntityKind::TemplateParameter)
            {
                return Ok(true);
            }
            if contextual_access
                && (binding
                    .declared_in
                    .get()
                    .is_some_and(|scope| scope.kind == ScopeKind::Class)
                    || binding
                        .r#type
                        .get()
                        .is_some_and(|ty| ty.unqualified_type().kind == TypeKind::Class))
            {
                return Ok(true);
            }
            let member = binding
                .declared_in
                .get()
                .is_some_and(|scope| scope.kind == ScopeKind::Class)
                && Self::TemplatedClassScope(binding.declared_in.get());
            match binding.kind {
                BindingKind::Type | BindingKind::TypeAlias | BindingKind::Parameter => {
                    if binding
                        .r#type
                        .get()
                        .is_none_or(|ty| self.dependent_type(ty))
                    {
                        return Ok(true);
                    }
                }
                BindingKind::Variable => {
                    if binding
                        .r#type
                        .get()
                        .is_none_or(|ty| self.dependent_type(ty))
                        || (member
                            && (!binding
                                .entity
                                .handle()
                                .must()
                                .cast::<VariableEntity>()
                                .is_static
                                .get()
                                || (binding.r#type.get().must().cv & kConst) != 0))
                    {
                        return Ok(true);
                    }
                }
                BindingKind::Namespace | BindingKind::NamespaceAlias => {}
                _ => {
                    if member {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    #[inline(never)]
    pub(super) fn expression_packs(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: &'a Scope,
        nested: Option<&mut Option<&'a Type>>,
        function_pack: Option<&mut bool>,
    ) -> Result<Option<&'a Type>, BadAlloc> {
        let mut finder = DefinitionPacks::new(self.names_, scope);
        let mut names = Vec::new();
        let mut inner = Vec::new();
        let mut cloner = SyntaxCloner::new(self.arena_.as_discard_arena(), true, Some(&mut finder));
        crate::compat::cpp_try!(
            cloner
                .collect_packs(
                    expr,
                    &mut names,
                    if nested.is_some() {
                        Some(&mut inner)
                    } else {
                        None
                    },
                )
                .map_err(|error| match error.into_kind() {
                    CloneFailureKind::Allocation(e) | CloneFailureKind::Expansion(e) => e,
                })
        );
        let packs = crate::compat::cpp_try!(self.canonical_packs(&names, scope, function_pack));
        if let Some(nested) = nested {
            *nested = crate::compat::cpp_try!(self.canonical_packs(&inner, scope, None));
        }
        Ok(packs)
    }

    pub(super) fn canonical_packs(
        &self,
        names: &[&'a Identifier],
        scope: &'a Scope,
        mut function_pack: Option<&mut bool>,
    ) -> Result<Option<&'a Type>, BadAlloc> {
        if names.is_empty() {
            return Ok(None);
        }
        let mut packs: Vec<&'a Type> = Vec::new();
        for &name in names {
            let found = crate::compat::cpp_try!(self.names_.unqualified(
                scope,
                name,
                LookupFilter::Ordinary,
            ));
            let binding = found.binding.must();
            let r#type = DefinitionPack(binding.as_ref()).must();
            crate::compat::cpp_try!(vector::push(&mut packs, r#type));
            if binding.kind == BindingKind::Parameter
                && let Some(flag) = function_pack.as_deref_mut()
            {
                *flag = true;
            }
        }
        Ok(Some(crate::compat::cpp_try!(self.types_.pack(&packs))))
    }
}

#[inline(always)]
fn AddPack(out: &mut PackList, index: u32) -> Result<(), BadAlloc> {
    for &existing in out.as_slice() {
        if existing == index {
            return Ok(());
        }
    }
    out.push(index)
}

impl<'s, 'a> FrameExpander<'s, 'a> {
    #[inline(never)]
    pub(super) fn new(
        analyzer: &'s Analyzer<'a>,
        scope: Option<&Scope>,
    ) -> Result<Self, AnalyzerFailure> {
        let mut result = Self {
            analyzer_: analyzer,
            packs_: Vec::new(),
        };
        let mut current = scope;
        while let Some(scope) = current {
            if scope.kind == ScopeKind::TemplateParameters {
                let mut binding = scope.bindings.get();
                while let Some(entry) = binding {
                    let mut r#type = entry.r#type.get();
                    if let Some(ty) = r#type
                        && ty.kind == TypeKind::BoundPack
                    {
                        r#type = ty.element.borrow();
                    }
                    if entry.kind == BindingKind::TypeAlias
                        && entry.entity.is_null()
                        && let Some(ty) = r#type
                        && ty.kind == TypeKind::Pack
                        && let Some(name) = entry.name.borrow()
                        && crate::compat::cpp_try!(result.pack_length(name)) < 0
                    {
                        crate::compat::cpp_try!(
                            result
                                .add(ptr::from_ref(name), ty.param_count())
                                .map_err(AnalyzerFailure::Allocation)
                        );
                    }
                    binding = entry.next.get();
                }
            }
            current = scope.parent.get();
        }
        Ok(result)
    }
}
impl<'s, 'a: 'ident, 'ident> PackExpander<'ident> for FrameExpander<'s, 'a> {
    type Error = AnalyzerFailure;
    fn pack_length(&mut self, name: &'ident Identifier) -> Result<i32, AnalyzerFailure> {
        let name = ptr::from_ref(name);
        for pack in &self.packs_ {
            if pack.0 == name {
                return Ok(pack.1 as i32);
            }
        }
        Ok(-1)
    }
    fn element_name(
        &mut self,
        name: &'ident Identifier,
        index: u32,
    ) -> Result<&'ident Identifier, AnalyzerFailure> {
        self.analyzer_.pack_element_name(name, index)
    }
    fn mismatch(&mut self, location: u32) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(Analyzer::substitution_error(
            self.analyzer_,
            location,
            Message::new(c"a pack expansion of parameter packs of different lengths"),
            false,
        ));
        Ok(())
    }
}

pub(super) fn InstanceLevels(mut scope: Option<&Scope>) -> u32 {
    let mut levels = 0u32;
    while let Some(current) = scope {
        if current.kind == ScopeKind::Class
            && let Some(cls) = current.entity.get_as::<ClassEntity>()
            && let Some(facts) = cls.templ.get()
            && facts.role.get() == TemplateRole::Specialization
            && !facts.explicit_specialization.get()
            && !facts.dependent.get()
        {
            levels = levels.wrapping_add(1);
        }
        scope = current.parent.get();
    }
    levels
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn bind_pack(
        &self,
        frame: ArenaNode<'a, Scope>,
        parameter: ArenaNode<'a, TemplateParameterEntity>,
        argument: Option<&'a Type>,
        element: i32,
    ) -> Result<(), AnalyzerFailure> {
        let argument = argument.must();
        let param = parameter.as_ref();
        Scope::set_has_parameter_packs(frame.as_ref(), true);
        let bound = crate::compat::cpp_try!(
            self.types_
                .bound_pack(
                    argument,
                    parameter
                        .get_same_link(|p| &p.canonical)
                        .map(ArenaNode::upcast),
                    u32::from(param.depth.get()).wrapping_add(InstanceLevels(frame.parent.get())),
                )
                .map_err(AnalyzerFailure::Allocation)
        );
        let alias = crate::compat::cpp_try!(
            self.new_binding_node(
                BindingKind::TypeAlias,
                param.base.name.borrow(),
                None,
                Some(bound),
            )
            .map_err(AnalyzerFailure::Allocation)
        );
        if self
            .alias_pack_parameters_
            .find(ptr::from_ref(param).cast())
            != PointerMap::kMissing
            || (self.dependent_type(argument)
                && !Self::OwnParameter(
                    Some(argument),
                    u32::from(param.depth.get()),
                    u32::from(param.index.get()),
                ))
        {
            crate::compat::cpp_try!(self.captured_pack_bindings_.set(alias.as_ptr().cast(), 1));
        }
        Binding::set_hidden(alias.as_ref(), true);
        Self::print_in_node(frame, alias);
        crate::compat::cpp_try!(self.declare_in(frame, alias));
        let params = argument.param_list();
        let first = if element >= 0 { element as usize } else { 0 };
        let end = if element >= 0 {
            first.wrapping_add(1).min(params.len())
        } else {
            params.len()
        };
        if first < end {
            let base_name = param.base.name.borrow().must();
            let is_value = !param.value_type.is_null();
            for (offset, &elem) in params[first..end].iter().enumerate() {
                let i = (first + offset) as u32;
                let name = crate::compat::cpp_try!(self.pack_element_name(base_name, i));
                let binding = crate::compat::cpp_try!(
                    if is_value {
                        self.value_binding(parameter, elem, frame, Some(name))
                    } else {
                        self.new_binding_node(
                            BindingKind::TypeAlias,
                            Some(name),
                            Some(parameter.upcast()),
                            Some(elem),
                        )
                    }
                    .map_err(AnalyzerFailure::Allocation)
                );
                Binding::set_hidden(binding.as_ref(), true);
                crate::compat::cpp_try!(self.declare_in(frame, binding));
            }
        }
        Ok(())
    }

    pub(super) fn function_pack_scope(
        &self,
        parent: ArenaNode<'a, Scope>,
        clause: &'a ParameterClause,
        packs: &[ParameterPack],
        r#type: &'a Type,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        self.parameter_pack_scope(parent, clause, packs, refs_as_opt_refs(r#type.param_list()))
    }

    #[inline(never)]
    pub(super) fn parameter_pack_scope(
        &self,
        parent: ArenaNode<'a, Scope>,
        clause: &'a ParameterClause,
        packs: &[ParameterPack],
        parameters: &[Option<&'a Type>],
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        if packs.is_empty() {
            return Ok(parent);
        }
        let scope = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::TemplateParameters,
            Some(parent),
            None,
            None,
            None,
        ));
        Scope::set_dumped(scope.as_ref(), false);
        let mut position = 0u32;
        let mut next = 0usize;
        let parameter_count = parameters.len() as u32;
        for param_slot in clause.parameters.as_slice() {
            let parameter = param_slot.get().must();
            let declarator = parameter.get().declarator.get();
            if declarator.is_none_or(|d| d.pack.get() == PackPosition::None) || next >= packs.len()
            {
                position = position.wrapping_add(1);
                continue;
            }
            let pack = packs[next];
            next += 1;
            if let Some(pack_name) = recover_pack_ident(parameter.get(), clause, pack.first)
                && position.wrapping_add(pack.second) <= parameter_count
            {
                let start = position as usize;
                let end = position.wrapping_add(pack.second) as usize;
                let slice = all_some_refs(&parameters[start..end]).must();
                let held = crate::compat::cpp_try!(self.types_.pack(slice));
                let binding = crate::compat::cpp_try!(self.new_binding_node(
                    BindingKind::TypeAlias,
                    Some(pack_name),
                    None,
                    Some(held),
                ));
                Scope::set_has_parameter_packs(scope.as_ref(), true);
                Binding::set_hidden(binding.as_ref(), true);
                Self::print_in_node(scope, binding);
                crate::compat::cpp_try!(self.declare_in(scope, binding));
            }
            position = position.wrapping_add(pack.second);
        }
        Ok(scope)
    }

    pub(super) fn pack_has_expansion(&self, pack: Option<&'a Type>) -> Result<bool, BadAlloc> {
        let pack = pack.must();
        let key = ptr::from_ref(pack).cast();
        let known = self.pack_expansion_memo_.find(key);
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let expansion = pack
            .param_list()
            .iter()
            .any(|ty| ty.kind == TypeKind::Expansion);
        self.pack_expansion_memo_.set(key, u32::from(expansion))?;
        Ok(expansion)
    }

    pub(super) fn pack_size(
        &self,
        pack: &Identifier,
        scope: &'a Scope,
        count: &mut u64,
    ) -> Result<bool, BadAlloc> {
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            scope,
            pack,
            LookupFilter::Ordinary,
        ));
        let mut r#type = found
            .binding
            .filter(|binding| binding.kind == BindingKind::TypeAlias)
            .and_then(|binding| binding.as_ref().r#type.get());
        if let Some(ty) = r#type
            && ty.kind == TypeKind::BoundPack
        {
            r#type = ty.element_type();
        }
        let Some(r#type) = r#type.filter(|ty| ty.kind == TypeKind::Pack) else {
            return Ok(false);
        };
        if self.pack_has_expansion(Some(r#type))? {
            return Ok(false);
        }
        *count = r#type.param_count() as u64;
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn pack_element_name(
        &self,
        name: &Identifier,
        index: u32,
    ) -> Result<&'a Identifier, AnalyzerFailure> {
        let mut spelling =
            crate::compat::cpp_try!(ByteString::from_bytes(name.spelling_cstr().to_bytes()));
        crate::compat::cpp_try!(spelling.append(b"__pack"));
        crate::compat::cpp_try!(
            spelling.append(crate::compat::cpp_try!(decimal::unsigned(index as u64)).as_bytes())
        );
        Ok(crate::compat::cpp_try!(
            self.identifiers_.intern_bytes(spelling.as_bytes())
        ))
    }

    #[inline(never)]
    pub(super) fn unexpanded_packs(
        r#type: Option<&'a Type>,
        depth: u32,
        out: &mut PackList,
        mut bound: Option<&mut TypeList<'a>>,
        placeholders: bool,
    ) -> Result<(), BadAlloc> {
        let Some(mut r#type) = r#type else {
            return Ok(());
        };
        loop {
            match r#type.kind {
                TypeKind::BoundPack => {
                    if let Some(bound) = bound.as_deref_mut() {
                        let unqualified = r#type.unqualified_type();
                        let mut found = false;
                        for &existing in bound.as_slice() {
                            if existing.is_some_and(|existing| ptr::eq(existing, unqualified)) {
                                found = true;
                                break;
                            }
                        }
                        if !found {
                            crate::compat::cpp_try!(bound.push(Some(unqualified)));
                        }
                    }
                    return Ok(());
                }
                TypeKind::TemplateParameter | TypeKind::TemplateTemplateParameter => {
                    let parameter = r#type.entity.get_as::<TemplateParameterEntity>().must();
                    if let Some(qualifier) = parameter.qualifier.get() {
                        r#type = qualifier;
                        continue;
                    }
                    if !parameter.expression.is_null() {
                        if let Some(packs) = parameter.packs.get()
                            && placeholders
                        {
                            // C++ omits the last default argument here:
                            // placeholders is true for this recursive call.
                            crate::compat::cpp_try!(Self::unexpanded_packs(
                                Some(packs),
                                depth,
                                out,
                                bound.as_deref_mut(),
                                true,
                            ));
                        }
                        return Ok(());
                    }
                    if parameter.pack.get()
                        && (depth == kAnyDepth || u32::from(parameter.depth.get()) == depth)
                    {
                        crate::compat::cpp_try!(AddPack(out, u32::from(parameter.index.get())));
                    }
                    return Ok(());
                }
                TypeKind::Class => {
                    let facts = r#type.entity.get_as::<ClassEntity>().must().templ.get();
                    if let Some(facts) = facts
                        && facts.role.get() == TemplateRole::Specialization
                        && facts.dependent.get()
                    {
                        if Self::IsStandIn(facts.pattern.get()) {
                            let stand_in_type = facts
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
                                .get();
                            crate::compat::cpp_try!(Self::unexpanded_packs(
                                stand_in_type,
                                depth,
                                out,
                                bound.as_deref_mut(),
                                placeholders,
                            ));
                        }
                        for &argument in facts.argument_types().unwrap_or(&[]) {
                            if let Some(argument) = argument
                                && argument.kind != TypeKind::Expansion
                            {
                                crate::compat::cpp_try!(Self::unexpanded_packs(
                                    Some(argument),
                                    depth,
                                    out,
                                    bound.as_deref_mut(),
                                    placeholders,
                                ));
                            }
                        }
                    }
                    return Ok(());
                }
                TypeKind::Pointer | TypeKind::LValueReference | TypeKind::RValueReference => {
                    let Some(element) = r#type.element_type() else {
                        return Ok(());
                    };
                    r#type = element;
                }
                TypeKind::Array => {
                    if let Some(owner) = r#type.owner_type() {
                        crate::compat::cpp_try!(Self::unexpanded_packs(
                            Some(owner),
                            depth,
                            out,
                            bound.as_deref_mut(),
                            placeholders,
                        ));
                    }
                    let Some(element) = r#type.element_type() else {
                        return Ok(());
                    };
                    r#type = element;
                }
                TypeKind::MemberPointer => {
                    crate::compat::cpp_try!(Self::unexpanded_packs(
                        r#type.owner_type(),
                        depth,
                        out,
                        bound.as_deref_mut(),
                        placeholders,
                    ));
                    let Some(element) = r#type.element_type() else {
                        return Ok(());
                    };
                    r#type = element;
                }
                TypeKind::Function | TypeKind::Pack => {
                    if r#type.kind == TypeKind::Function
                        && let Some(owner) = r#type.owner_type()
                    {
                        crate::compat::cpp_try!(Self::unexpanded_packs(
                            Some(owner),
                            depth,
                            out,
                            bound.as_deref_mut(),
                            placeholders,
                        ));
                    }
                    for &parameter in r#type.param_list() {
                        if parameter.kind != TypeKind::Expansion {
                            crate::compat::cpp_try!(Self::unexpanded_packs(
                                Some(parameter),
                                depth,
                                out,
                                bound.as_deref_mut(),
                                placeholders,
                            ));
                        }
                    }
                    if r#type.kind == TypeKind::Pack {
                        return Ok(());
                    }
                    let Some(element) = r#type.element_type() else {
                        return Ok(());
                    };
                    r#type = element;
                }
                _ => return Ok(()),
            }
        }
    }

    pub(super) fn BoundLength(bound: &TypeList<'a>) -> i32 {
        let slice = bound.as_slice();
        let Some(&first) = slice.first() else {
            return -1;
        };
        let count = first.must().element_type().must().param_count();
        for &entry in &slice[1..] {
            if entry.must().element_type().must().param_count() != count {
                return -1;
            }
        }
        count as i32
    }

    #[inline(never)]
    pub(super) fn effective_arguments<'s>(
        substitution: &Substitution<'s, 'a>,
        scratch: &'s mut TypeList<'a>,
    ) -> Result<&'s [Option<&'a Type>], BadAlloc> {
        if substitution.elements.is_empty() {
            return Ok(substitution.arguments);
        }
        scratch.truncate(0);
        for (&arg, &element) in substitution
            .arguments
            .iter()
            .zip(substitution.elements.iter())
        {
            let mut argument = arg;
            if element >= 0
                && let Some(pack) = argument
                && pack.kind == TypeKind::Pack
                && let Some(&item) = pack.param_list().get(element as usize)
            {
                let item = if item.kind == TypeKind::Expansion
                    && let Some(elem) = item.element.borrow()
                {
                    elem
                } else {
                    item
                };
                argument = Some(item);
            }
            scratch.push(argument)?;
        }
        Ok(scratch.as_slice())
    }

    #[inline(never)]
    pub(super) fn selected_scope(
        &self,
        scope: ArenaNode<'a, Scope>,
        operand: Option<&'a TemplateParameterEntity>,
        depth: u32,
        selected: &[Option<&'a Type>],
        whole: Option<&'a Type>,
        renames: &mut Vec<(&'a Identifier, &'a Identifier)>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let count = selected.len();
        let mut elements = crate::compat::cpp_try!(SmallList::<i32, 8>::try_with_len(count, -1));
        let whole = whole.must();
        let whole_params = whole.param_list();
        for ((&original, &sel), elem) in whole_params
            .iter()
            .zip(selected.iter())
            .zip(elements.as_mut_slice().iter_mut())
        {
            if sel.is_none_or(|s| !ptr::eq(original, s)) && original.kind == TypeKind::Pack {
                *elem = original.param_count() as i32;
            }
        }
        let operand = operand.must();
        let nested = crate::compat::cpp_try!(self.element_renames(
            operand.expression_scope.get(),
            depth,
            elements.as_slice(),
            operand.nested_packs.get(),
            renames,
        ));
        let whole_args = refs_as_opt_refs(&whole_params[..count]);
        let scope = crate::compat::cpp_try!(self.substituted_scope(
            scope,
            &Substitution {
                depth,
                arguments: whole_args,
                elements: if nested { &[] } else { elements.as_slice() },
                bound_element: None,
            },
            Some(operand),
            None,
        ));
        let frame = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::TemplateParameters,
            Some(scope),
            None,
            None,
            None,
        ));
        Scope::set_dumped(frame.as_ref(), false);
        frame.lists.set(0);
        let mut parameters = operand.expression_scope.get();
        while let Some(cur_scope) = parameters {
            if Self::DeclaresDepth(Some(cur_scope), depth) {
                break;
            }
            parameters = cur_scope.parent.get();
        }
        let elements_slice = elements.as_slice();
        let mut bindings = parameters.and_then(|scope| scope.bindings.get());
        while let Some(binding) = bindings {
            if (binding.kind == BindingKind::Type || binding.kind == BindingKind::TemplateValue)
                && let Some(parameter) = binding.entity.get_as::<TemplateParameterEntity>()
            {
                let index = parameter.index.get() as usize;
                if u32::from(parameter.depth.get()) == depth
                    && index < count
                    && let Some(param_name) = parameter.base.name.borrow()
                    && elements_slice[index] >= 0
                {
                    let name = crate::compat::cpp_try!(
                        self.pack_element_name(param_name, elements_slice[index] as u32)
                    );
                    let pack = crate::compat::cpp_try!(self.names_.unqualified(
                        scope.as_ref(),
                        param_name,
                        LookupFilter::Ordinary,
                    ));
                    if let Some(binding) = pack.binding
                        && binding
                            .r#type
                            .get()
                            .is_some_and(|ty| ty.kind == TypeKind::BoundPack)
                    {
                        crate::compat::cpp_try!(
                            self.captured_pack_bindings_.set(binding.as_ptr().cast(), 1)
                        );
                    }
                    let value = selected[index];
                    let alias = crate::compat::cpp_try!(if !parameter.value_type.is_null() {
                        let param_node = parameters
                            .and_then(|s| self.names_.find(s, param_name))
                            .and_then(|e| e.value.or(e.r#type))
                            .and_then(|b| b.get_same_link(|b| &b.entity))
                            .and_then(ArenaNode::downcast::<TemplateParameterEntity>)
                            .unwrap_or_else(|| {
                                self.arena_.own_graph(
                                    binding
                                        .entity
                                        .handle()
                                        .must()
                                        .cast::<TemplateParameterEntity>(),
                                )
                            });
                        self.value_binding(param_node, req(value), frame, Some(name))
                    } else {
                        self.new_binding_node(BindingKind::TypeAlias, Some(name), None, value)
                    });
                    Binding::set_hidden(alias.as_ref(), true);
                    crate::compat::cpp_try!(self.declare_in(frame, alias));
                }
            }
            bindings = binding.next.get();
        }
        Ok(frame)
    }

    #[inline(never)]
    pub(super) fn flattened_arguments(
        arguments: &[Option<&'a Type>],
        out: &mut TypeList<'a>,
    ) -> Result<(), BadAlloc> {
        for &argument in arguments {
            let Some(argument) = argument else {
                crate::compat::cpp_try!(out.push(None));
                continue;
            };
            if argument.kind != TypeKind::Pack {
                crate::compat::cpp_try!(out.push(Some(argument)));
                continue;
            }
            for &elem in argument.param_list() {
                crate::compat::cpp_try!(out.push(Some(elem)));
            }
        }
        Ok(())
    }

    pub(super) fn deduce_pack(
        &self,
        p: &'a Type,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        self.deduce_list(
            refs_as_opt_refs(p.param_list()),
            refs_as_opt_refs(a.param_list()),
            depth,
            arguments,
        )
    }

    pub(super) fn deduce_list(
        &self,
        p: &[Option<&'a Type>],
        a: &[Option<&'a Type>],
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let trailing = p
            .last()
            .and_then(|&ty| ty)
            .is_some_and(|ty| ty.kind == TypeKind::Expansion);
        let fixed = if trailing { p.len() - 1 } else { p.len() };
        for &param in &p[..fixed] {
            if param.is_some_and(|ty| ty.kind == TypeKind::Expansion) {
                return Ok(true);
            }
        }
        if if trailing {
            a.len() < fixed
        } else {
            a.len() != p.len()
        } {
            return Ok(false);
        }
        for (&param, &arg) in p[..fixed].iter().zip(&a[..fixed]) {
            let arg = arg.must();
            if arg.kind == TypeKind::Expansion {
                return Ok(false);
            }
            if !crate::compat::cpp_try!(self.deduce_type(
                param.must(),
                arg,
                depth,
                arguments,
                false,
            )) {
                return Ok(false);
            }
        }
        if !trailing {
            return Ok(true);
        }
        self.deduce_pack_types(
            p[fixed].must().element_type().must(),
            &a[fixed..],
            depth,
            arguments,
        )
    }

    #[inline(never)]
    pub(super) fn deduce_pack_types(
        &self,
        pattern: &'a Type,
        types: &[Option<&'a Type>],
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut counted = true;
        for &ty in types {
            counted = counted && ty.is_none_or(|t| t.kind != TypeKind::Expansion);
        }
        self.deduce_elements(
            pattern,
            (types.len() as u32, counted),
            depth,
            arguments,
            |j, trial| {
                let actual = types[j as usize].must();
                if actual.kind != TypeKind::Expansion {
                    return self.deduce_type(pattern, actual, depth, trial, false);
                }
                self.deduced_element_.set(-1);
                self.deduce_type(pattern, actual.element_type().must(), depth, trial, false)
            },
            None,
        )
    }

    #[inline(never)]
    pub(super) fn substitute_list(
        &self,
        types: &[Option<&'a Type>],
        substitution: &Substitution<'_, 'a>,
        out: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, 0));
        for &r#type in types {
            let r#type = req(r#type);
            if r#type.kind != TypeKind::Expansion {
                let result = crate::compat::cpp_try!(self.substitute(Some(r#type), substitution));
                crate::compat::cpp_try!(out.push(result));
                continue;
            }
            let elem_type = r#type.element_type();
            let mut packs = PackList::new();
            let mut bound = TypeList::new();
            crate::compat::cpp_try!(Self::unexpanded_packs(
                elem_type,
                substitution.depth,
                &mut packs,
                Some(&mut bound),
                true,
            ));
            let packs_slice = packs.as_slice();
            let bound_slice = bound.as_slice();
            let mut length: i32 = if packs_slice.is_empty() { -1 } else { 0 };
            let mut mismatch = false;
            if packs_slice.is_empty() && !bound_slice.is_empty() {
                let mut other = PackList::new();
                crate::compat::cpp_try!(Self::unexpanded_packs(
                    elem_type, kAnyDepth, &mut other, None, true,
                ));
                if other.is_empty() {
                    length = Self::BoundLength(&bound);
                    mismatch = length < 0;
                }
            }
            let sub = *substitution;
            for (k, &index) in packs_slice.iter().enumerate() {
                match sub.arguments.get(index as usize).copied().flatten() {
                    Some(arg) if arg.kind == TypeKind::Pack => {
                        let count = arg.param_count();
                        if k != 0 && length as u32 != count {
                            mismatch = true;
                        } else {
                            length = count as i32;
                        }
                    }
                    _ => {
                        length = -1;
                        break;
                    }
                }
            }
            if length >= 0 && !bound_slice.is_empty() && Self::BoundLength(&bound) != length {
                mismatch = true;
            }
            if mismatch {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    0,
                    Message::new(c"a pack expansion of parameter packs of different lengths"),
                    false,
                ));
                crate::compat::cpp_try!(out.push(None));
                return Ok(());
            }
            if length < 0 {
                let mut whole = sub;
                whole.bound_element = None;
                let pattern = crate::compat::cpp_try!(self.substitute(elem_type, &whole));
                if let Some(pattern) = pattern
                    && packs_slice.is_empty()
                    && bound_slice.is_empty()
                    && pattern.kind == TypeKind::Value
                    && pattern.entity.is_null()
                    && !self.dependent_type(pattern)
                {
                    if IsSignedConstant(&Constant {
                        bits: pattern.bound,
                        r#type: pattern.element_type(),
                    }) && (pattern.bound as i64) < 0
                    {
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            0,
                            Message::new(c"__integer_pack of a negative count"),
                            false,
                        ));
                        crate::compat::cpp_try!(out.push(None));
                        return Ok(());
                    }
                    let element = req(pattern.element_type());
                    for value in 0..pattern.bound {
                        let value =
                            Some(crate::compat::cpp_try!(self.types_.value(element, value)));
                        crate::compat::cpp_try!(out.push(value));
                    }
                    continue;
                }
                let result = match pattern {
                    Some(pattern) => Some(crate::compat::cpp_try!(self.types_.expansion(pattern))),
                    None => None,
                };
                crate::compat::cpp_try!(out.push(result));
                continue;
            }
            let sub_len = sub.arguments.len();
            let mut elements = if sub.elements.is_empty() {
                crate::compat::cpp_try!(SmallList::<i32, 8>::try_with_len(sub_len, -1))
            } else {
                let mut list = SmallList::<i32, 8>::new();
                crate::compat::cpp_try!(list.try_assign(&sub.elements[..sub_len]));
                list
            };
            let elements_slice = elements.as_mut_slice();
            let has_bound = !bound_slice.is_empty();
            for j in 0..length {
                let j_usize = j as usize;
                let mut residual = false;
                for &index in packs_slice {
                    let index = index as usize;
                    elements_slice[index] = j;
                    if !residual {
                        residual = req(sub.arguments[index]).param_list()[j_usize].kind
                            == TypeKind::Expansion;
                    }
                }
                if has_bound && !residual {
                    for &pack in bound_slice {
                        if req(req(pack).element_type()).param_list()[j_usize].kind
                            == TypeKind::Expansion
                        {
                            residual = true;
                            break;
                        }
                    }
                }
                let element = Substitution {
                    depth: sub.depth,
                    arguments: sub.arguments,
                    elements: &*elements_slice,
                    bound_element: if has_bound { Some(j as u32) } else { None },
                };
                let result = crate::compat::cpp_try!(self.substitute(elem_type, &element));
                let result = match result {
                    Some(result) if residual => {
                        Some(crate::compat::cpp_try!(self.types_.expansion(result)))
                    }
                    other => other,
                };
                crate::compat::cpp_try!(out.push(result));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn bound_expansion(
        &self,
        expansion: &'a Type,
        out: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let mut packs = PackList::new();
        let mut bound = TypeList::new();
        crate::compat::cpp_try!(Self::unexpanded_packs(
            expansion.element_type(),
            kAnyDepth,
            &mut packs,
            Some(&mut bound),
            true,
        ));
        if packs.is_empty()
            && !bound.is_empty()
            && !Self::names_placeholder(expansion.element_type(), 0)
        {
            let substitution = Substitution {
                depth: 0,
                arguments: &[],
                elements: &[],
                bound_element: None,
            };
            crate::compat::cpp_try!(self.substitute_list(&[Some(expansion)], &substitution, out));
        } else {
            crate::compat::cpp_try!(out.push(Some(expansion)));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn deduce_call_pack(
        &self,
        pattern: &'a Type,
        calls: super::function_templates_cpp::DeductionCalls<'_, 'a>,
        first: u32,
        depth: u32,
        arguments: &mut TypeList<'a>,
        prefixes: Option<&TypeList<'a>>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::function_templates_cpp::DeductionCalls;
        let (count, tail) = match calls {
            DeductionCalls::Nodes(call_arguments) => {
                let tail = &call_arguments[first as usize..];
                (tail.len() as u32, Some(tail))
            }
            DeductionCalls::SingleValue { .. } => (1u32, None),
        };
        let argument_count = arguments.len();
        self.deduce_elements(
            pattern,
            (count, true),
            depth,
            arguments,
            |j, trial| {
                let mut parameter = pattern;
                if let Some(prefixes) = prefixes {
                    let mut fixed = TypeList::try_with_len(argument_count, None)?;
                    for (slot, &prefix) in fixed.as_mut_slice().iter_mut().zip(prefixes.as_slice())
                    {
                        if let Some(prefix) = prefix
                            && j < prefix.param_count()
                        {
                            *slot = Some(prefix.param_list()[j as usize]);
                        }
                    }
                    let soft = SoftSubstitution::new(self);
                    let substituted = self.substitute(
                        Some(pattern),
                        &Substitution {
                            depth,
                            arguments: fixed.as_slice(),
                            elements: &[],
                            bound_element: None,
                        },
                    )?;
                    let Some(substituted) = substituted else {
                        return Ok(false);
                    };
                    if soft.failed() {
                        return Ok(false);
                    }
                    parameter = substituted;
                }
                match calls {
                    DeductionCalls::Nodes(_) => {
                        let argument = tail.must()[j as usize].must();
                        if argument.kind == ExprKind::BracedInit {
                            return Ok(true);
                        }
                        let facts = argument.get().facts.get();
                        if Self::NonstaticMemberName(facts) {
                            return Ok(false);
                        }
                        let facts = facts.must();
                        if facts.flags() & kOverloadSet != 0 {
                            crate::compat::cpp_try!(self.deduce_overloaded(
                                parameter,
                                facts.functions(),
                                depth,
                                trial,
                            ));
                            return Ok(true);
                        }
                        let Some(arg_type) = facts.r#type.get() else {
                            return Ok(false);
                        };
                        self.deduce_argument(parameter, arg_type, facts.category(), depth, trial)
                    }
                    DeductionCalls::SingleValue { r#type, category } => {
                        self.deduce_argument(parameter, r#type, category, depth, trial)
                    }
                }
            },
            prefixes,
        )
    }

    #[inline(never)]
    pub(super) fn expanded_argument(
        &self,
        argument: &'a TemplateArgument,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        out: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        if crate::compat::cpp_try!(self.integer_pack_argument(argument, scope, out)) {
            return Ok(());
        }
        let mut expansion = false;
        let name = Self::PlainTemplateName(argument, &mut expansion);
        let mut r#type = if let Some(name) = name {
            crate::compat::cpp_try!(self.template_name_argument(name.get(), scope, false))
        } else {
            None
        };
        if r#type.is_none() {
            r#type = crate::compat::cpp_try!(
                self.template_argument(argument, scope, location, None, false,)
            );
        }
        let r#type = r#type.must();
        if r#type.kind == TypeKind::BoundPack || r#type.kind == TypeKind::Pack {
            let target = if r#type.kind == TypeKind::Pack {
                Some(r#type)
            } else {
                r#type.element_type()
            };
            crate::compat::cpp_try!(Self::flattened_arguments(&[target], out));
            return Ok(());
        }
        let mut packs = PackList::new();
        let mut bound = TypeList::new();
        crate::compat::cpp_try!(Self::unexpanded_packs(
            Some(r#type),
            kAnyDepth,
            &mut packs,
            Some(&mut bound),
            true,
        ));
        if packs.is_empty() && bound.is_empty() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a pack expansion that names no parameter pack"),
            ));
        }
        let expanded = crate::compat::cpp_try!(self.types_.expansion(r#type));
        self.bound_expansion(expanded, out)
    }
}
