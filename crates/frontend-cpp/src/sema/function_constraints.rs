//! Translation of dev/src/sema/function_constraints.cpp.
#![forbid(unsafe_code)]
use super::analysis_records_h::BodyContext;
use super::analyzer_h::{
    Analyzer, AnalyzerFailure, ConstraintOverload, ConstraintOverloadKey, Message,
};
use super::ast_expressions_h::Expr;
use super::ast_names_h::Name;
use super::ast_types_h::{
    DeclaratorSuffix, DeclaratorSuffixKind, FunctionQualifierKind, ParameterClause,
    TypeParameterConstraintNode,
};
use super::entity_records_h::{ClassEntity, EntityKind};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::lookup_h::OverloadVariant;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{FunctionList, Scope, ScopeKind};
use super::semantic_types_h::Type;
use super::template_records_h::{ConstraintPredicate, ConstraintStatus, TypeList};
use crate::compat::arena_h::ArenaNode;
use crate::compat::cpp_try;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use std::ptr;

#[derive(Clone, Copy)]
pub(super) struct ConstraintDeclarator<'a> {
    pub(super) r#type: &'a Type,
    pub(super) parameters: Option<&'a ParameterClause>,
    pub(super) after: ArenaNode<'a, Scope>,
    pub(super) function_suffix: Option<&'a DeclaratorSuffix>,
}

fn requires_clause_node<'a>(suffix: Option<&'a DeclaratorSuffix>) -> Option<Node<'a, Expr>> {
    let suffix = suffix?;
    if suffix.kind == DeclaratorSuffixKind::Function {
        for qualifier in suffix.qualifiers.as_slice() {
            if qualifier.kind == FunctionQualifierKind::Requires {
                return qualifier.noexcept_operand.get();
            }
        }
    }
    None
}

