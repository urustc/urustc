use super::aggregates_h::{InitializesSubaggregate, IsAggregateClass};
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_declarations_h::DeductionGuideDecl;
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind};
use super::ast_names_h::Name;
use super::ast_types_h::{DeclSpecKind, TypeId};
use super::entity_records_h::{
    C_REGISTER_STORAGE, ClassEntity, EntityKind, TemplateParameterEntity,
};
use super::function_records_h::{DeductionGuideKind, FunctionEntity};
use super::identifier_table_h::Identifier;
use super::lookup_h::{LookupFilter, LookupResult};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Access, RefQualifier, Type, TypeKind};
use super::template_records_h::{DeductionHeadOrigins, TemplateHead, TypeList};
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::{ArenaCellSlice, all_some_refs, refs_as_opt_refs};
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::reentrant::Slot;
use std::ptr;

struct SwapTemplateEntities<'s, 'a> {
    slot: &'s Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>,
    entities: Vec<ArenaNode<'a, TemplateParameterEntity>>,
}

impl<'s, 'a> SwapTemplateEntities<'s, 'a> {
    fn new(slot: &'s Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>) -> Self {
        let mut entities = Vec::new();
        slot.swap(&mut entities);
        Self { slot, entities }
    }
}

impl Drop for SwapTemplateEntities<'_, '_> {
    fn drop(&mut self) {
        self.slot.swap(&mut self.entities);
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn class_deduction_head(
        &self,
        owner_node: ArenaNode<'a, ClassEntity>,
        inner: Option<ArenaNode<'a, TemplateHead>>,
        remap: &mut TypeList<'a>,
    ) -> Result<ArenaNode<'a, TemplateHead>, AnalyzerFailure> {
        let owner = owner_node.as_ref();
        let outer = owner_node
            .get_same_link(|c| &c.templ)
            .must()
            .get_same_link(|t| &t.head)
            .must();
        let Some(inner) = inner else {
            return Ok(outer);
        };
        let outer_ref = outer.as_ref();
        let inner_ref = inner.as_ref();
        let head = self.arena_.alloc_zeroed_node::<TemplateHead>()?;
        let outer_count = outer_ref.parameter_count();
        let total_count = outer_count.wrapping_add(inner_ref.parameter_count());
        head.set_ordinal(inner_ref.ordinal());
        inner.copy_same_link(|h| &h.argument_defaults, head, |h| &h.argument_defaults);
        let count = total_count as usize;
        let depth = if outer_count != 0 {
            u32::from(outer_ref.parameter_list()[0].depth.get())
        } else {
            0
        };
        let outer_scopes = outer.parallel_c(|h| &h.parameters).must();
        let inner_scopes = inner.parallel_c(|h| &h.parameters).must();
        head.try_init_parallel_group3_with(
            self.arena_,
            |h| &h.parameters,
            count,
            |i, defaults, values, scopes| -> Result<&'a TemplateParameterEntity, AnalyzerFailure> {
                let i_u32 = i as u32;
                let (source, source_scopes, position) = if i_u32 < outer_count {
                    (outer_ref, outer_scopes, i)
                } else {
                    (
                        inner_ref,
                        inner_scopes,
                        i_u32.wrapping_sub(outer_count) as usize,
                    )
                };
                let mut parameter = source.parameter_list()[position];
                if i_u32 >= outer_count {
                    let original = parameter;
                    let original_node = self
                        .types_
                        .template_param_node(original.base.r#type.get().must())
                        .must();
                    let renamed = self.new_entity_node::<TemplateParameterEntity>(
                        EntityKind::TemplateParameter,
                        original.base.name.borrow(),
                        original_node.get_same_link(|e| &e.base.owner),
                        None,
                    )?;
                    // Copy the whole record as in C++; its links keep their targets.
                    renamed.base.flags()[C_REGISTER_STORAGE]
                        .set(original.base.flags()[C_REGISTER_STORAGE].get());
                    renamed
                        .template_template
                        .set(original.template_template.get());
                    renamed.non_type.set(original.non_type.get());
                    renamed.pack.set(original.pack.get());
                    renamed.head_depth.set(original.head_depth.get());
                    renamed.copy_link_from(|e| &e.value_type, original, |e| &e.value_type);
                    renamed.copy_link_from(|e| &e.qualifier, original, |e| &e.qualifier);
                    renamed.copy_link_from(|e| &e.expression, original, |e| &e.expression);
                    original_node.copy_same_link(
                        |e| &e.expression_scope,
                        renamed,
                        |e| &e.expression_scope,
                    );
                    renamed.copy_link_from(|e| &e.packs, original, |e| &e.packs);
                    renamed.copy_link_from(|e| &e.nested_packs, original, |e| &e.nested_packs);
                    renamed.copy_link_from(|e| &e.named, original, |e| &e.named);
                    original_node.copy_same_link(
                        |e| &e.template_head,
                        renamed,
                        |e| &e.template_head,
                    );
                    original_node.copy_same_link(|e| &e.stand_in, renamed, |e| &e.stand_in);
                    renamed.copy_link_from(|e| &e.pending, original, |e| &e.pending);
                    renamed.copy_typed_key_prefixed(|e| &e.key, original, |e| &e.key);
                    renamed.ordinal.set(original.ordinal.get());
                    renamed.sizeof_packs.set(original.sizeof_packs.get());
                    renamed.friend_keyed.set(original.friend_keyed.get());
                    renamed.fixed.set(original.fixed.get());
                    renamed.copy_link_from(|e| &e.fixed_value, original, |e| &e.fixed_value);
                    renamed.copy_link_from(|e| &e.fixed_target, original, |e| &e.fixed_target);
                    renamed.copy_link_from(|e| &e.this_type, original, |e| &e.this_type);
                    renamed
                        .named_parameters
                        .set(original.named_parameters.get());
                    renamed.depth.set(depth as u16);
                    renamed.index.set(i_u32 as u16);
                    let canonical = if original.template_template.get() {
                        self.positional_template_parameter(
                            depth,
                            i_u32,
                            original.pack.get(),
                            original_node.get_same_link(|e| &e.template_head).must(),
                        )?
                    } else {
                        self.positional_parameter(
                            depth,
                            i_u32,
                            original.non_type.get(),
                            original.pack.get(),
                        )?
                    };
                    renamed.set_same_link(|e| &e.canonical, Some(canonical));
                    let named_ty = self.types_.named(
                        if original.template_template.get() {
                            TypeKind::TemplateTemplateParameter
                        } else {
                            TypeKind::TemplateParameter
                        },
                        renamed.upcast(),
                    )?;
                    renamed.set_link_ref(|e| &e.base.r#type, Some(named_ty));
                    parameter = renamed.as_ref();
                    let argument: &'a Type = if renamed.pack.get() {
                        let expanded = self.types_.expansion(named_ty)?;
                        self.types_.pack(&[expanded])?
                    } else {
                        named_ty
                    };
                    remap.push(Some(argument))?;
                }
                defaults.copy_from(i, source.default_types(), position);
                values.copy_from(i, source.default_values(), position);
                source_scopes
                    .node_at(position)
                    .copy_same_link(|l| l, scopes.node_at(i), |l| l);
                Ok(parameter)
            },
        )?;
        if inner_ref.parameter_count() != 0 {
            let renamed = Self::substitution_of(inner_ref, remap.as_slice());
            for &parameter in &head.as_ref().parameter_list()[outer_count as usize..] {
                if let Some(value_type) = parameter.value_type.get() {
                    let substituted = self.substitute(Some(value_type), &renamed)?;
                    self.arena_
                        .own_ref(parameter)
                        .set_link_ref(|e| &e.value_type, substituted);
                }
            }
        }
        head.trailing_pack.set(
            if count != 0 && head.parameter_list()[count - 1].pack.get() {
                head.parameter_count().wrapping_sub(1)
            } else {
                head.parameter_count()
            },
        );
        let shape = self.template_shape(head.as_ref().parameter_list())?;
        head.set_link_ref(|h| &h.shape, Some(shape));
        let origins = self.arena_.alloc_zeroed_node::<DeductionHeadOrigins>()?;
        origins.set_link_ref(|o| &o.owner, Some(owner));
        origins.set_same_link(|o| &o.outer, Some(outer));
        origins.set_same_link(|o| &o.inner, Some(inner));
        head.set_same_link(|h| &h.deduction_origins, Some(origins));
        Ok(head)
    }

