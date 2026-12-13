//! Translation of dev/src/sema/analyzer_range_for.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, DeclaratorUse, Message};
use super::ast_declarations_h::InitDeclarator;
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CallExpr, Expr, ExprKind, IdExpr, KeywordLiteralExpr, MemberExpr,
    ParenExpr, SubscriptExpr, UnaryExpr,
};
use super::ast_names_h::{Name, NameComponent, NameComponentKind};
use super::ast_statements_h::RangeForStmt;
use super::ast_types_h::{Declarator, Initializer, InitializerKind};
use super::conversions_h::ClassOfRef;
use super::declaration_records_h::{DeclaratorInfo, Specifiers};
use super::entity_records_h::{ClassEntity, Entity, EntityKind, VariableEntity};
use super::expression_facts_h::{
    ExprFacts, ValueCategory, kAnonymousMember, kDependentUse, kFolded, kImplicit, kImplicitThis,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::lookup_h::LookupFilter;
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::statement_facts_h::RangeForFacts;
use super::template_records_h::TypeList;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, OptChild, RefNode};
use crate::compat::zeroed::Zeroed;
use std::ops::ControlFlow;
use std::ptr;

const kRangeForSpellings: [&std::ffi::CStr; 10] = [
    c"begin", c"end", c"<range>", c"<begin>", c"<end>", c"<index>", c"__range", c"__begin",
    c"__end", c"__idx",
];

impl Zeroed for IdExpr {
    const ZEROED: Self = Self {
        base_: Zeroed::ZEROED,
        name: Zeroed::ZEROED,
    };
}

impl Zeroed for RangeForFacts {
    const ZEROED: Self = Self {
        range: Link::null(),
        begin: Link::null(),
        end: Link::null(),
        condition: Link::null(),
        increment: Link::null(),
        declaration: Zeroed::ZEROED,
    };
}

impl<'a> Analyzer<'a> {
    pub(super) fn range_for_identifier(
        &self,
        which: usize,
    ) -> Result<&'a Identifier, AnalyzerFailure> {
        if let Some(id) = self.range_for_identifiers_.at(which) {
            return Ok(id);
        }
        let id = self.special_key_ref(kRangeForSpellings[which])?;
        self.range_for_identifiers_.set_at(which, Some(id));
        Ok(id)
    }

    pub(super) fn implicit_name(
        &self,
        identifier: Option<&'a Identifier>,
        location: u32,
    ) -> Result<RefNode<'a, Name>, AnalyzerFailure> {
        let mut components = self.arena_.alloc_zeroed_draft_slice::<NameComponent>(1)?;
        components.as_mut_slice()[0].update_tagged_head(
            |c| &c.head,
            |h| {
                h.location = location;
                h.kind = NameComponentKind::Identifier;
            },
        );
        components.as_mut_slice()[0].set_tagged_a(|c| &c.head, identifier);
        let components = components.publish();
        let mut name = self.arena_.as_discard_arena().alloc_zeroed::<Name>()?;
        name.set(|n| &n.location, location);
        name.set_list(|n| &n.components, components);
        Ok(name.publish_ref())
    }

    pub(super) fn implicit_id_expr(
        &self,
        identifier: Option<&'a Identifier>,
        location: u32,
    ) -> Result<Node<'a, IdExpr>, AnalyzerFailure> {
        let mut arena = self.arena_.as_discard_arena();
        let mut node = arena.alloc_zeroed::<IdExpr>()?;
        node.sub_mut(|id| &id.base_).set(|e| &e.location, location);
        node.sub_mut(|id| &id.base_).set(|e| &e.kind, ExprKind::Id);
        let mut components = self.arena_.alloc_zeroed_draft_slice::<NameComponent>(1)?;
        components.as_mut_slice()[0].update_tagged_head(
            |c| &c.head,
            |h| {
                h.location = location;
                h.kind = NameComponentKind::Identifier;
            },
        );
        components.as_mut_slice()[0].set_tagged_a(|c| &c.head, identifier);
        let components = components.publish();
        let mut name = arena.alloc_zeroed::<Name>()?;
        name.set(|n| &n.location, location);
        name.set_list(|n| &n.components, components);
        node.set_ref(|id| &id.name, Some(name.publish_ref()));
        Ok(node.publish_derived())
    }

    pub(super) fn implicit_constant(
        &self,
        ty: &'a Type,
        value: u64,
        location: u32,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let mut constant = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
        constant
            .sub_mut(|id| &id.base_)
            .set(|e| &e.location, location);
        constant
            .sub_mut(|id| &id.base_)
            .set(|e| &e.kind, ExprKind::Id);
        let key = self.range_for_identifier(9)?;
        let name = self.implicit_name(Some(key), location)?;
        constant.set_ref(|id| &id.name, Some(name));
        let constant = constant.publish_derived().upcast();
        let facts = self.new_facts_node(constant, Some(ty), ValueCategory::PRValue)?;
        let facts = facts.as_ref();
        facts.set_flags(kImplicit | kFolded);
        facts.set_value(value);
        Ok(constant)
    }

    pub(super) fn typed_already(&self, expr: Node<'a, Expr>) -> &'a ExprFacts {
        let facts = expr.get().facts.get().must();
        let mask = kImplicit | kDependentUse;
        if facts.flags() & mask == mask {
            self.names_.note_dependent_use();
        }
        facts
    }
}

fn DeclaratorId<'a>(mut d: Option<RefNode<'a, Declarator>>) -> Option<RefNode<'a, Name>> {
    while let Some(current) = d {
        if let Some(name) = current.get().name.get() {
            return Some(name);
        }
        d = current.get().nested.get();
    }
    None
}

fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn ClosureBody(
    graph: &super::semantic_unit_h::SemanticGraph<'_>,
    function: Option<&FunctionEntity>,
) -> bool {
    let Some(function) = function else {
        return false;
    };
    if !function.member.get() {
        return false;
    }
    let owner = function.base.owner.get().must();
    let Some(entity) = owner.entity.get() else {
        return false;
    };
    graph
        .closure_call(ptr::from_ref(entity).cast())
        .is_some_and(|call| ptr::eq(call, function))
}

struct Known<'s, 'a> {
    analyzer: &'s Analyzer<'a>,
    depth: u32,
    this_type: Option<&'a Type>,
}

impl<'s, 'a> Known<'s, 'a> {
    fn new(
        analyzer: &'s Analyzer<'a>,
        function: Option<&'a FunctionEntity>,
    ) -> Result<Self, AnalyzerFailure> {
        let depth = analyzer.template_depth_.get();
        let this_type = analyzer.body_this_type();
        if this_type.is_none()
            && let Some(function) = function
            && function.member.get()
            && !function.is_static.get()
            && let Some(owner) = function.base.owner.get().must().entity.get()
        {
            let q = analyzer.types_.qualified(
                owner.r#type.get().must(),
                function.base.r#type.get().must().function_cv,
            )?;
            let pointer = analyzer.types_.pointer(q)?;
            analyzer.set_body_field(|body| &mut body.this_type, Some(pointer));
        }
        let guard = Self {
            analyzer,
            depth,
            this_type,
        };
        analyzer.template_depth_.set(0);
        analyzer
            .unevaluated_
            .set(analyzer.unevaluated_.get().wrapping_add(1));
        Ok(guard)
    }
}

impl Drop for Known<'_, '_> {
    fn drop(&mut self) {
        self.analyzer
            .set_body_field(|body| &mut body.this_type, self.this_type);
        self.analyzer.template_depth_.set(self.depth);
        self.analyzer
            .unevaluated_
            .set(self.analyzer.unevaluated_.get().wrapping_sub(1));
    }
}

struct RangeUse<'s, 'a> {
    analyzer: &'s Analyzer<'a>,
    named: Option<Node<'a, Expr>>,
    range: Option<RefNode<'a, InitDeclarator>>,
    location: u32,
    dependent: bool,
}

impl<'a> RangeUse<'_, 'a> {
    fn call(&self) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        if let Some(named) = self.named {
            self.analyzer.implicit_copy(named)
        } else {
            self.analyzer
                .implicit_use(self.range.must(), self.location, self.dependent)
        }
    }
}