impl<'a> Analyzer<'a> {
    pub(super) fn function_constraint(
        &self,
        function: Option<&'a FunctionEntity>,
    ) -> Option<ArenaNode<'a, ConstraintPredicate>> {
        if !self.cxx20_.get() {
            return None;
        }
        let mut function = function?;
        if let Some(primary) = function.primary.get() {
            function = primary;
        }
        let index = self
            .function_constraint_index_
            .find(ptr::from_ref(function).cast());
        if index == PointerMap::kMissing {
            let head = function.templ.get().and_then(|templ| templ.head.get());
            self.template_constraint(head)
        } else {
            Some(self.template_constraints_.at(index as usize))
        }
    }

    pub(super) fn constraint_prototype(
        &self,
        info: &ConstraintDeclarator<'a>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let ty = info.r#type.canonical_type();
        let prototype = if let Some(parameters) = info.parameters {
            cpp_try!(self.prototype_scope(parameters, ty.param_list(), info.after))
        } else {
            debug_assert!(ty.param_list().is_empty());
            cpp_try!(self.new_scope_node(ScopeKind::Function, Some(info.after), None, None, None,))
        };
        Scope::set_dumped(prototype.as_ref(), false);
        Ok(prototype)
    }

    #[inline(never)]
    pub(super) fn attach_function_constraint(
        &self,
        function_node: ArenaNode<'a, FunctionEntity>,
        info: &ConstraintDeclarator<'a>,
        befriending: Option<&'a ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let function = function_node.as_ref();
        if !self.cxx20_.get() {
            return Ok(());
        }
        let Some(source) = requires_clause_node(info.function_suffix) else {
            return Ok(());
        };
        if self
            .function_constraint_index_
            .find(ptr::from_ref(function).cast())
            != PointerMap::kMissing
        {
            return Ok(());
        }
        let mut templated = function.templated.get();
        let mut scope = if let Some(befriending) = befriending {
            befriending.scope.get()
        } else {
            function.base.owner.get()
        };
        while let Some(current) = scope {
            if current.kind == ScopeKind::Class
                && let Some(entity) = current.entity.handle()
            {
                templated = templated || !entity.cast::<ClassEntity>().templ.is_null();
            }
            scope = current.parent.get();
        }
        if !templated {
            return Err(Self::error(
                self,
                source.location,
                Message::new(c"a trailing requires-clause requires a templated function"),
            ));
        }
        if function.is_virtual.get() {
            return Err(Self::error(
                self,
                source.location,
                Message::new(c"a virtual function cannot have a requires-clause"),
            ));
        }
        let head_node = function_node
            .get_same_link(|f| &f.templ)
            .and_then(|templ| templ.get_same_link(|t| &t.head));
        let head = head_node.map(ArenaNode::as_ref);
        let (predicate, index) = if let Some(existing) = self.template_constraint(head) {
            let index = self
                .template_constraint_index_
                .find(existing.as_ref().head.ptr().cast());
            (existing, index)
        } else {
            let owner = if function.templated.get() {
                self.template_scope_
                    .get()
                    .must()
                    .get_same_link(|s| &s.parent)
            } else {
                Some(info.after)
            };
            let fresh = cpp_try!(self.new_entity_node::<ConstraintPredicate>(
                EntityKind::ConstraintPredicate,
                None,
                owner,
                self.types_.fundamental_ref(FundamentalType::Bool),
            ));
            fresh.set_same_link(|p| &p.head, head_node);
            fresh.set_link(
                |p| &p.parameters,
                if function.templated.get() {
                    self.template_scope_.get()
                } else {
                    None
                },
            );
            fresh.as_ref().set_location(source.location);
            let index = self.template_constraints_.len() as u32;
            cpp_try!(self.template_constraints_.push(fresh));
            if let Some(head) = head {
                cpp_try!(
                    self.template_constraint_index_
                        .set(ptr::from_ref(head).cast(), index)
                );
            }
            (fresh, index)
        };
        predicate.set_link_node(|p| &p.trailing, Some(source));
        let prototype = cpp_try!(self.constraint_prototype(info));
        predicate.set_link(|p| &p.prototype, Some(prototype));
        if function.member.get() && !function.is_static.get() {
            let owner = function.base.owner.get().must();
            let closure = self.graph_.closure_index.find(owner.entity.ptr().cast());
            let this_type = if closure != PointerMap::kMissing {
                self.body_this_type()
            } else {
                let owner_type = owner.entity.get().must().r#type.get().must();
                let qualified = cpp_try!(
                    self.types_
                        .qualified(owner_type, function.base.r#type.get().must().function_cv,)
                );
                Some(cpp_try!(self.types_.pointer(qualified)))
            };
            predicate.set_link_ref(|p| &p.this_type, this_type);
        }
        cpp_try!(
            self.function_constraint_index_
                .set(ptr::from_ref(function).cast(), index)
        );
        if function.base.owner.get().must().kind != ScopeKind::Class {
            cpp_try!(self.check_constraint_definition(source, prototype));
        }
        Ok(())
    }

    pub(super) fn function_constraints_equivalent(
        &self,
        function: &'a FunctionEntity,
        info: &ConstraintDeclarator<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let predicate = self.function_constraint(Some(function));
        let earlier = predicate.and_then(|predicate| predicate.as_ref().trailing.node());
        let next = requires_clause_node(info.function_suffix);
        match (earlier, next) {
            (None, None) => Ok(true),
            (None, Some(_)) | (Some(_), None) => Ok(false),
            (Some(earlier), Some(next)) => {
                let predicate = predicate.must().as_ref();
                let mut context = BodyContext::zeroed();
                context.this_type = predicate.this_type.get();
                self.with_body_context(context, || {
                    let prototype = cpp_try!(self.constraint_prototype(info));
                    let earlier_prototype = predicate
                        .prototype
                        .handle()
                        .map(|h| self.arena_.own_graph(h));
                    self.constraints_equivalent(
                        Some(earlier),
                        earlier_prototype,
                        Some(next),
                        Some(prototype),
                    )
                })
            }
        }
    }

    #[inline(never)]
    pub(super) fn equivalent_function_constraints(
        &self,
        function: &'a FunctionEntity,
        templated: bool,
        info: &ConstraintDeclarator<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let head = function.templ.get().and_then(|templ| templ.head.get());
        Ok((!templated
            || cpp_try!(self.template_constraints_equivalent(
                head,
                self.current_template_constraint(),
                self.template_list_.get().map(RefNode::get),
                self.template_scope_.get(),
            )))
            && cpp_try!(self.function_constraints_equivalent(function, info)))
    }

    fn constraint_redeclaration_hash(
        &self,
        earlier: Option<&'a ConstraintPredicate>,
        next: Option<&ConstraintDeclarator<'a>>,
    ) -> Result<u64, AnalyzerFailure> {
        let base = self.decltype_words_.len();
        let head = if next.is_some() {
            self.current_template_constraint()
        } else {
            earlier.and_then(|e| e.definition.node())
        };
        let trailing = if let Some(next) = next {
            requires_clause_node(next.function_suffix)
        } else {
            earlier.and_then(|e| e.trailing.node())
        };
        let scope = if next.is_some() {
            self.template_scope_.get()
        } else {
            earlier
                .and_then(|e| e.parameters.handle())
                .map(|h| self.arena_.own_graph(h))
        };
        let mut known = cpp_try!(self.constraint_words(head, scope));
        let append_type = |index: u32, name: &'a Name| -> Result<bool, AnalyzerFailure> {
            let scope = scope.must();
            let scope_ref = scope.as_ref();
            cpp_try!(self.decltype_words_.push_u64(u64::from(index)));
            self.names_
                .with_parameter_prefix(scope_ref, scope_ref, index, || {
                    self.constraint_name_words(name, scope)
                })
        };
        if next.is_some()
            && let Some(list) = self.template_list_.get()
        {
            let mut i = 0u32;
            while known && i < list.get().parameters.len() {
                let parameter = list
                    .get()
                    .parameters
                    .get(i)
                    .and_then(|item| item.get())
                    .must();
                if let Some(name) = TypeParameterConstraintNode(parameter) {
                    known = cpp_try!(append_type(i, name.get()));
                }
                i += 1;
            }
        } else if let Some(earlier) = earlier {
            let list = earlier.type_constraint_list();
            let mut i = 0usize;
            while known && i < list.len() {
                let ty = &list[i];
                known = cpp_try!(append_type(ty.index.get(), ty.name.get().must(),));
                i += 1;
            }
        }
        if known && let Some(trailing) = trailing {
            known = cpp_try!(self.with_body_context(BodyContext::zeroed(), || {
                let prototype = if let Some(next) = next {
                    cpp_try!(self.constraint_prototype(next))
                } else {
                    self.arena_
                        .own_graph(earlier.must().prototype.handle().must())
                };
                self.constraint_words(Some(trailing), Some(prototype))
            }));
        }
        let hash = if known {
            (self.decltype_words_.fnv_hash_tail(base) as u64) | 1
        } else {
            0
        };
        self.decltype_words_.truncate(base);
        Ok(hash)
    }

    #[inline(never)]
    pub(super) fn constrained_overload_variant(
        &self,
        primary: ArenaNode<'a, FunctionList>,
        variants: Option<&'a OverloadVariant<'a>>,
        where_: &'a Scope,
        templated: bool,
        info: &ConstraintDeclarator<'a>,
    ) -> Result<Option<ArenaNode<'a, FunctionList>>, AnalyzerFailure> {
        let equivalent = |node: ArenaNode<'a, FunctionList>| -> Result<bool, AnalyzerFailure> {
            let function = node
                .as_ref()
                .binding
                .get()
                .must()
                .entity
                .handle()
                .must()
                .cast::<FunctionEntity>()
                .get();
            Ok(function
                .base
                .owner
                .get()
                .is_some_and(|owner| ptr::eq(owner, where_))
                && cpp_try!(self.equivalent_function_constraints(function, templated, info)))
        };
        if templated && where_.kind == ScopeKind::Namespace && self.class_depth_.get() == 0 {
            let hash = cpp_try!(self.constraint_redeclaration_hash(None, Some(info)));
            if hash != 0 {
                let mut group = self
                    .constraint_overload_groups_
                    .find(primary.as_ptr().cast());
                if group == PointerMap::kMissing {
                    group = self.indexed_constraint_overloads_.len() as u32;
                    cpp_try!(
                        self.constraint_overload_groups_
                            .set(primary.as_ptr().cast(), group)
                    );
                    cpp_try!(self.indexed_constraint_overloads_.push(None));
                }
                let indexed = self.indexed_constraint_overloads_.at(group as usize);
                let mut variant = variants;
                while let Some(current) = variant
                    && !indexed.is_some_and(|stop| ptr::eq(current, stop))
                {
                    let node = current.node.get().must();
                    let function = node
                        .as_ref()
                        .binding
                        .get()
                        .must()
                        .entity
                        .handle()
                        .must()
                        .cast::<FunctionEntity>()
                        .get();
                    let key = ConstraintOverloadKey {
                        primary: primary.as_ptr(),
                        hash: cpp_try!(
                            self.constraint_redeclaration_hash(
                                self.function_constraint(Some(function))
                                    .map(ArenaNode::as_ref),
                                None,
                            )
                        ),
                    };
                    let next_entry = self.constraint_overloads_.find(&key);
                    let entry = cpp_try!(self.arena_.alloc_node(ConstraintOverload {
                        node,
                        next: next_entry,
                    }))
                    .as_ref();
                    cpp_try!(self.constraint_overloads_.set(&key, &entry));
                    variant = current.next.get().map(ArenaNode::as_ref);
                }
                self.indexed_constraint_overloads_
                    .set_at(group as usize, variants);
                for hash in [hash, 0] {
                    let mut candidate = self.constraint_overloads_.find(&ConstraintOverloadKey {
                        primary: primary.as_ptr(),
                        hash,
                    });
                    while let Some(entry) = candidate {
                        if cpp_try!(equivalent(entry.node)) {
                            return Ok(Some(entry.node));
                        }
                        candidate = entry.next;
                    }
                }
                return Ok(None);
            }
        }
        let mut variant = variants;
        while let Some(current) = variant {
            let node = current.node.get().must();
            if cpp_try!(equivalent(node)) {
                return Ok(Some(node));
            }
            variant = current.next.get().map(ArenaNode::as_ref);
        }
        Ok(None)
    }

    pub(super) fn constraint_trailing_scope(
        &self,
        predicate: &'a ConstraintPredicate,
        arguments: &TypeList<'a>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let prototype = self.arena_.own_graph(predicate.prototype.handle().must());
        let Some(head) = predicate.head.get() else {
            return Ok(prototype);
        };
        let substitution = Self::substitution_of(head, arguments.as_slice());
        self.substituted_scope(prototype, &substitution, None, None)
    }

    #[inline(never)]
    pub(super) fn function_constraints_satisfied(
        &self,
        function: Option<&'a FunctionEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(predicate) = self.function_constraint(function) else {
            return Ok(true);
        };
        let function = function.must();
        let mut arguments = TypeList::new();
        if let Some(primary) = function.primary.get() {
            let count = primary
                .templ
                .get()
                .and_then(|templ| templ.head.get())
                .must()
                .parameter_count() as usize;
            let given = function.templ.get().must().argument_list();
            for &arg in &given[..count] {
                cpp_try!(arguments.push(Some(arg)));
            }
        }
        Ok(cpp_try!(self.predicate_result(predicate, &arguments, 0))
            != ConstraintStatus::Unsatisfied)
    }

    #[inline(never)]
    pub(super) fn function_constraints_subsume(
        &self,
        first: Option<&'a FunctionEntity>,
        second: Option<&'a FunctionEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        self.predicates_subsume(
            self.function_constraint(first),
            self.function_constraint(second),
        )
    }
}