    pub(super) fn class_deduction_guide(
        &self,
        cls: &'a ClassEntity,
        constructor: Option<ArenaNode<'a, FunctionEntity>>,
        copy: bool,
        aggregate: Option<TypeList<'a>>,
    ) -> Result<ArenaNode<'a, FunctionEntity>, AnalyzerFailure> {
        let cls_node = self.types_.class_node(cls.base.r#type.get().must()).must();
        let outer = cls_node
            .get_same_link(|c| &c.templ)
            .must()
            .get_same_link(|t| &t.head)
            .must();
        let inner = constructor
            .filter(|c| c.as_ref().templated.get())
            .and_then(|c| c.get_same_link(|f| &f.templ))
            .and_then(|t| t.get_same_link(|t| &t.head));
        let mut remap = TypeList::new();
        let head = self.class_deduction_head(cls_node, inner, &mut remap)?;
        let mut parameter_list = aggregate.unwrap_or_else(TypeList::new);
        let mut variadic = false;
        if copy {
            parameter_list.push(cls.base.r#type.get())?;
        } else if let Some(constructor_node) = constructor {
            let constructor = constructor_node.as_ref();
            let ty = constructor.base.r#type.get().must().canonical_type();
            if let Some(inner) = inner
                && inner.as_ref().parameter_count() != 0
            {
                self.substitute_list(
                    refs_as_opt_refs(ty.param_list()),
                    &Self::substitution_of(inner.as_ref(), remap.as_slice()),
                    &mut parameter_list,
                )?;
            } else {
                for &param in ty.param_list() {
                    parameter_list.push(Some(param))?;
                }
            }
            variadic = ty.variadic;
        }
        let param_slice = all_some_refs(parameter_list.as_slice()).must();
        let ty = self.types_.function(
            cls.base.r#type.get().must(),
            param_slice,
            variadic,
            0,
            RefQualifier::None,
        )?;
        let guide = self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            cls.base.name.borrow(),
            cls_node.get_same_link(|c| &c.base.owner),
            Some(ty),
        )?;
        guide.set_link_ref(|g| &g.signature, guide.as_ref().base.r#type.get());
        guide.templated.set(true);
        guide
            .is_explicit
            .set(constructor.is_some_and(|c| c.as_ref().is_explicit.get()));
        if let Some(constructor_node) = constructor {
            let constructor = constructor_node.as_ref();
            if let Some(defaults) = constructor_node.packed_cell_slice(|f| &f.default_arguments) {
                guide.set_packed_cell_slice(|g| &g.default_arguments, defaults);
            } else {
                guide.default_arguments.clear();
            }
            guide.copy_link_from(|g| &g.parameters, constructor, |c| &c.parameters);
            self.class_deduction_defaults(guide, constructor)?;
        } else {
            guide.default_arguments.clear();
            guide.set_link_ref(|g| &g.parameters, None);
        }
        let facts = self.function_template_facts(guide)?;
        facts.set_same_link(|f| &f.head, Some(head));
        facts
            .class_deduction_parameters
            .set(outer.parameter_count());
        facts.deduction_guide.set(if copy {
            DeductionGuideKind::Copy
        } else if inner.is_some() {
            DeductionGuideKind::TemplateConstructor
        } else {
            DeductionGuideKind::Constructor
        });
        Ok(guide)
    }

    pub(super) fn class_deduction_defaults(
        &self,
        guide: ArenaNode<'a, FunctionEntity>,
        constructor: &'a FunctionEntity,
    ) -> Result<(), BadAlloc> {
        if !guide.default_arguments.is_null() {
            return Ok(());
        }
        let Some(clause) = constructor.parameters.get() else {
            return Ok(());
        };
        let parameters = clause.parameters.as_slice();
        if parameters.len()
            != guide
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_count() as usize
        {
            return Ok(());
        }
        let mut defaults: Option<ArenaCellSlice<'a, Link<Expr>>> = None;
        for (i, param_slot) in parameters.iter().enumerate() {
            let Some(param) = param_slot.get() else {
                continue;
            };
            let Some(initializer) = param.get().default_argument.get() else {
                continue;
            };
            let Some(expr) = initializer.get().expression.get() else {
                continue;
            };
            let slice = match defaults {
                Some(slice) => slice,
                None => {
                    let slice = self
                        .arena_
                        .alloc_zeroed_cell_slice::<Link<Expr>>(parameters.len())?;
                    guide.set_packed_cell_slice(|g| &g.default_arguments, slice);
                    defaults = Some(slice);
                    slice
                }
            };
            slice.set_node(i, Some(expr));
        }
        Ok(())
    }

    pub(super) fn class_deduction_set(&self, cls: &'a ClassEntity) -> Result<u32, BadAlloc> {
        let mut index = self.class_deduction_index_.find(ptr::from_ref(cls).cast());
        if index == PointerMap::kMissing {
            index = self.class_deduction_sets_.len() as u32;
            self.class_deduction_sets_.push_empty_pair()?;
            self.class_deduction_index_
                .set(ptr::from_ref(cls).cast(), index)?;
        }
        Ok(index)
    }

    #[inline(never)]
    pub(super) fn class_deduction_candidates(
        &self,
        cls: &'a ClassEntity,
        arguments: &[Option<Node<'a, Expr>>],
        list: Option<Node<'a, BracedInitList>>,
        out: &mut Vec<ArenaNode<'a, FunctionEntity>>,
    ) -> Result<(), AnalyzerFailure> {
        let index = self.class_deduction_set(cls)? as usize;
        if self.class_deduction_sets_.second_is_empty(index) {
            let entry = self
                .names_
                .find(cls.scope.get().must(), self.constructor_key_.get().must());
            let mut node = entry.and_then(|entry| entry.functions);
            while let Some(current) = node {
                let constructor = current
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .and_then(ArenaNode::downcast::<FunctionEntity>);
                let guide = self.class_deduction_guide(cls, constructor, false, None)?;
                self.class_deduction_sets_.second_push(index, guide)?;
                node = current.get_same_link(|n| &n.next);
            }
            if self.class_deduction_sets_.second_is_empty(index) {
                let guide = self.class_deduction_guide(cls, None, false, None)?;
                self.class_deduction_sets_.second_push(index, guide)?;
            }
            let guide = self.class_deduction_guide(cls, None, true, None)?;
            self.class_deduction_sets_.second_push(index, guide)?;
        }
        self.class_deduction_sets_.second_assign_to(index, out)?;
        self.class_deduction_sets_.first_insert_to(index, out)?;
        if self.cxx20_.get()
            && !arguments.is_empty()
            && self.class_deduction_sets_.first_is_empty(index)
            && IsAggregateClass(cls)
        {
            // Only this initializer determines the aggregate candidate.
            let mut params = TypeList::new();
            let pack = self.aggregate_guide_bases(cls, arguments, list, &mut params)?;
            if !pack {
                self.aggregate_guide_members(cls, arguments, list, &mut params)?;
            }
            if pack || params.as_slice().len() == arguments.len() {
                let guide = self.class_deduction_guide(cls, None, false, Some(params))?;
                crate::compat::vector::push(out, guide)?;
            }
        }
        Ok(())
    }

    fn aggregate_guide_bases(
        &self,
        cls: &'a ClassEntity,
        args: &[Option<Node<'a, Expr>>],
        list: Option<Node<'a, BracedInitList>>,
        params: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if !cls.dependent_bases.get() || list.is_some_and(|l| l.items.designators_slice().is_some())
        {
            return Ok(false);
        }
        // A dependent base is absent from the concrete layout. Resolve
        // its written type in the pattern's own parameter scope.
        let facts = cls.templ.get().must();
        let Some(def) = facts.definition.get() else {
            return Ok(false);
        };
        let scope = self
            .arena_
            .own_graph(facts.definition_parameters.handle().must());
        let mut bases = cls.bases.get();
        for (i, b) in def.bases.as_slice().iter().enumerate() {
            if params.len() == args.len() {
                break;
            }
            if b.dependent.get() {
                if b.is_virtual
                    || (b.has_access && b.access != TokenKind::KW_PUBLIC)
                    || (!b.has_access && cls.key.get() == TokenKind::KW_CLASS)
                {
                    return Ok(false);
                }
                let depth = self.template_depth_.get();
                self.template_depth_.set(depth + 1);
                let found =
                    self.lookup_name(b.name.get().must().get(), scope, LookupFilter::Elaborated);
                self.template_depth_.set(depth);
                let Some(binding) = found?.binding else {
                    return Ok(false);
                };
                let Some(ty) = self.binding_type(binding.as_ref(), b.location)? else {
                    return Ok(false);
                };
                if b.pack {
                    params.push(Some(self.types_.expansion(ty)?))?;
                    if i + 1 == def.bases.as_slice().len() && cls.members.is_null() {
                        return Ok(true);
                    }
                } else {
                    params.push(Some(ty))?;
                }
            } else if let Some(base) = bases {
                self.aggregate_guide_element(base.entity().r#type.get().must(), args, params)?;
                bases = base.next.get();
            }
        }
        Ok(false)
    }

    fn aggregate_guide_members(
        &self,
        cls: &'a ClassEntity,
        args: &[Option<Node<'a, Expr>>],
        list: Option<Node<'a, BracedInitList>>,
        params: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let names = list.and_then(|l| l.get().items.designators_slice());
        let mut base = cls
            .bases
            .get()
            .filter(|_| names.is_none() && !cls.dependent_bases.get());
        while let Some(b) = base {
            if params.as_slice().len() == args.len() {
                return Ok(());
            }
            self.aggregate_guide_element(b.entity().r#type.get().must(), args, params)?;
            base = b.next.get();
        }
        let mut member = cls.members.get();
        while let Some(m) = member {
            let i = params.as_slice().len();
            if i == args.len() {
                break;
            }
            member = m.next.get();
            let var = m.variable.get().must();
            if m.bit_field.get() && var.name.is_null() {
                continue;
            }
            if let Some(names) = names
                && !names[i]
                    .get()
                    .is_some_and(|name| ptr::eq(var.name.get(), name))
            {
                continue;
            }
            self.aggregate_guide_element(var.r#type.get().must(), args, params)?;
            if cls.key.get() == TokenKind::KW_UNION {
                break;
            }
        }
        Ok(())
    }

    fn aggregate_guide_element(
        &self,
        ty: &'a Type,
        args: &[Option<Node<'a, Expr>>],
        params: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let arg = args[params.as_slice().len()].must();
        let mut param = ty;
        if ty.kind == TypeKind::Array {
            if arg.kind == ExprKind::BracedInit {
                param = self.types_.reference(ty, true)?;
            } else if arg.kind == ExprKind::Literal
                && arg
                    .get()
                    .facts
                    .get()
                    .and_then(|f| f.r#type.get())
                    .is_some_and(|t| t.kind == TypeKind::Array)
            {
                let cv = ty.cv | super::semantic_types_h::kConst;
                param = self
                    .types_
                    .reference(self.types_.qualified(ty, cv)?, false)?;
            } else if ty.has_array_bound() && ty.owner.is_null() {
                for _ in 0..ty.bound.min(args.len() as u64) {
                    if params.as_slice().len() == args.len() {
                        break;
                    }
                    self.aggregate_guide_element(ty.element_type().must(), args, params)?;
                }
                return Ok(());
            }
        } else if arg.kind != ExprKind::BracedInit
            && ty.kind == TypeKind::Class
            && !self.dependent_type(ty)
            && let Some(nested) = ty.class_entity()
            && IsAggregateClass(nested)
            && (!nested.bases.is_null() || !nested.members.is_null())
            && !InitializesSubaggregate(ty, arg)
        {
            return self.aggregate_guide_members(nested, args, None, params);
        }
        params.push(Some(param))?;
        Ok(())
    }

    #[cold]
    pub(super) fn deduction_default_lookup(
        &self,
        scope: &'a Scope,
        name: &'a Identifier,
        filter: LookupFilter,
        found: LookupResult<'a>,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let Some(binding) = found.binding else {
            return Ok(found);
        };
        let mut arguments = TypeList::new();
        let mut alloc_err = None;
        let Some((frame_id, pattern, mut instance)) =
            self.deduction_default_context_
                .find_map(|id, header, slice, slot| {
                    if binding.declared_in.get().is_some_and(|declared_in| {
                        header
                            .pattern
                            .scope
                            .get()
                            .is_some_and(|pattern_scope| ptr::eq(declared_in, pattern_scope))
                    }) && Self::encloses(Some(header.frame), Some(scope))
                    {
                        if slot.is_none() {
                            let count = header
                                .pattern
                                .templ
                                .get()
                                .must()
                                .head
                                .get()
                                .must()
                                .parameter_count() as usize;
                            for &arg in &slice[..count] {
                                if let Err(err) = arguments.push(arg) {
                                    alloc_err = Some(err);
                                    break;
                                }
                            }
                        }
                        Some((id, header.pattern, slot))
                    } else {
                        None
                    }
                })
        else {
            return Ok(found);
        };
        if let Some(err) = alloc_err {
            return Err(err.into());
        }
        if instance.is_none() {
            instance = self.class_specialization_ref(
                pattern,
                &arguments,
                0,
                self.soft_substitution_.get() == 0,
            )?;
            self.deduction_default_context_.set_slot(frame_id, instance);
        }
        let Some(instance) = instance else {
            return Ok(found);
        };
        if instance.templ.get().must().dependent.get() || !self.complete_class(instance.as_ref())? {
            return Ok(found);
        }
        Ok(self
            .names_
            .members(instance.as_ref().scope.get().must(), name, filter)?)
    }
}

/// A stationary analyzer's declaration and scope, lent from its dispatch arm.
pub(super) struct DeclaredGuideSite<'ctx, 'arena> {
    analyzer: &'ctx Analyzer<'arena>,
    decl: Node<'arena, DeductionGuideDecl>,
    scope: ArenaNode<'arena, Scope>,
}

impl<'ctx, 'arena> DeclaredGuideSite<'ctx, 'arena> {
    pub(super) fn owner(&self) -> &'ctx Analyzer<'arena> {
        self.analyzer
    }

    pub(super) fn enabled(&self) -> bool {
        self.analyzer.cxx17_.get()
    }

    pub(super) fn declaration(&self) -> &DeductionGuideDecl {
        self.decl.get()
    }

    pub(super) fn find_target(
        &self,
    ) -> Result<Option<DeclaredGuideTarget<'_, 'arena>>, AnalyzerFailure> {
        let decl = self.decl;
        let analyzer = self.analyzer;
        let scope = self.scope;
        let found = analyzer.names_.unqualified(
            scope.as_ref(),
            decl.get().name.get().must(),
            LookupFilter::Ordinary,
        )?;
        let Some(binding) = found.binding else {
            return Ok(None);
        };
        let cls = if !found.ambiguous {
            Analyzer::class_template_of(binding.as_ref().entity.handle())
        } else {
            None
        };
        let Some(cls) = cls else {
            return Ok(None);
        };
        if binding.kind != BindingKind::Type
            || cls
                .base
                .owner
                .get()
                .is_none_or(|owner| !ptr::eq(owner, analyzer.declaration_scope(scope.as_ref())))
        {
            return Ok(None);
        }
        Ok(Some(DeclaredGuideTarget {
            analyzer,
            decl,
            scope,
            cls,
            binding: binding.as_ref(),
        }))
    }
}

pub(super) struct DeclaredGuideTarget<'ctx, 'arena> {
    analyzer: &'ctx Analyzer<'arena>,
    decl: Node<'arena, DeductionGuideDecl>,
    scope: ArenaNode<'arena, Scope>,
    cls: &'arena ClassEntity,
    binding: &'arena Binding,
}

impl<'ctx, 'arena> DeclaredGuideTarget<'ctx, 'arena> {
    pub(super) fn access_matches(&self) -> bool {
        if self.cls.base.owner.get().must().kind != ScopeKind::Class {
            return true;
        }
        let access = match self.analyzer.current_access_.get() {
            TokenKind::KW_PRIVATE => Access::Private,
            TokenKind::KW_PROTECTED => Access::Protected,
            _ => Access::Public,
        };
        self.binding.access.get() == access
    }

    pub(super) fn result(self) -> DeclaredGuideResult<'ctx, 'arena> {
        let result = self.decl.get().result.get().must();
        DeclaredGuideResult {
            target: self,
            result,
        }
    }
}

pub(super) struct DeclaredGuideResult<'ctx, 'arena> {
    target: DeclaredGuideTarget<'ctx, 'arena>,
    result: RefNode<'arena, TypeId>,
}

pub(super) enum DeclaredGuideRegistration {
    WrongClass,
    Duplicate,
    Added,
}

impl DeclaredGuideResult<'_, '_> {
    pub(super) fn syntax(&self) -> &TypeId {
        self.result.get()
    }

    pub(super) fn specifier_name(&self) -> Option<&Name> {
        let specifier = self.result.get().specifiers.get(0)?;
        if specifier.kind != DeclSpecKind::Name {
            return None;
        }
        specifier.name().map(|node| node.get())
    }
}

pub(super) fn register_declared_guide(
    checked: super::declared_deduction_guides_cpp::CheckedGuideResult<'_, '_>,
) -> Result<DeclaredGuideRegistration, AnalyzerFailure> {
    let written = checked.into_result();
    let analyzer = written.target.analyzer;
    let decl = written.target.decl;
    let cls = written.target.cls;
    let scope = written.target.scope;
    let location = decl.base_.location;
    let result = written.result;

    let saved = analyzer.pending_prototype_.get();
    let ty = analyzer.apply_trailing_function_suffix(
        decl.get().parameters.get(),
        result,
        scope,
        location,
    )?;
    analyzer.pending_prototype_.set(saved);
    let ty = ty.must();
    let ret = ty.element_type().must().unqualified_type();
    let target_entity = (ret.kind == TypeKind::Class)
        .then(|| ret.entity.handle())
        .flatten();
    if !Analyzer::class_template_of(target_entity).is_some_and(|found| ptr::eq(found, cls)) {
        return Ok(DeclaredGuideRegistration::WrongClass);
    }
    let guide = analyzer.new_entity_node::<FunctionEntity>(
        EntityKind::Function,
        decl.get().name.get(),
        cls.base
            .owner
            .handle()
            .map(|h| analyzer.arena_.own_graph(h)),
        Some(ty),
    )?;
    let signature = analyzer.signature_of(ty)?;
    guide.set_link_ref(|g| &g.signature, Some(signature));
    guide.set_link_ref_node(|g| &g.parameters, decl.get().parameters.get());
    guide.is_explicit.set(decl.is_explicit);
    guide.templated.set(
        analyzer.template_list_.get().is_some()
            && analyzer
                .template_scope_
                .get()
                .is_some_and(|template_scope| ptr::eq(template_scope.as_ref(), scope.as_ref())),
    );
    if guide.templated.get() {
        let facts = analyzer.function_template_facts(guide)?;
        let head = {
            let entities = SwapTemplateEntities::new(&analyzer.template_entities_);
            analyzer.template_head(
                analyzer.template_list_.get().must().get(),
                analyzer.template_scope_.get().must(),
                &entities.entities,
            )?
        };
        facts.set_same_link(|f| &f.head, Some(head));
        let shape = analyzer.template_shape(head.as_ref().parameter_list())?;
        head.set_link_ref(|h| &h.shape, Some(shape));
        facts.trailing_result.set(true);
        facts.deduction_guide.set(DeductionGuideKind::Declared);
    }
    analyzer.record_default_arguments(guide, decl.get().parameters.get().must().get(), scope)?;
    let index = analyzer.class_deduction_set(cls)? as usize;
    let key = if guide.templated.get() {
        analyzer.declared_type(ty)?
    } else {
        guide.as_ref().signature.get().must()
    };
    let guide_shape = guide
        .as_ref()
        .templ
        .get()
        .and_then(|t| t.head.get())
        .map(|h| h.shape.ptr());
    let count = analyzer.class_deduction_sets_.first_len(index);
    for i in 0..count {
        let previous = analyzer.class_deduction_sets_.first_at(index, i).as_ref();
        let other = if previous.templated.get() {
            analyzer.declared_type(previous.base.r#type.get().must())?
        } else {
            previous.signature.get().must()
        };
        let previous_shape = previous
            .templ
            .get()
            .and_then(|t| t.head.get())
            .map(|h| h.shape.ptr());
        if ptr::eq(other, key)
            && previous.templated.get() == guide.templated.get()
            && (!guide.templated.get() || previous_shape == guide_shape)
        {
            return Ok(DeclaredGuideRegistration::Duplicate);
        }
    }
    analyzer.class_deduction_sets_.first_push(index, guide)?;
    Ok(DeclaredGuideRegistration::Added)
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn deduction_guide_declaration(
        &self,
        decl: Node<'a, DeductionGuideDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        super::declared_deduction_guides_cpp::declare_guide(DeclaredGuideSite {
            analyzer: self,
            decl,
            scope,
        })
    }
}