struct RangeExpressions<'a> {
    condition: Node<'a, Expr>,
    increment: Node<'a, Expr>,
    element: Node<'a, Expr>,
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn range_for(
        &self,
        loop_: Node<'a, RangeForStmt>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let loop_ref = loop_.get();
        self.condition_specifiers(&loop_ref.specifiers)?;
        let mut block =
            self.new_scope_node(ScopeKind::Block, Some(scope), Some(scope), None, None)?;
        let has_body = self.semantic() && !self.body_.is_null();
        let body_pattern = has_body && self.body_field(|b| &b.pattern).unwrap_or(false);
        if has_body && !body_pattern && self.deferring_reserved_.get() != 0 {
            let unevaluated = self.unevaluated_.get();
            self.range_for_equivalent(loop_, block)?;
            if self.deferred_reserved_call() {
                let deferred_at = self.failure_.get().location;
                Self::consume_deferred_call(self);
                self.unevaluated_.set(unevaluated);
                let mut declared = Specifiers::zeroed();
                self.specifiers(
                    loop_ref.specifiers.view(),
                    scope,
                    &mut declared,
                    false,
                    false,
                )?;
                if declared.r#type.is_none() || self.holds_auto(declared.r#type) {
                    Self::defer_reserved_call(self, deferred_at);
                    return Ok(());
                }
                self.body_field(|b| &b.function)
                    .flatten()
                    .must()
                    .unanalyzed_body()
                    .set(true);
                block =
                    self.new_scope_node(ScopeKind::Block, Some(scope), Some(scope), None, None)?;
                self.set_body_field(|b| &mut b.pattern, true);
                self.range_for_names(loop_, block)?;
                self.set_body_field(|b| &mut b.pattern, false);
            }
        } else if has_body && !body_pattern {
            self.range_for_equivalent(loop_, block)?;
        } else {
            self.range_for_names(loop_, block)?;
        }
        if self.deferred_reserved_call() {
            return Ok(());
        }
        if has_body {
            self.modify_body_field(|b| &mut b.loops, |loops| *loops = loops.wrapping_add(1));
        }
        self.substatement(loop_ref.body.get(), block)?;
        if has_body {
            self.modify_body_field(|b| &mut b.loops, |loops| *loops = loops.wrapping_sub(1));
        }
        Ok(())
    }

    pub(super) fn range_for_names(
        &self,
        loop_: Node<'a, RangeForStmt>,
        block: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let uses = self.names_.dependent_uses();
        let loop_ref = loop_.get();
        self.expression(loop_ref.range.get(), block, false)?;
        let names_dependent = self.names_.dependent_uses() != uses;
        let mut s = Specifiers::zeroed();
        self.specifiers(loop_ref.specifiers.view(), block, &mut s, false, false)?;
        let loc = loop_ref.base_.location;
        if s.r#type.is_none() {
            return Err(self.error(
                loc,
                Message::new(c"range-based for declaration without a type"),
            ));
        }
        let mut ty = s.r#type;
        if let Some(auto) = self.auto_placeholder_ref()
            && ty.is_some_and(|t| ptr::eq(t, auto))
        {
            let mut element: Option<&'a Type> = None;
            let mut dependent: Option<&'a Type> = None;
            let mut category = ValueCategory::LValue;
            let range_node = loop_ref.range.get().must();
            if let Some(list) = range_node.downcast::<BracedInitList>() {
                let list_ref = list.get();
                if list_ref.elements.is_empty() {
                    return Err(self.error(
                        loc,
                        Message::new(
                            c"a range-based for over an empty braced-init-list deduces no element type",
                        ),
                    ));
                }
                for i in 0..list_ref.elements.len() {
                    let item = list_ref.elements.as_slice()[i as usize].get().must();
                    if item.kind == ExprKind::BracedInit {
                        continue;
                    }
                    let Some(mut it) = self.decltype_type(Some(item), Some(block))? else {
                        if self.deferred_reserved_call() {
                            return Ok(());
                        }
                        unreachable!("decltype_type returned None without deferral");
                    };
                    let item_category =
                        if it.kind == TypeKind::LValueReference || item.kind == ExprKind::Id {
                            ValueCategory::LValue
                        } else {
                            ValueCategory::PRValue
                        };
                    if it.is_reference() {
                        it = it.element_type().must();
                    }
                    if self.template_depth_.get() != 0 && self.dependent_type(it) {
                        if dependent.is_none() {
                            dependent = Some(it);
                        }
                        continue;
                    }
                    let mut deduced = TypeList::new();
                    deduced.push(None)?;
                    if !self.deduce_argument(auto, it, item_category, 0, &mut deduced)?
                        || deduced.as_slice()[0].is_none()
                        || element.is_some_and(|el| {
                            !ptr::eq(
                                deduced.as_slice()[0].must().canonical_type(),
                                el.canonical_type(),
                            )
                        })
                    {
                        return Err(self.error(
                            item.location,
                            Message::new(
                                c"a braced-init-list range's elements deduce different types (7.1.6.4p6)",
                            ),
                        ));
                    }
                    element = deduced.as_slice()[0];
                }
                if element.is_none() && dependent.is_none() {
                    return Err(self.error(
                        loc,
                        Message::new(
                            c"a braced-init-list range without an element that deduces its type (7.1.6.4p6)",
                        ),
                    ));
                }
                if dependent.is_none() {
                    self.declared_initializer_list(loc)?;
                }
                if let Some(el) = element {
                    element = Some(self.types_.qualified(el, kConst)?);
                }
            } else {
                let Some(mut range) = self.decltype_type(loop_ref.range.get(), Some(block))? else {
                    if self.deferred_reserved_call() {
                        return Ok(());
                    }
                    unreachable!("decltype_type returned None without deferral");
                };
                if range.is_reference() {
                    range = range.element_type().must();
                }
                if range.kind == TypeKind::Array {
                    element = range.element_type();
                } else if self.template_depth_.get() == 0 {
                    return Err(
                        self.error(loc, Message::new(c"unsupported range-based for deduction"))
                    );
                } else if self.semantic() && !self.body_.is_null() {
                    element =
                        self.known_range_element(loop_, block, names_dependent, &mut category)?;
                }
                if element.is_none() && self.template_depth_.get() != 0 {
                    dependent = self.dependent_decltype(range_node, block)?;
                }
            }
            if dependent.is_some() {
                ty = dependent;
            } else {
                let saved_auto = self.auto_declarator_.get();
                self.auto_declarator_.set(true);
                let declared = self
                    .declarator(
                        loop_ref.declarator.get().map(RefNode::get),
                        Some(auto),
                        block,
                        loc,
                        Some(&s),
                        DeclaratorUse::Declaration,
                    )?
                    .r#type;
                self.auto_declarator_.set(saved_auto);
                let element = element.must();
                if loop_ref.array_decomposition_by_value && element.kind == TypeKind::Array {
                    ty = Some(self.types_.qualified(element, s.cv)?);
                } else {
                    let mut deduced = TypeList::new();
                    deduced.push(None)?;
                    if !self.holds_auto(declared)
                        || !self.deduce_argument(
                            self.replaced_auto(declared.must(), auto, s.cv)?,
                            element,
                            category,
                            0,
                            &mut deduced,
                        )?
                        || deduced.as_slice()[0].is_none()
                    {
                        return Err(self.error(
                            loc,
                            Message::new(
                                c"auto deduction fails for the range's element (7.1.6.4p6)",
                            ),
                        ));
                    }
                    ty = Some(self.replaced_auto(
                        declared.must(),
                        deduced.as_slice()[0].must(),
                        s.cv,
                    )?);
                }
            }
        } else {
            ty = self
                .declarator(
                    loop_ref.declarator.get().map(RefNode::get),
                    ty,
                    block,
                    loc,
                    None,
                    DeclaratorUse::Declaration,
                )?
                .r#type;
        }
        let Some(id) = DeclaratorId(loop_ref.declarator.get()) else {
            return Err(self.error(
                loc,
                Message::new(c"range-based for declaration without a name"),
            ));
        };
        let name = id.get().last_component().identifier();
        let variable =
            self.new_entity_node::<VariableEntity>(EntityKind::Variable, name, Some(block), ty)?;
        let binding =
            self.new_binding_node(BindingKind::Variable, name, Some(variable.upcast()), ty)?;
        Self::print_in_node(block, binding);
        self.declare_in(block, binding)?;
        let dependent = ty.is_some_and(|t| self.dependent_type(t));
        binding.as_ref().set_dependent(dependent);
        Ok(())
    }

    pub(super) fn known_range_element(
        &self,
        loop_: Node<'a, RangeForStmt>,
        block: ArenaNode<'a, Scope>,
        names_dependent: bool,
        category: &mut ValueCategory,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let function = self
            .for_each_body_field(
                |body| &body.function,
                |function| {
                    if !ClosureBody(self.graph_, function) {
                        ControlFlow::Break(function)
                    } else {
                        ControlFlow::Continue(())
                    }
                },
            )
            .flatten();
        let loop_ref = loop_.get();
        let mut member: Option<GraphRef<'a, VariableEntity>> = None;
        if names_dependent || self.type_dependent(loop_ref.range.get(), block)? {
            let Some(function) = function else {
                return Ok(None);
            };
            if !function.member.get() {
                return Ok(None);
            }
            let Some(owner) = function.base.owner.get() else {
                return Ok(None);
            };
            let Some(cls) = (owner.kind == ScopeKind::Class)
                .then(|| owner.entity.get_as::<ClassEntity>())
                .flatten()
            else {
                return Ok(None);
            };
            let inner = WithoutParentheses(loop_ref.range.get().must());
            // Kind Id exactly, as the C++ tests: a concept-id shares the record.
            let (name, arrow) = if inner.kind == ExprKind::Id
                && let Some(id) = inner.downcast::<IdExpr>()
            {
                (id.get().name.get(), false)
            } else if let Some(access) = inner.downcast::<MemberExpr>() {
                let object = WithoutParentheses(access.get().base.node().must());
                if access.op != TokenKind::OP_ARROW
                    || !object
                        .downcast::<KeywordLiteralExpr>()
                        .is_some_and(|literal| literal.keyword == TokenKind::KW_THIS)
                {
                    return Ok(None);
                }
                (access.get().member.get(), true)
            } else {
                (None, false)
            };
            let Some(name) = name else {
                return Ok(None);
            };
            if name.qualified() {
                return Ok(None);
            }
            let last = name.get().last_component();
            if last.kind != NameComponentKind::Identifier || last.has_arguments {
                return Ok(None);
            }
            let saved = self.names_.dependent_uses();
            let key = last.identifier().must();
            let found = if arrow {
                self.names_
                    .qualified(cls.scope.get().must(), key, LookupFilter::Ordinary)?
            } else {
                self.names_
                    .unqualified(block.as_ref(), key, LookupFilter::Ordinary)?
            };
            self.names_.set_dependent_uses(saved);
            if !found.found() || found.ambiguous {
                return Ok(None);
            }
            let binding = found.binding.must().as_ref();
            if binding.kind != BindingKind::Variable {
                return Ok(None);
            }
            let Some(variable_handle) = binding
                .entity
                .handle()
                .and_then(GraphRef::downcast::<VariableEntity>)
            else {
                return Ok(None);
            };
            let variable = variable_handle.get();
            let Some(home) = variable.base.owner.get() else {
                return Ok(None);
            };
            let Some(holder) = (home.kind == ScopeKind::Class)
                .then(|| home.entity.get_as::<ClassEntity>())
                .flatten()
            else {
                return Ok(None);
            };
            if variable
                .base
                .r#type
                .get()
                .is_some_and(|t| self.dependent_type(t))
            {
                return Ok(None);
            }
            if variable.member.get()
                && (function.is_static.get()
                    || variable.bit_field.get()
                    || (!ptr::eq(holder, cls)
                        && !self.conversions().is_base_of(Some(holder), Some(cls))?))
            {
                return Ok(None);
            }
            member = Some(variable_handle);
        }
        let _known = Known::new(self, function)?;
        let loc = loop_ref.base_.location;
        let typed_range = if let Some(member_handle) = member {
            let variable = member_handle.get();
            let cv = if variable.member.get() && !variable.is_mutable.get() {
                function.must().base.r#type.get().must().function_cv
            } else {
                0
            };
            let mt = variable.base.r#type.get().must();
            let member_type = if mt.is_reference() {
                mt.element_type().must()
            } else {
                self.types_.qualified(mt, cv)?
            };
            let mut use_ = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
            use_.sub_mut(|id| &id.base_).set(|e| &e.location, loc);
            use_.sub_mut(|id| &id.base_).set(|e| &e.kind, ExprKind::Id);
            let name = self.implicit_name(variable.base.name.borrow(), loc)?;
            use_.set_ref(|id| &id.name, Some(name));
            let use_ = use_.publish_derived().upcast();
            let facts = self.new_facts_node(use_, Some(member_type), ValueCategory::LValue)?;
            facts.set_link_graph(|f| &f.entity, Some(member_handle.upcast()));
            Some(facts.as_ref())
        } else {
            self.typed_value(loop_ref.range.get(), block)?
        };
        let cls = typed_range.and_then(|facts| ClassOfRef(facts.r#type.get().must()));
        if let Some(facts) = typed_range
            && let Some(element) = facts.r#type.get().must().array_element()
        {
            return Ok(Some(element));
        }
        let Some(class) = cls else {
            return Ok(None);
        };
        if self.builtin_list_class(Some(class)) || !self.require_complete(Some(class))? {
            return Ok(None);
        }
        // begin uses the hidden range variable as an lvalue. Leave the
        // original initializer's category and flags available to runtime analysis.
        let mut range = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
        range.sub_mut(|id| &id.base_).set(|e| &e.location, loc);
        range.sub_mut(|id| &id.base_).set(|e| &e.kind, ExprKind::Id);
        let key = self.range_for_identifier(2)?;
        let name = self.implicit_name(Some(key), loc)?;
        range.set_ref(|id| &id.name, Some(name));
        let range_node = range.publish_derived().upcast();
        let range_facts = self.new_facts_node(
            range_node,
            typed_range.must().r#type.get(),
            ValueCategory::LValue,
        )?;
        range_facts.as_ref().or_flags(kImplicit);
        let begin_name = self.range_for_identifier(0)?;
        let class_scope = class.scope.get().must();
        self.implicit_members_for(class_scope, Some(begin_name))?;
        let members = self
            .names_
            .qualified(class_scope, begin_name, LookupFilter::Ordinary)?
            .found()
            || self
                .names_
                .qualified(
                    class_scope,
                    self.range_for_identifier(1)?,
                    LookupFilter::Ordinary,
                )?
                .found();
        let mut call_draft = self.arena_.as_discard_arena().alloc_zeroed::<CallExpr>()?;
        call_draft.sub_mut(|c| &c.base_).set(|e| &e.location, loc);
        call_draft
            .sub_mut(|c| &c.base_)
            .set(|e| &e.kind, ExprKind::Call);
        let call = if members {
            let mut access = self
                .arena_
                .as_discard_arena()
                .alloc_zeroed::<MemberExpr>()?;
            access.sub_mut(|m| &m.base_).set(|e| &e.location, loc);
            access
                .sub_mut(|m| &m.base_)
                .set(|e| &e.kind, ExprKind::Member);
            access.set(|m| &m.op, TokenKind::OP_DOT);
            access.set_link_node(|m| &m.base, Some(range_node));
            let name = self.implicit_name(Some(begin_name), loc)?;
            access.set_ref(|m| &m.member, Some(name));
            call_draft.set_link_node(|c| &c.callee, Some(access.publish_derived().upcast()));
            call_draft.publish_derived()
        } else {
            let mut arguments = self.arena_.alloc_zeroed_draft_slice::<OptChild<Expr>>(1)?;
            arguments.set_child(0, Some(range_node));
            let arguments = arguments.publish();
            let mut callee = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
            callee.sub_mut(|id| &id.base_).set(|e| &e.location, loc);
            callee
                .sub_mut(|id| &id.base_)
                .set(|e| &e.kind, ExprKind::Id);
            let name = self.implicit_name(Some(begin_name), loc)?;
            callee.set_ref(|id| &id.name, Some(name));
            call_draft.set_link_node(|c| &c.callee, Some(callee.publish_derived().upcast()));
            call_draft.set_opt_child_list_cell(|c| &c.arguments, arguments);
            let call = call_draft.publish_derived();
            self.argument_dependent_call(call, begin_name, true, block)?;
            call
        };
        let mut dereference = self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>()?;
        dereference.sub_mut(|u| &u.base_).set(|e| &e.location, loc);
        dereference
            .sub_mut(|u| &u.base_)
            .set(|e| &e.kind, ExprKind::Unary);
        dereference.set(|u| &u.op, TokenKind::OP_STAR);
        dereference.set_child(|u| &u.operand, Some(call.upcast()));
        let dereference = dereference.publish_derived().upcast();
        let Some(item) = self.typed_value(Some(dereference), block)? else {
            return Ok(None);
        };
        *category = item.category();
        Ok(item.r#type.get())
    }

    pub(super) fn implicit_variable(
        &self,
        key: usize,
        declared: &'a Type,
        init: Node<'a, Expr>,
        block: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<RefNode<'a, InitDeclarator>>, AnalyzerFailure> {
        let mut initializer = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<Initializer>()?;
        initializer.set(|i| &i.location, location);
        initializer.set(|i| &i.kind, InitializerKind::Assign);
        initializer.set_child(|i| &i.expression, Some(init));
        let initializer = initializer.publish_ref();
        let mut s = Specifiers::zeroed();
        s.r#type = Some(declared);
        s.location = location;
        s.uses = self.names_.dependent_uses();
        let mut info = DeclaratorInfo::zeroed();
        info.r#type = Some(declared);
        let name_id = self.range_for_identifier(key)?;
        info.name = Some(self.implicit_name(Some(name_id), location)?);
        info.location = location;
        if self.holds_auto(Some(declared)) {
            let saved_auto = self.auto_deduced_.get();
            self.auto_deduced_.set(None);
            info.r#type = self.deduced_type(
                &s,
                declared,
                Some(initializer),
                None,
                block,
                location,
                false,
            )?;
            self.auto_deduced_.set(saved_auto);
            if self.deferred_reserved_call() {
                return Ok(None);
            }
        }
        let binding = self
            .declare_variable(&s, &info, Some(initializer), block, location, false)?
            .must();
        let entity = binding.get_same_link(|b| &b.entity).must();
        entity.set_identity_link(|e| &e.name, Some(self.range_for_identifier(key + 4)?));
        let mut variable = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<InitDeclarator>()?;
        variable.set_ref(|v| &v.initializer, Some(initializer));
        variable.set_link_arena(|v| &v.declared, Some(binding));
        Ok(Some(variable.publish_ref()))
    }

    pub(super) fn implicit_use(
        &self,
        variable: RefNode<'a, InitDeclarator>,
        location: u32,
        dependent: bool,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let entity_handle = variable.get().declared.get().must().entity.handle().must();
        let entity = entity_handle.get();
        let declared_type = entity.r#type.get().must();
        let ty = if declared_type.is_reference() {
            declared_type.element_type().must()
        } else {
            declared_type
        };
        let mut use_ = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
        use_.sub_mut(|id| &id.base_).set(|e| &e.location, location);
        use_.sub_mut(|id| &id.base_).set(|e| &e.kind, ExprKind::Id);
        let name = self.implicit_name(entity.name.borrow(), location)?;
        use_.set_ref(|id| &id.name, Some(name));
        let use_ = use_.publish_derived().upcast();
        let facts = self.new_facts_node(use_, Some(ty), ValueCategory::LValue)?;
        facts.set_link_graph(|f| &f.entity, Some(entity_handle));
        facts
            .as_ref()
            .set_flags(kImplicit | if dependent { kDependentUse } else { 0 });
        Ok(use_)
    }

    pub(super) fn implicit_copy(
        &self,
        named: Node<'a, Expr>,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let id = WithoutParentheses(named).cast::<IdExpr>();
        let mut use_ = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
        use_.sub_mut(|e| &e.base_)
            .set(|e| &e.location, id.get().base_.location);
        use_.sub_mut(|e| &e.base_).set(|e| &e.kind, ExprKind::Id);
        use_.set_ref(|e| &e.name, id.get().name.get());
        let use_ = use_.publish_derived().upcast();
        let src_facts = id.get().base_.facts.get().must();
        let facts = self.new_facts_node(use_, src_facts.r#type.get(), src_facts.category())?;
        // The C++ assigns the whole record; the copy keeps its links.
        let mut saved = src_facts.snapshot();
        ExprFacts::restore_from(facts.as_in_arena(), &mut saved);
        facts.set_identity_link(|f| &f.conversion, None);
        facts.as_ref().or_flags(kImplicit);
        Ok(use_)
    }

    pub(super) fn argument_dependent_call(
        &self,
        call: Node<'a, CallExpr>,
        name: &'a Identifier,
        bound: bool,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<&'a ExprFacts, AnalyzerFailure> {
        let call_ref = call.get();
        for arg in call_ref.arguments.iter() {
            self.typed_value(arg.get(), scope)?;
        }
        self.expression_scope_.set(Some(scope));
        self.adl_functions_.clear();
        self.argument_dependent(call_ref.arguments.as_nodes(), name, bound)?;
        if self.adl_functions_.is_empty() {
            return Err(self.error(
                call_ref.base_.location,
                Message::new(
                    c"no begin or end function for the range (6.5.4p1: argument-dependent lookup)",
                ),
            ));
        }
        let Some(facts) = self
            .explicit_arguments_
            .with_cleared(|| self.resolved_call(call, None, None, false, None, false, None))?
        else {
            return Err(self.error(
                call_ref.base_.location,
                Message::new(c"no viable begin or end function for the range"),
            ));
        };
        facts.or_flags(kImplicit);
        Ok(facts)
    }

    pub(super) fn range_for_equivalent(
        &self,
        loop_: Node<'a, RangeForStmt>,
        block: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let loop_ref = loop_.get();
        let location = loop_ref.base_.location;
        let mut facts = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<RangeForFacts>()?;
        let range = loop_ref.range.get().must();
        let uses = self.names_.dependent_uses();
        let mut named: Option<Node<'a, Expr>> = None;
        let mut range_var: Option<RefNode<'a, InitDeclarator>> = None;
        let range_type: &'a Type;
        if range.kind == ExprKind::BracedInit {
            let declared = self
                .types_
                .reference(self.auto_placeholder_ref().must(), true)?;
            let Some(var) = self.implicit_variable(2, declared, range, block, location)? else {
                return Ok(());
            };
            facts.set_link_ref_node(|f| &f.range, Some(var));
            range_var = Some(var);
            range_type = var
                .get()
                .declared
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must()
                .element_type()
                .must();
        } else {
            let Some(typed_range) = self.typed_value(Some(range), block)? else {
                return Ok(());
            };
            typed_range.or_flags(kImplicit);
            let inner = WithoutParentheses(range);
            if inner.kind == ExprKind::Id
                && let Some(entity) = typed_range.entity.handle()
                && matches!(entity.kind(), EntityKind::Variable | EntityKind::Parameter)
                && typed_range.flags() & (kImplicitThis | kAnonymousMember) == 0
                && !entity
                    .downcast::<VariableEntity>()
                    .is_some_and(|variable| variable.member.get())
            {
                named = Some(range);
                range_type = typed_range.r#type.get().must();
            } else {
                let declared = self
                    .types_
                    .reference(self.auto_placeholder_ref().must(), true)?;
                let Some(var) = self.implicit_variable(2, declared, range, block, location)? else {
                    return Ok(());
                };
                facts.set_link_ref_node(|f| &f.range, Some(var));
                range_var = Some(var);
                range_type = var
                    .get()
                    .declared
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .element_type()
                    .must();
            }
        }
        let bound = self.names_.dependent_uses() == uses;
        let range_use = RangeUse {
            analyzer: self,
            named,
            range: range_var,
            location,
            dependent: !bound,
        };

        let RangeExpressions {
            condition: condition_node,
            increment: increment_node,
            element,
        } = if self.builtin_list_class(ClassOfRef(range_type)) {
            let index = self.types_.fundamental_ref(FundamentalType::Int).must();
            let mut members = [None; 2];
            for (i, slot) in members.iter_mut().enumerate() {
                let mut member = self
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<MemberExpr>()?;
                member.sub_mut(|m| &m.base_).set(|e| &e.location, location);
                member
                    .sub_mut(|m| &m.base_)
                    .set(|e| &e.kind, ExprKind::Member);
                member.set(|m| &m.op, TokenKind::OP_DOT);
                let stored = range_use.call()?;
                member.set_link_node(|m| &m.base, Some(stored));
                let key = self.builtin_list_key(i as u32)?;
                let name = self.implicit_name(Some(key), location)?;
                member.set_ref(|m| &m.member, Some(name));
                *slot = Some(member.publish_derived().upcast());
            }
            self.indexed_range(
                index,
                block,
                location,
                &mut facts,
                || Ok(members[1]),
                || Ok(members[0]),
            )?
        } else if range_type.kind == TypeKind::Array {
            if !range_type.has_array_bound() {
                return Err(self.error(
                    location,
                    Message::new(c"a range-based for over an array of unknown bound"),
                ));
            }
            let index = self
                .types_
                .fundamental_ref(if range_type.bound <= 0x7fffffff {
                    FundamentalType::Int
                } else {
                    FundamentalType::LongInt
                })
                .must();
            self.indexed_range(
                index,
                block,
                location,
                &mut facts,
                || {
                    Ok(Some(self.implicit_constant(
                        index,
                        range_type.bound,
                        location,
                    )?))
                },
                || Ok(Some(range_use.call()?)),
            )?
        } else {
            let Some(expressions) =
                self.iterator_range(range_type, block, location, &mut facts, &range_use, bound)?
            else {
                return Ok(());
            };
            expressions
        };
        if self.typed_value(Some(condition_node), block)?.is_none()
            || self.typed_value(Some(increment_node), block)?.is_none()
        {
            return Ok(());
        }
        self.convert_to_bool(condition_node)?;
        let Some(typed_element) = self.typed_value(Some(element), block)? else {
            return Ok(());
        };
        typed_element.or_flags(kImplicit);
        let mut s = Specifiers::zeroed();
        self.specifiers(loop_ref.specifiers.view(), block, &mut s, false, false)?;
        if s.r#type.is_none() {
            return Err(self.error(
                location,
                Message::new(c"range-based for declaration without a type"),
            ));
        }
        let mut initializer = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<Initializer>()?;
        initializer.set(|i| &i.location, location);
        initializer.set(|i| &i.kind, InitializerKind::Assign);
        initializer.set_child(|i| &i.expression, Some(element));
        if loop_ref.array_decomposition_by_value
            && typed_element.r#type.get().must().kind == TypeKind::Array
        {
            s.r#type = Some(
                self.types_
                    .qualified(typed_element.r#type.get().must(), s.cv)?,
            );
            initializer.array_copy.set(true);
        }
        let initializer = initializer.publish_ref();
        facts
            .sub_mut(|f| &f.declaration)
            .set_ref(|d| &d.declarator, loop_ref.declarator.get());
        facts
            .sub_mut(|f| &f.declaration)
            .set_ref(|d| &d.initializer, Some(initializer));
        let facts = facts.publish_ref();
        let saved_auto = self.auto_deduced_.get();
        self.auto_deduced_.set(None);
        self.declare_declarator(
            &s,
            RefNode::from_ref(&facts.get().declaration),
            block,
            location,
        )?;
        self.auto_deduced_.set(saved_auto);
        if facts
            .get()
            .declaration
            .declared
            .get()
            .is_none_or(|binding| binding.kind != BindingKind::Variable)
        {
            return Err(self.error(
                location,
                Message::new(c"a for-range-declaration that declares no variable"),
            ));
        }
        self.arena_
            .set_ast_link(loop_, |l| &l.facts, Some(facts.get()));
        Ok(())
    }

    fn iterator_range(
        &self,
        range_type: &'a Type,
        block: ArenaNode<'a, Scope>,
        location: u32,
        facts: &mut crate::compat::node::DraftNode<'a, RangeForFacts>,
        range_use: &RangeUse<'_, 'a>,
        bound: bool,
    ) -> Result<Option<RangeExpressions<'a>>, AnalyzerFailure> {
        let cls = ClassOfRef(range_type);
        if cls.is_some() && !self.require_complete(cls)? {
            return Err(self.error(
                location,
                Message::new(c"a range-based for over an incomplete class"),
            ));
        }
        let begin_name = self.range_for_identifier(0)?;
        let end_name = self.range_for_identifier(1)?;
        if let Some(class) = cls {
            self.implicit_members_for(class.scope.get().must(), Some(begin_name))?;
        }
        let members = if let Some(class) = cls {
            let class_scope = class.scope.get().must();
            self.names_
                .qualified(class_scope, begin_name, LookupFilter::Ordinary)?
                .found()
                || self
                    .names_
                    .qualified(class_scope, end_name, LookupFilter::Ordinary)?
                    .found()
        } else {
            false
        };
        let mut ends: [Option<Node<'a, Expr>>; 2] = [None; 2];
        for (i, slot) in ends.iter_mut().enumerate() {
            let name = if i == 0 { begin_name } else { end_name };
            let mut call_draft = self.arena_.as_discard_arena().alloc_zeroed::<CallExpr>()?;
            call_draft
                .sub_mut(|c| &c.base_)
                .set(|e| &e.location, location);
            call_draft
                .sub_mut(|c| &c.base_)
                .set(|e| &e.kind, ExprKind::Call);
            let call = if members {
                let mut access = self
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<MemberExpr>()?;
                access.sub_mut(|m| &m.base_).set(|e| &e.location, location);
                access
                    .sub_mut(|m| &m.base_)
                    .set(|e| &e.kind, ExprKind::Member);
                access.set(|m| &m.op, TokenKind::OP_DOT);
                let base = range_use.call()?;
                access.set_link_node(|m| &m.base, Some(base));
                let member_name = self.implicit_name(Some(name), location)?;
                access.set_ref(|m| &m.member, Some(member_name));
                call_draft.set_link_node(|c| &c.callee, Some(access.publish_derived().upcast()));
                let call = call_draft.publish_derived().upcast();
                let Some(typed_call) = self.typed_value(Some(call), block)? else {
                    return Ok(None);
                };
                typed_call.or_flags(kImplicit);
                call
            } else {
                let mut callee = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
                callee
                    .sub_mut(|id| &id.base_)
                    .set(|e| &e.location, location);
                callee
                    .sub_mut(|id| &id.base_)
                    .set(|e| &e.kind, ExprKind::Id);
                let callee_name = self.implicit_name(Some(name), location)?;
                callee.set_ref(|id| &id.name, Some(callee_name));
                let mut arguments = self.arena_.alloc_zeroed_draft_slice::<OptChild<Expr>>(1)?;
                let arg = range_use.call()?;
                arguments.set_child(0, Some(arg));
                call_draft.set_link_node(|c| &c.callee, Some(callee.publish_derived().upcast()));
                call_draft.set_opt_child_list_cell(|c| &c.arguments, arguments.publish());
                let call = call_draft.publish_derived();
                self.argument_dependent_call(call, name, bound, block)?;
                call.upcast()
            };
            *slot = Some(call);
        }
        let auto = self.auto_placeholder_ref().must();
        let begin = self
            .implicit_variable(3, auto, ends[0].must(), block, location)?
            .must();
        facts.set_link_ref_node(|f| &f.begin, Some(begin));
        let end = self
            .implicit_variable(4, auto, ends[1].must(), block, location)?
            .must();
        facts.set_link_ref_node(|f| &f.end, Some(end));
        let canonical = |declaration: RefNode<'a, InitDeclarator>| {
            declaration
                .get()
                .declared
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must()
                .canonical_type()
        };
        if !self.cxx17_.get() && !ptr::eq(canonical(begin), canonical(end)) {
            return Err(self.error(
                location,
                Message::new(c"a range's begin and end deduce different types (7.1.6.4p7)"),
            ));
        }
        let mut condition = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<BinaryExpr>()?;
        condition
            .sub_mut(|b| &b.base_)
            .set(|e| &e.location, location);
        condition
            .sub_mut(|b| &b.base_)
            .set(|e| &e.kind, ExprKind::Binary);
        condition.set(|b| &b.op, TokenKind::OP_NE);
        let lhs = self.implicit_use(begin, location, !bound)?;
        condition.set_child(|b| &b.left, Some(lhs));
        let rhs = self.implicit_use(end, location, !bound)?;
        condition.set_child(|b| &b.right, Some(rhs));
        let condition_node: Node<'a, Expr> = condition.publish_derived().upcast();
        facts.set_link_node(|f| &f.condition, Some(condition_node));
        let mut increment = self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>()?;
        increment
            .sub_mut(|u| &u.base_)
            .set(|e| &e.location, location);
        increment
            .sub_mut(|u| &u.base_)
            .set(|e| &e.kind, ExprKind::Unary);
        increment.set(|u| &u.op, TokenKind::OP_INC);
        let step_op = self.implicit_use(begin, location, !bound)?;
        increment.set_child(|u| &u.operand, Some(step_op));
        let increment_node: Node<'a, Expr> = increment.publish_derived().upcast();
        facts.set_link_node(|f| &f.increment, Some(increment_node));
        let mut dereference = self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>()?;
        dereference
            .sub_mut(|u| &u.base_)
            .set(|e| &e.location, location);
        dereference
            .sub_mut(|u| &u.base_)
            .set(|e| &e.kind, ExprKind::Unary);
        dereference.set(|u| &u.op, TokenKind::OP_STAR);
        let deref_op = self.implicit_use(begin, location, !bound)?;
        dereference.set_child(|u| &u.operand, Some(deref_op));
        Ok(Some(RangeExpressions {
            condition: condition_node,
            increment: increment_node,
            element: dereference.publish_derived().upcast(),
        }))
    }

    fn indexed_range(
        &self,
        index: &'a Type,
        block: ArenaNode<'a, Scope>,
        location: u32,
        facts: &mut crate::compat::node::DraftNode<'a, RangeForFacts>,
        limit: impl FnOnce() -> Result<Option<Node<'a, Expr>>, AnalyzerFailure>,
        base: impl FnOnce() -> Result<Option<Node<'a, Expr>>, AnalyzerFailure>,
    ) -> Result<RangeExpressions<'a>, AnalyzerFailure> {
        let zero = self.implicit_constant(index, 0, location)?;
        let begin = self
            .implicit_variable(5, index, zero, block, location)?
            .must();
        facts.set_link_ref_node(|f| &f.begin, Some(begin));
        let mut condition = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<BinaryExpr>()?;
        condition
            .sub_mut(|b| &b.base_)
            .set(|e| &e.location, location);
        condition
            .sub_mut(|b| &b.base_)
            .set(|e| &e.kind, ExprKind::Binary);
        condition.set(|b| &b.op, TokenKind::OP_LT);
        let lhs = self.implicit_use(begin, location, false)?;
        condition.set_child(|b| &b.left, Some(lhs));
        condition.set_child(|b| &b.right, limit()?);
        let condition_node: Node<'a, Expr> = condition.publish_derived().upcast();
        facts.set_link_node(|f| &f.condition, Some(condition_node));
        let mut increment = self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>()?;
        increment
            .sub_mut(|u| &u.base_)
            .set(|e| &e.location, location);
        increment
            .sub_mut(|u| &u.base_)
            .set(|e| &e.kind, ExprKind::Unary);
        increment.set(|u| &u.op, TokenKind::OP_INC);
        let step_op = self.implicit_use(begin, location, false)?;
        increment.set_child(|u| &u.operand, Some(step_op));
        let increment_node: Node<'a, Expr> = increment.publish_derived().upcast();
        facts.set_link_node(|f| &f.increment, Some(increment_node));
        let mut subscript = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<SubscriptExpr>()?;
        subscript
            .sub_mut(|s| &s.base_)
            .set(|e| &e.location, location);
        subscript
            .sub_mut(|s| &s.base_)
            .set(|e| &e.kind, ExprKind::Subscript);
        subscript.set_child(|s| &s.base, base()?);
        let idx = self.implicit_use(begin, location, false)?;
        subscript.set_child(|s| &s.index, Some(idx));
        Ok(RangeExpressions {
            condition: condition_node,
            increment: increment_node,
            element: subscript.publish_derived().upcast(),
        })
    }
}
