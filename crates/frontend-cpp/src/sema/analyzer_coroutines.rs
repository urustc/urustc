//! Translation of dev/src/sema/analyzer_coroutines.cpp.
#![forbid(unsafe_code)]
use super::analysis_records_h::{Candidate, Resolution};
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_h::{
    CallExpr, CompoundStmt, CoroutineExpr, Expr, ExprKind, IdExpr, Initializer, InitializerKind,
    MemberExpr, UnaryExpr, kOrdinaryReturn,
};
use super::conversions_h::{ClassOfRef, IsVoid};
use super::coroutine_records_h::{CoroutineAwait, CoroutineFacts, CoroutineParameterCopy};
use super::declaration_records_h::ConstructionKind;
use super::entity_records_h::{ClassEntity, Entity, EntityKind, NamespaceEntity, VariableEntity};
use super::expression_facts_h::{ExprFacts, ValueCategory, kImplicit};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::lookup_h::{LookupFilter, LookupResult};
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{RefQualifier, Type, TypeKind};
use super::small_list_h::SmallList;
use super::template_records_h::TypeList;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, DraftView, Node, OptChild, RefNode};
use crate::compat::reentrant::Slot;
use crate::compat::{BadAlloc, CppDefault};
use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::ptr;

#[derive(Clone, Copy)]
struct ParameterCopyEntry<'a> {
    parameter: GraphRef<'a, Entity>,
    constructor: Option<&'a FunctionEntity>,
    initializer: RefNode<'a, Initializer>,
}

impl CppDefault for ParameterCopyEntry<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

struct SwapVec<'s, T: Copy> {
    slot: &'s Slot<Vec<T>>,
    vec: Vec<T>,
}

impl<'s, T: Copy> SwapVec<'s, T> {
    fn take(slot: &'s Slot<Vec<T>>) -> Self {
        let mut vec = Vec::new();
        slot.swap(&mut vec);
        Self { slot, vec }
    }
}

impl<T: Copy> Drop for SwapVec<'_, T> {
    fn drop(&mut self) {
        self.slot.swap(&mut self.vec);
    }
}

struct ArgBuf<'a> {
    inline: [Option<Node<'a, Expr>>; 4],
    len: usize,
    heap: Vec<Option<Node<'a, Expr>>>,
}

impl<'a> ArgBuf<'a> {
    fn new() -> Self {
        Self {
            inline: [None; 4],
            len: 0,
            heap: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn push(&mut self, value: Option<Node<'a, Expr>>) -> Result<(), BadAlloc> {
        if self.heap.is_empty() && self.len < 4 {
            self.inline[self.len] = value;
            self.len += 1;
            return Ok(());
        }
        if self.heap.is_empty() {
            crate::compat::vector::reserve(&mut self.heap, 8)?;
            for item in self.inline {
                crate::compat::vector::push(&mut self.heap, item)?;
            }
        }
        crate::compat::vector::push(&mut self.heap, value)?;
        self.len += 1;
        Ok(())
    }

    fn as_slice(&self) -> &[Option<Node<'a, Expr>>] {
        if !self.heap.is_empty() {
            &self.heap
        } else {
            &self.inline[..self.len]
        }
    }
}

impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    pub(super) fn check_coroutine_definition(
        &self,
        function: &'a FunctionEntity,
        body: Node<'a, CompoundStmt>,
    ) -> Result<(), AnalyzerFailure> {
        let body = body.get();
        let location = body.base_.location;
        if function.constructor.get() || function.destructor.get() {
            return Err(self.error(
                location,
                Message::new(c"a constructor or destructor cannot be a coroutine"),
            ));
        }
        if function.is_constexpr.get() || function.is_consteval().get() {
            return Err(self.error(
                location,
                Message::new(c"a constexpr or consteval function cannot be a coroutine"),
            ));
        }
        let signature = function.base.r#type.get().must().canonical_type();
        if signature.variadic {
            return Err(self.error(
                location,
                Message::new(c"a coroutine cannot have a variable parameter list"),
            ));
        }
        if self.holds_auto(signature.element_type())
            || self
                .deducing_call_
                .get()
                .is_some_and(|deducing| ptr::eq(deducing, function))
        {
            return Err(self.error(
                location,
                Message::new(c"a coroutine must declare its return type"),
            ));
        }
        if function
            .base
            .owner
            .get()
            .is_some_and(|owner| self.graph_.global_ref().is_some_and(|g| ptr::eq(owner, g)))
            && function
                .base
                .name
                .borrow()
                .is_some_and(|name| name.spelling_bytes() == b"main")
        {
            return Err(self.error(location, Message::new(c"main cannot be a coroutine")));
        }
        if body.base_.function_body_syntax.get() & kOrdinaryReturn != 0 {
            return Err(self.error(
                location,
                Message::new(c"a coroutine cannot contain an ordinary return statement"),
            ));
        }
        Ok(())
    }

    fn coroutine_library_template(
        &self,
        name: &CStr,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let space = self.names_.qualified(
            self.graph_.global_ref().must(),
            self.std_key_.get().must(),
            LookupFilter::Namespace,
        )?;
        let found = if !space.ambiguous
            && let Some(binding) = space.binding
            && binding.entity.get().must().kind() == EntityKind::Namespace
        {
            let key = self.special_key_ref(name)?;
            let ns_scope = binding
                .as_ref()
                .entity
                .get_as::<NamespaceEntity>()
                .must()
                .scope
                .get()
                .must();
            self.names_
                .qualified(ns_scope, key, LookupFilter::Elaborated)?
        } else {
            LookupResult::default()
        };
        let pattern = if !found.ambiguous
            && let Some(binding) = found.binding
        {
            Self::class_template_node(binding.get_same_link(|b| &b.entity))
        } else {
            None
        };
        if pattern.is_none() {
            self.substitution_error(
                location,
                Message::new(
                    c"a coroutine requires std::coroutine_traits and std::coroutine_handle from <coroutine>",
                ),
                false,
            )?;
        }
        Ok(pattern)
    }

    fn coroutine_promise_type(
        &self,
        function: &'a FunctionEntity,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let Some(traits) = self.coroutine_library_template(c"coroutine_traits", location)? else {
            return Ok(None);
        };
        let signature = function.base.r#type.get().must().canonical_type();
        let mut arguments = TypeList::new();
        arguments.push(signature.element_type())?;
        if function.member.get() && !function.is_static.get() {
            let object = self.types_.qualified(
                function
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
                signature.function_cv,
            )?;
            let reference = self
                .types_
                .reference(object, signature.r#ref == RefQualifier::RValue)?;
            arguments.push(Some(reference))?;
        }
        for &param in signature.param_list() {
            arguments.push(Some(param))?;
        }
        let current = self
            .class_specialization_node(traits, &arguments, location, true)?
            .map(ArenaNode::as_ref);
        if current.is_none() || !self.require_complete(current)? {
            return Ok(None);
        }
        let current = current.must();
        let key = self.special_key_ref(c"promise_type")?;
        let found =
            self.names_
                .qualified(current.scope.get().must(), key, LookupFilter::Ordinary)?;
        let binding = (!found.ambiguous).then_some(found.binding).flatten();
        let is_type = binding.is_some_and(|binding| {
            binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias
        });
        let promise = if is_type {
            binding.must().as_ref().r#type.get()
        } else {
            None
        };
        let Some(promise_ty) = promise.filter(|ty| ClassOfRef(ty).is_some()) else {
            self.substitution_error(
                location,
                Message::new(c"std::coroutine_traits does not provide a class promise_type"),
                false,
            )?;
            return Ok(None);
        };
        self.check_access(
            Some(binding.must().as_ref()),
            Some(current),
            None,
            Some(scope.as_ref()),
            location,
        )?;
        Ok(if self.require_complete(ClassOfRef(promise_ty))? {
            Some(promise_ty)
        } else {
            None
        })
    }

    pub(super) fn coroutine_variable_use(
        &self,
        variable: GraphRef<'a, Entity>,
        category: ValueCategory,
        location: u32,
        mut ty: Option<&'a Type>,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let mut expr = self.arena_.as_discard_arena().alloc_zeroed::<IdExpr>()?;
        expr.sub_mut(|id| &id.base_).set(|e| &e.kind, ExprKind::Id);
        expr.sub_mut(|id| &id.base_).set(|e| &e.location, location);
        let name = self.implicit_name(variable.get().name.borrow(), location)?;
        expr.set_ref(|id| &id.name, Some(name));
        let expr = expr.publish_derived().upcast();
        if ty.is_none() {
            let declared = variable.get().r#type.get().must();
            let mut resolved = if declared.is_reference() {
                declared.element_type().must()
            } else {
                declared
            };
            if variable.kind() == EntityKind::Parameter
                && (declared.kind == TypeKind::Array || declared.kind == TypeKind::Function)
            {
                resolved = self.types_.adjusted_parameter(resolved)?;
            }
            ty = Some(resolved);
        }
        let facts = self.new_facts_node(expr, ty, category)?;
        facts.as_ref().set_flags(kImplicit);
        facts.set_link_graph(|f| &f.entity, Some(variable));
        Ok(expr)
    }

    fn coroutine_parameter_copies(
        &self,
        coroutine: ArenaNode<'a, CoroutineFacts>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut copies = SmallList::<ParameterCopyEntry<'a>, 4>::new();
        let mut next = scope.as_ref().bindings.get();
        while let Some(binding) = next {
            if binding.kind == BindingKind::Parameter
                && ClassOfRef(binding.r#type.get().must()).is_some()
            {
                let param_ty = binding.r#type.get().must();
                let entity = binding.entity.handle().must();
                let source = self.coroutine_variable_use(
                    entity,
                    ValueCategory::XValue,
                    location,
                    Some(param_ty.unqualified_type()),
                )?;
                let mut initializer = self
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<Initializer>()?;
                initializer.set(|i| &i.kind, InitializerKind::Parenthesized);
                initializer.set(|i| &i.location, location);
                let mut args = self.arena_.alloc_zeroed_draft_slice::<OptChild<Expr>>(1)?;
                args.set_child(0, Some(source));
                initializer.set_opt_child_list(|i| &i.arguments, args.publish());
                let initializer = initializer.publish_ref();
                let constructor = self.initialize_object_view(
                    param_ty,
                    DraftView::from_ref(initializer.get()),
                    scope,
                    location,
                )?;
                self.check_destruction(param_ty, scope.as_ref(), location)?;
                if self.failed() {
                    return Ok(false);
                }
                copies.push(ParameterCopyEntry {
                    parameter: entity,
                    constructor: constructor.map(ArenaNode::as_ref),
                    initializer,
                })?;
            }
            next = binding.next.get();
        }
        if !copies.is_empty() {
            let items = copies.as_slice();
            let slice = self.arena_.alloc_draft_slice_with(items.len(), |i| {
                let entry = items[i];
                let mut dst = DraftVal::<'a, CoroutineParameterCopy>::zeroed();
                dst.set_value_link_graph(|c| &c.parameter, Some(entry.parameter));
                dst.set_value_link_ref(|c| &c.constructor, entry.constructor);
                dst.set_ref(|c| &c.initializer, Some(entry.initializer));
                dst
            })?;
            coroutine.set_packed_cell_slice(|c| &c.parameter_copies, slice.publish_cell_slice());
        }
        Ok(true)
    }

    fn coroutine_promise_initializer(
        &self,
        function: &'a FunctionEntity,
        promise: ArenaNode<'a, VariableEntity>,
        coroutine: ArenaNode<'a, CoroutineFacts>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut operands = ArgBuf::new();
        if function.member.get() && !function.is_static.get() {
            let object = self.types_.qualified(
                function
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
                function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .function_cv,
            )?;
            let reference = self.types_.reference(object, false)?;
            let key = self.special_key_ref(c"<coroutine-object>")?;
            let object_var = self.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                Some(key),
                Some(scope),
                Some(reference),
            )?;
            coroutine.set_link(|c| &c.object, Some(object_var));
            let operand = self.coroutine_variable_use(
                object_var.as_graph_ref().upcast(),
                ValueCategory::LValue,
                location,
                None,
            )?;
            operands.push(Some(operand))?;
        }
        let mut binding = scope.as_ref().bindings.get();
        while let Some(current) = binding {
            if current.kind == BindingKind::Parameter {
                let operand = self.coroutine_variable_use(
                    current.entity.handle().must(),
                    ValueCategory::LValue,
                    location,
                    None,
                )?;
                operands.push(Some(operand))?;
            }
            binding = current.next.get();
        }
        let promise_ref = promise.as_ref();
        let promise_ty = promise_ref.base.r#type.get().must();
        let cls_handle = promise_ty
            .unqualified_type()
            .entity
            .handle()
            .and_then(GraphRef::downcast::<ClassEntity>)
            .must();
        let cls = cls_handle.get();
        if !self.check_abstract_object(Some(promise_ty), location)? {
            return Ok(false);
        }
        self.check_destruction(promise_ty, scope.as_ref(), location)?;
        if !operands.is_empty() {
            let mut set = SwapVec::take(&self.overload_set_);
            set.vec.clear();
            self.constructor_candidates(
                Some(cls),
                operands.as_slice(),
                ConstructionKind::Direct,
                &mut set.vec,
            )?;
            let mut chosen = Candidate::zeroed();
            let result = self.resolve_nodes(
                operands.as_slice(),
                &set.vec,
                None,
                &mut chosen,
                Some(cls),
                false,
            )?;
            drop(set);
            if result == Resolution::Ambiguous {
                self.substitution_error(
                    location,
                    Message::new(c"ambiguous coroutine promise constructor"),
                    false,
                )?;
                return Ok(false);
            }
            if result == Resolution::Selected {
                self.expression_scope_.set(Some(scope));
                let ctor = self.select_constructor(
                    Some(cls),
                    operands.as_slice(),
                    ConstructionKind::Direct,
                    location,
                    None,
                    Some(&chosen),
                )?;
                promise.set_link(|p| &p.constructor, ctor);
                if promise_ref.constructor.is_null() || self.failed() {
                    return Ok(false);
                }
                let mut initializer = self
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<Initializer>()?;
                initializer.set(|i| &i.kind, InitializerKind::Parenthesized);
                initializer.set(|i| &i.location, location);
                let items = operands.as_slice();
                let args = self.arena_.alloc_draft_slice_with(items.len(), |i| {
                    let mut dst = DraftVal::<'a, OptChild<Expr>>::zeroed();
                    dst.set_child(|c| c, items[i]);
                    dst
                })?;
                initializer.set_opt_child_list(|i| &i.arguments, args.publish());
                let initializer = initializer.publish_ref();
                coroutine.set_link_ref_node(|c| &c.promise_initializer, Some(initializer));
                return Ok(true);
            }
        }
        // Try the default only after the original no-viable outcome.
        self.expression_scope_.set(Some(scope));
        let ctor = self.select_constructor(
            Some(cls),
            &[],
            ConstructionKind::Direct,
            location,
            None,
            None,
        )?;
        promise.set_link(|p| &p.constructor, ctor);
        Ok(!promise_ref.constructor.is_null() && !self.failed())
    }

    fn coroutine_member_call(
        &self,
        object: Node<'a, Expr>,
        name: &'a Identifier,
        argument: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        move_argument: Option<&'a ExprFacts>,
    ) -> Result<Option<Node<'a, Expr>>, AnalyzerFailure> {
        let mut member = self
            .arena_
            .as_discard_arena()
            .alloc_zeroed::<MemberExpr>()?;
        member
            .sub_mut(|m| &m.base_)
            .set(|e| &e.kind, ExprKind::Member);
        member.sub_mut(|m| &m.base_).set(|e| &e.location, location);
        member.set(|m| &m.op, TokenKind::OP_DOT);
        member.set_link_node(|m| &m.base, Some(object));
        let member_name = self.implicit_name(Some(name), location)?;
        member.set_ref(|m| &m.member, Some(member_name));
        let mut call = self.arena_.as_discard_arena().alloc_zeroed::<CallExpr>()?;
        call.sub_mut(|c| &c.base_).set(|e| &e.kind, ExprKind::Call);
        call.sub_mut(|c| &c.base_).set(|e| &e.location, location);
        call.set_link_node(|c| &c.callee, Some(member.publish_derived().upcast()));
        if let Some(argument) = argument {
            let mut args = self.arena_.alloc_zeroed_draft_slice::<OptChild<Expr>>(1)?;
            args.set_child(0, Some(argument));
            call.set_opt_child_list_cell(|c| &c.arguments, args.publish());
        }
        let call = call.publish_derived();
        let Some(facts) = self.call(call, scope, move_argument)? else {
            return Ok(None);
        };
        facts.or_flags(kImplicit);
        Ok(Some(call.upcast()))
    }

    fn coroutine_await(
        &self,
        mut source: Option<Node<'a, Expr>>,
        coroutine: &'a CoroutineFacts,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        explicit_await: bool,
    ) -> Result<Option<ArenaNode<'a, CoroutineAwait>>, AnalyzerFailure> {
        let Some(mut source_node) = source else {
            return Ok(None);
        };
        let promise_handle = coroutine.promise.handle().must();
        if explicit_await {
            let transform = self.special_key_ref(c"await_transform")?;
            let promise = ClassOfRef(promise_handle.get().base.r#type.get().must()).must();
            if self
                .names_
                .qualified(
                    promise.scope.get().must(),
                    transform,
                    LookupFilter::Ordinary,
                )?
                .found()
            {
                let object = self.coroutine_variable_use(
                    promise_handle.upcast(),
                    ValueCategory::LValue,
                    location,
                    None,
                )?;
                let Some(transformed) = self.coroutine_member_call(
                    object,
                    transform,
                    Some(source_node),
                    scope,
                    location,
                    None,
                )?
                else {
                    return Ok(None);
                };
                source_node = transformed;
            }
        }
        source = Some(source_node);
        let Some(mut operand) = self.typed_value(source, scope)? else {
            return Ok(None);
        };
        operand.or_flags(kImplicit);
        let operand_ty = operand.r#type.get().must();
        if ClassOfRef(operand_ty).is_some() || operand_ty.kind == TypeKind::Enum {
            let mut operation = self.arena_.as_discard_arena().alloc_zeroed::<UnaryExpr>()?;
            operation
                .sub_mut(|u| &u.base_)
                .set(|e| &e.kind, ExprKind::Unary);
            operation
                .sub_mut(|u| &u.base_)
                .set(|e| &e.location, location);
            operation.set(|u| &u.op, TokenKind::KW_CO_AWAIT);
            operation.set_child(|u| &u.operand, Some(source_node));
            let operation = operation.publish_derived();
            if let Some(selected) = self.unary_operator(operation, false, scope)? {
                selected.or_flags(kImplicit);
                source_node = operation.upcast();
                operand = selected;
            } else if self.failed() {
                return Ok(None);
            }
        }
        let mut ty = operand.r#type.get().must();
        if ClassOfRef(ty).is_none() {
            self.substitution_error(
                location,
                Message::new(c"an awaiter must have a class type"),
                false,
            )?;
            return Ok(None);
        }
        if operand.category() == ValueCategory::PRValue {
            self.check_temporary_destruction(Some(operand), location)?;
        } else {
            ty = self
                .types_
                .reference(ty, operand.category() == ValueCategory::XValue)?;
        }
        let key = self.special_key_ref(c"<awaiter>")?;
        let awaiter = self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            Some(key),
            Some(scope),
            Some(ty),
        )?;
        let invoke = |name: &CStr, argument: Option<Node<'a, Expr>>| {
            let key = self.special_key_ref(name)?;
            let object = self.coroutine_variable_use(
                awaiter.as_graph_ref().upcast(),
                ValueCategory::LValue,
                location,
                None,
            )?;
            self.coroutine_member_call(object, key, argument, scope, location, None)
        };
        let Some(ready) = invoke(c"await_ready", None)? else {
            return Ok(None);
        };
        self.convert_to_bool(ready)?;
        let promise = self.coroutine_variable_use(
            promise_handle.upcast(),
            ValueCategory::LValue,
            location,
            None,
        )?;
        let from_promise = self.special_key_ref(c"from_promise")?;
        let handle_entity = coroutine.handle.handle().must();
        let handle = self.coroutine_variable_use(
            handle_entity.upcast(),
            ValueCategory::LValue,
            location,
            None,
        )?;
        let Some(handle_argument) =
            self.coroutine_member_call(handle, from_promise, Some(promise), scope, location, None)?
        else {
            return Ok(None);
        };
        let Some(suspend) = invoke(c"await_suspend", Some(handle_argument))? else {
            return Ok(None);
        };
        let suspend_facts = suspend.get().facts.get().must();
        let result = suspend_facts.r#type.get().must();
        let cls = ClassOfRef(result);
        let handle_pattern = ClassOfRef(handle_entity.get().base.r#type.get().must())
            .must()
            .templ
            .get()
            .must()
            .pattern
            .get();
        let transfer = cls
            .and_then(|c| c.templ.get())
            .and_then(|t| t.pattern.get())
            .is_some_and(|p| handle_pattern.is_some_and(|hp| ptr::eq(p, hp)));
        let boolean = ptr::eq(
            result.unqualified_type(),
            self.types_.fundamental_ref(FundamentalType::Bool).must(),
        );
        if suspend_facts.category() != ValueCategory::PRValue
            || (!IsVoid(result) && !boolean && !transfer)
        {
            self.substitution_error(
                location,
                Message::new(
                    c"await_suspend must return void, bool, or a coroutine_handle by value",
                ),
                false,
            )?;
            return Ok(None);
        }
        let Some(resume) = invoke(c"await_resume", None)? else {
            return Ok(None);
        };
        let mut transfer_call = None;
        if transfer {
            let throwing = self.potentially_throwing_.get();
            let address = self.special_key_ref(c"address")?;
            transfer_call =
                self.coroutine_member_call(suspend, address, None, scope, location, None)?;
            self.potentially_throwing_.set(throwing);
            if transfer_call.is_none() {
                return Ok(None);
            }
        }
        let facts = CoroutineAwait::alloc_in(
            self.arena_,
            Some(source_node),
            Some(awaiter.as_ref()),
            Some(ready),
            Some(suspend),
            Some(resume),
            transfer_call,
        )?;
        Ok(Some(facts))
    }

    #[inline(never)]
    pub(super) fn analyze_coroutine(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, CoroutineFacts>>, AnalyzerFailure> {
        let Some(promise) = self.coroutine_promise_type(function.as_ref(), scope, location)? else {
            return Ok(None);
        };
        let Some(handle_template) =
            self.coroutine_library_template(c"coroutine_handle", location)?
        else {
            return Ok(None);
        };
        let mut handle_arguments = TypeList::new();
        handle_arguments.push(Some(promise))?;
        let Some(handle) =
            self.class_specialization_node(handle_template, &handle_arguments, location, true)?
        else {
            return Ok(None);
        };
        let facts = self.arena_.alloc_zeroed_node::<CoroutineFacts>()?;
        let key = self.special_key_ref(c"<promise>")?;
        let object = self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            Some(key),
            Some(scope),
            Some(promise),
        )?;
        facts.set_link(|f| &f.promise, Some(object));
        if !self.coroutine_parameter_copies(facts, scope, location)?
            || !self.coroutine_promise_initializer(
                function.as_ref(),
                object,
                facts,
                scope,
                location,
            )?
        {
            return Ok(None);
        }
        let key = self.special_key_ref(c"<coroutine-handle>")?;
        let handle_var = self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            Some(key),
            Some(scope),
            handle.as_ref().base.r#type.get(),
        )?;
        facts.set_link(|f| &f.handle, Some(handle_var));
        let invoke = move |name: &'a Identifier| {
            let promise_obj = self.coroutine_variable_use(
                object.as_graph_ref().upcast(),
                ValueCategory::LValue,
                location,
                None,
            )?;
            self.coroutine_member_call(promise_obj, name, None, scope, location, None)
        };
        let return_void = self.special_key_ref(c"return_void")?;
        let promise_scope = ClassOfRef(promise).must().scope.get().must();
        if self
            .names_
            .qualified(promise_scope, return_void, LookupFilter::Ordinary)?
            .found()
        {
            let return_value = self.special_key_ref(c"return_value")?;
            if self
                .names_
                .qualified(promise_scope, return_value, LookupFilter::Ordinary)?
                .found()
            {
                self.substitution_error(
                    location,
                    Message::new(c"a coroutine promise declares both return_void and return_value"),
                    false,
                )?;
                return Ok(None);
            }
            let Some(rv_call) = invoke(return_void)? else {
                return Ok(None);
            };
            facts.set_link_node(|f| &f.return_void, Some(rv_call));
            if !IsVoid(rv_call.get().facts.get().must().r#type.get().must()) {
                self.substitution_error(
                    location,
                    Message::new(c"coroutine return_void must return void"),
                    false,
                )?;
                return Ok(None);
            }
        }
        let check_result = |value: Node<'a, Expr>| {
            self.return_statement(Some(value), location, scope)?;
            Ok::<bool, AnalyzerFailure>(!self.failed())
        };
        let Some(result) = invoke(self.special_key_ref(c"get_return_object")?)? else {
            return Ok(None);
        };
        if !check_result(result)? {
            return Ok(None);
        }
        facts.set_link_node(|f| &f.return_object, Some(result));
        let failure = self.special_key_ref(c"get_return_object_on_allocation_failure")?;
        let found_failure =
            self.names_
                .qualified(promise_scope, failure, LookupFilter::Ordinary)?;
        if found_failure.found() || found_failure.ambiguous {
            let Some(call) = invoke(failure)? else {
                return Ok(None);
            };
            let callee = call.get().facts.get().must().entity.handle();
            if callee.is_none_or(|entity| {
                entity
                    .downcast::<FunctionEntity>()
                    .is_none_or(|f| !f.get().is_static.get())
            }) {
                self.substitution_error(
                    location,
                    Message::new(c"a coroutine allocation failure operation must be static"),
                    false,
                )?;
                return Ok(None);
            }
            if !check_result(call)? {
                return Ok(None);
            }
            facts.set_link_node(|f| &f.return_on_allocation_failure, Some(call));
        }
        if !self.coroutine_allocation(facts, Some(scope), location)? {
            return Ok(None);
        }
        let unhandled = if self.exceptions_.get() {
            invoke(self.special_key_ref(c"unhandled_exception")?)?
        } else {
            None
        };
        facts.set_link_node(|f| &f.unhandled_exception, unhandled);
        if self.exceptions_.get() && unhandled.is_none() {
            return Ok(None);
        }
        let initial = invoke(self.special_key_ref(c"initial_suspend")?)?;
        let Some(initial_await) =
            self.coroutine_await(initial, facts.as_ref(), scope, location, false)?
        else {
            return Ok(None);
        };
        facts.set_link(|f| &f.initial, Some(initial_await));
        let throwing = self.potentially_throwing_.get();
        let final_suspend = invoke(self.special_key_ref(c"final_suspend")?)?;
        let Some(final_await) =
            self.coroutine_await(final_suspend, facts.as_ref(), scope, location, false)?
        else {
            return Ok(None);
        };
        facts.set_link(|f| &f.r#final, Some(final_await));
        if self.potentially_throwing_.get() != throwing {
            self.substitution_error(
                location,
                Message::new(c"a coroutine's final suspend expression must be non-throwing"),
                false,
            )?;
            return Ok(None);
        }
        facts
            .as_ref()
            .resume_transfer
            .set(!final_await.as_ref().transfer.is_null());
        self.graph_
            .set_coroutine(ptr::from_ref(function.as_ref()), facts)?;
        Ok(Some(facts))
    }

    #[inline(never)]
    pub(super) fn coroutine_operation(
        &self,
        expr: Node<'a, CoroutineExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        if !self.cxx20_.get() {
            self.substitution_error(
                location,
                Message::new(c"a coroutine operation requires C++20"),
                false,
            )?;
            return Ok(None);
        }
        let Some((coroutine_node, static_local_initializer)) = self
            .with_body_ref(|body| {
                let coroutine = body.coroutine?;
                (body.function.is_some()
                    && self.unevaluated_.get() == 0
                    && body.default_argument_parent.is_none())
                .then_some((coroutine, body.static_local_initializer))
            })
            .flatten()
        else {
            self.substitution_error(
                location,
                Message::new(
                    c"a coroutine operation outside a potentially evaluated coroutine body",
                ),
                false,
            )?;
            return Ok(None);
        };
        let coroutine = coroutine_node.as_ref();
        if expr_ref.operation != TokenKind::KW_CO_RETURN {
            if static_local_initializer {
                self.substitution_error(
                    location,
                    Message::new(
                        c"a coroutine cannot suspend in a static or thread-local initializer",
                    ),
                    false,
                )?;
                return Ok(None);
            }
            let mut parent = scope.map(ArenaNode::as_ref);
            while let Some(current) = parent
                && current.kind != ScopeKind::Function
            {
                if Scope::exception_handler(current) {
                    self.substitution_error(
                        location,
                        Message::new(c"a coroutine cannot suspend in an exception handler"),
                        false,
                    )?;
                    return Ok(None);
                }
                parent = current.parent.get();
            }
        }
        let scope = scope.must();
        let promise_handle = coroutine.promise.handle().must();
        let promise_call = |name: &CStr,
                            argument: Option<Node<'a, Expr>>,
                            move_argument: Option<&'a ExprFacts>| {
            let key = self.special_key_ref(name)?;
            let object = self.coroutine_variable_use(
                promise_handle.upcast(),
                ValueCategory::LValue,
                location,
                None,
            )?;
            self.coroutine_member_call(object, key, argument, scope, location, move_argument)
        };
        if expr_ref.operation == TokenKind::KW_CO_RETURN {
            let mut argument = expr_ref.operand.get();
            let mut move_argument = None;
            if let Some(arg) = argument
                && arg.kind != ExprKind::BracedInit
            {
                let Some(operand) = self.typed_value(Some(arg), scope)? else {
                    return Ok(None);
                };
                operand.or_flags(kImplicit);
                if IsVoid(operand.r#type.get().must()) {
                    argument = None;
                } else if self.names_automatic_object(arg) {
                    move_argument = Some(operand);
                }
            }
            let call = if argument.is_some() {
                promise_call(c"return_value", argument, move_argument)?
            } else {
                coroutine.return_void.node()
            };
            let Some(call) = call else {
                if !self.failed() {
                    self.substitution_error(
                        location,
                        Message::new(c"co_return requires a promise return operation"),
                        false,
                    )?;
                }
                return Ok(None);
            };
            let ty = call.get().facts.get().must().r#type.get().must();
            if !IsVoid(ty) {
                self.substitution_error(
                    location,
                    Message::new(c"a coroutine promise's return operation must return void"),
                    false,
                )?;
                return Ok(None);
            }
            let facts = self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue)?;
            facts.set_tagged_node(|f| &f.data, Some(call));
            return Ok(Some(facts.as_ref()));
        }
        let await_ = expr_ref.operation == TokenKind::KW_CO_AWAIT;
        let source = if await_ {
            expr_ref.operand.get()
        } else {
            promise_call(c"yield_value", expr_ref.operand.get(), None)?
        };
        let Some(await_facts) = self.coroutine_await(source, coroutine, scope, location, await_)?
        else {
            return Ok(None);
        };
        let resume = await_facts
            .as_ref()
            .resume
            .get()
            .must()
            .get()
            .facts
            .get()
            .must();
        let result = self.new_facts_node(expr.upcast(), resume.r#type.get(), resume.category())?;
        result.set_tagged_p4(|f| &f.data, Some(await_facts.as_ref()));
        let transfer = !await_facts.as_ref().transfer.is_null();
        coroutine
            .resume_transfer
            .set(coroutine.resume_transfer.get() | transfer);
        Ok(Some(result.as_ref()))
    }
}

// Allocate and release a coroutine frame before its facts are published. All
// inputs to nested analyzer demands come from this same live analysis.
pub(super) mod allocation_owner {
    use super::super::analysis_records_h::{Candidate, Resolution};
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
    use super::super::ast_h::Expr;
    use super::super::coroutine_records_h::CoroutineFacts;
    use super::super::entity_records_h::{ClassEntity, Entity, EntityKind, NamespaceEntity};
    use super::super::expression_facts_h::ValueCategory;
    use super::super::function_records_h::FunctionEntity;
    use super::super::fundamental_type_h::FundamentalType;
    use super::super::identifier_table_h::Identifier;
    use super::super::lookup_h::{LookupFilter, LookupResult};
    use super::super::semantic_graph_h::{Binding, BindingKind, FunctionList, Scope};
    use super::super::semantic_types_h::Type;
    use super::super::token_kind_h::TokenKind;
    use super::{ArgBuf, SwapVec};
    use crate::compat::node::Must as _;
    use crate::compat::node::{DraftVal, Node, OptChild};
    use crate::compat::{BadAlloc, arena_h::ArenaNode, derived::GraphRef};
    use std::ffi::CStr;
    use std::marker::PhantomData;
    use std::ptr;

    type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

    pub(in super::super) struct Frame<'call, 'arena, 'id> {
        analyzer: &'call Analyzer<'arena>,
        record: ArenaNode<'arena, CoroutineFacts>,
        scope: Option<ArenaNode<'arena, Scope>>,
        brand: Brand<'id>,
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Key<'arena, 'id>(&'arena Identifier, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Site<'arena, 'id>(&'arena Scope, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Class<'arena, 'id>(&'arena ClassEntity, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Variable<'arena, 'id>(GraphRef<'arena, Entity>, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Function<'arena, 'id>(
        ArenaNode<'arena, FunctionEntity>,
        Brand<'id>,
    );
    #[derive(Clone, Copy)]
    pub(in super::super) struct Parameter<'arena, 'id>(&'arena Binding, Brand<'id>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct FunctionRow<'arena, 'id>(
        ArenaNode<'arena, FunctionList>,
        Brand<'id>,
    );

    #[derive(Default)]
    pub(in super::super) struct Lookup<'arena, 'id> {
        result: LookupResult<'arena>,
        life: PhantomData<&'arena Binding>,
        brand: Brand<'id>,
    }
    impl<'arena, 'id> Lookup<'arena, 'id> {
        fn new(result: LookupResult<'arena>) -> Self {
            Self {
                result,
                life: PhantomData,
                brand: PhantomData,
            }
        }
        pub(in super::super) fn found(&self) -> bool {
            self.result.found()
        }
        pub(in super::super) fn ambiguous(&self) -> bool {
            self.result.ambiguous
        }
        fn binding(&self) -> Option<&'arena Binding> {
            self.result.binding.map(ArenaNode::as_ref)
        }
        pub(in super::super) fn kind(&self) -> BindingKind {
            self.binding().must().kind
        }
        pub(in super::super) fn namespace_scope(&self) -> Option<Site<'arena, 'id>> {
            let binding = self.binding().must();
            let entity = binding.entity.get().must();
            if entity.kind() != EntityKind::Namespace {
                return None;
            }
            binding
                .entity
                .get_as::<NamespaceEntity>()
                .must()
                .scope
                .get()
                .map(|scope| Site(scope, PhantomData))
        }
        pub(in super::super) fn variable(&self) -> Option<Variable<'arena, 'id>> {
            let binding = self.binding().must();
            let entity = binding.entity.handle().must();
            (entity.kind() == EntityKind::Variable).then_some(Variable(entity, PhantomData))
        }
        pub(in super::super) fn functions(&self) -> Option<FunctionRow<'arena, 'id>> {
            self.result
                .functions
                .map(|row| FunctionRow(row, PhantomData))
        }
    }
    impl<'arena, 'id> Class<'arena, 'id> {
        pub(in super::super) fn scope(self) -> Site<'arena, 'id> {
            let scope = self.0.scope.get().must();
            Site(scope, PhantomData)
        }
    }
    impl<'arena, 'id> Parameter<'arena, 'id> {
        pub(in super::super) fn next(self) -> Option<Self> {
            self.0.next.get().map(|b| Self(b, PhantomData))
        }
        pub(in super::super) fn variable(self) -> Option<Variable<'arena, 'id>> {
            if self.0.kind != BindingKind::Parameter {
                return None;
            }
            let entity = self.0.entity.handle().must();
            Some(Variable(entity, PhantomData))
        }
    }
    impl<'arena, 'id> FunctionRow<'arena, 'id> {
        pub(in super::super) fn function(self) -> Function<'arena, 'id> {
            let function = self
                .0
                .get_same_link(|n| &n.binding)
                .must()
                .get_same_link(|b| &b.entity)
                .and_then(ArenaNode::downcast::<FunctionEntity>)
                .must();
            Function(function, PhantomData)
        }
        pub(in super::super) fn next(self) -> Option<Self> {
            self.0
                .get_same_link(|n| &n.next)
                .map(|e| Self(e, PhantomData))
        }
    }
    impl<'arena, 'id> Function<'arena, 'id> {
        pub(in super::super) fn record(self) -> &'arena FunctionEntity {
            self.0.as_ref()
        }
    }

    // The SmallList preserves the original four pointer-sized inline entries,
    // and only the admitted frame writes expression identities into it.
    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct Argument<'arena, 'id>(Node<'arena, Expr>, Brand<'id>);
    impl crate::compat::CppDefault for Argument<'_, '_> {
        fn cpp_default() -> std::mem::MaybeUninit<Self> {
            std::mem::MaybeUninit::uninit()
        }
    }
    const _: () = {
        use super::super::small_list_h::SmallList;
        use std::mem::{align_of, size_of};
        assert!(
            size_of::<SmallList<Argument<'static, 'static>, 4>>()
                == size_of::<SmallList<*mut Expr, 4>>()
        );
        assert!(
            align_of::<SmallList<Argument<'static, 'static>, 4>>()
                == align_of::<SmallList<*mut Expr, 4>>()
        );
    };

    pub(in super::super) struct Chosen<'arena, 'id> {
        candidate: Candidate<'arena>,
        resolution: Resolution,
        brand: Brand<'id>,
    }
    impl<'arena, 'id> Chosen<'arena, 'id> {
        pub(in super::super) fn new() -> Self {
            Self {
                candidate: Candidate::zeroed(),
                resolution: Resolution::NoViable,
                brand: PhantomData,
            }
        }
        pub(in super::super) fn resolution(&self) -> Resolution {
            self.resolution
        }
        pub(in super::super) fn function(&self) -> Function<'arena, 'id> {
            assert!(
                self.resolution == Resolution::Selected && self.candidate.function.is_some(),
                "selected allocation"
            );
            Function(self.candidate.function.must(), PhantomData)
        }
    }

    impl<'call, 'arena, 'id> Frame<'call, 'arena, 'id> {
        pub(in super::super) fn failed(&self) -> bool {
            self.analyzer.failed()
        }
        pub(in super::super) fn diagnose(
            &self,
            location: u32,
            message: &'static CStr,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer
                .substitution_error(location, Message::new(message), false)?;
            Ok(false)
        }

        pub(in super::super) fn promise(&self) -> Option<Class<'arena, 'id>> {
            let promise = self.record.as_ref().promise.get().must();
            promise
                .base
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .map(|cls| Class(cls, PhantomData))
        }
        pub(in super::super) fn object(&self) -> Option<Variable<'arena, 'id>> {
            self.record
                .as_ref()
                .object
                .handle()
                .map(|obj| Variable(obj.upcast(), PhantomData))
        }
        pub(in super::super) fn failure_return(&self) -> bool {
            !self.record.as_ref().return_on_allocation_failure.is_null()
        }
        pub(in super::super) fn parameters(&self) -> Option<Parameter<'arena, 'id>> {
            self.scope
                .and_then(|scope| scope.as_ref().bindings.get())
                .map(|b| Parameter(b, PhantomData))
        }

        pub(in super::super) fn operator_key(
            &self,
            op: TokenKind,
        ) -> Result<Key<'arena, 'id>, AnalyzerFailure> {
            self.analyzer
                .operator_key(op)
                .map(|key| Key(key.must(), PhantomData))
        }
        pub(in super::super) fn nothrow_key(&self) -> Result<Key<'arena, 'id>, AnalyzerFailure> {
            self.analyzer
                .special_key_ref(c"nothrow")
                .map(|key| Key(key, PhantomData))
        }
        pub(in super::super) fn standard_library(&self) -> Result<Lookup<'arena, 'id>, BadAlloc> {
            let scope = self.analyzer.graph_.global_ref().must();
            let key = self.analyzer.std_key_.get().must();
            self.qualified(
                Site(scope, PhantomData),
                Key(key, PhantomData),
                LookupFilter::Namespace,
            )
        }
        pub(in super::super) fn qualified(
            &self,
            scope: Site<'arena, 'id>,
            name: Key<'arena, 'id>,
            filter: LookupFilter,
        ) -> Result<Lookup<'arena, 'id>, BadAlloc> {
            self.analyzer
                .names_
                .qualified(scope.0, name.0, filter)
                .map(Lookup::new)
        }
        pub(in super::super) fn global(
            &self,
            name: Key<'arena, 'id>,
        ) -> Result<Lookup<'arena, 'id>, AnalyzerFailure> {
            self.analyzer
                .global_allocation_functions(name.0)
                .map(Lookup::new)
        }

        pub(in super::super) fn size_type(&self) -> &'arena Type {
            self.analyzer
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .must()
        }
        pub(in super::super) fn void_pointer(&self) -> Result<&'arena Type, BadAlloc> {
            let void = self
                .analyzer
                .types_
                .fundamental_record(FundamentalType::Void)
                .must();
            self.analyzer.types_.pointer(void)
        }
        pub(in super::super) fn size_operand(
            &self,
            location: u32,
        ) -> Result<Option<Argument<'arena, 'id>>, AnalyzerFailure> {
            let ty = self
                .analyzer
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .must();
            let size = self.analyzer.declval_operand(ty, location, true)?;
            Ok(self
                .analyzer
                .typed_value(Some(size), self.scope.must())?
                .is_some()
                .then_some(Argument(size, PhantomData)))
        }
        pub(in super::super) fn variable_operand(
            &self,
            variable: Variable<'arena, 'id>,
            location: u32,
        ) -> Result<Argument<'arena, 'id>, AnalyzerFailure> {
            self.analyzer
                .coroutine_variable_use(variable.0, ValueCategory::LValue, location, None)
                .map(|expr| Argument(expr, PhantomData))
        }

        pub(in super::super) fn clear_candidates(&self) {
            self.analyzer.overload_set_.clear();
        }
        pub(in super::super) fn push_candidate(
            &self,
            function: Function<'arena, 'id>,
        ) -> Result<(), BadAlloc> {
            self.analyzer.overload_set_.push(function.0)
        }
        pub(in super::super) fn resolve(
            &self,
            arguments: &mut [Argument<'arena, 'id>],
            result: &mut Chosen<'arena, 'id>,
        ) -> Result<Resolution, AnalyzerFailure> {
            let mut actual = ArgBuf::new();
            for arg in arguments.iter() {
                actual.push(Some(arg.0))?;
            }
            let set = SwapVec::take(&self.analyzer.overload_set_);
            let status = self.analyzer.resolve_nodes(
                actual.as_slice(),
                &set.vec,
                None,
                &mut result.candidate,
                None,
                false,
            )?;
            result.resolution = status;
            Ok(status)
        }
        pub(in super::super) fn set_expression_scope(&self) {
            self.analyzer.expression_scope_.set(self.scope);
        }
        pub(in super::super) fn check_function(
            &self,
            function: Function<'arena, 'id>,
            lookup: &Lookup<'arena, 'id>,
            naming: Option<Class<'arena, 'id>>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .check_not_deleted(function.record(), location)?;
            Analyzer::check_function_access(
                self.analyzer,
                Some(function.record()),
                lookup.result.functions.map(ArenaNode::as_ref),
                naming.map(|cls| cls.0),
                None,
                self.scope.map(ArenaNode::as_ref),
                location,
            )
        }
        pub(in super::super) fn convert(
            &self,
            arguments: &mut [Argument<'arena, 'id>],
            function: Function<'arena, 'id>,
            chosen: &Chosen<'arena, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            assert!(
                chosen.resolution == Resolution::Selected
                    && chosen
                        .candidate
                        .function
                        .is_some_and(|f| ptr::eq(f.as_ref(), function.record()))
            );
            let ty = function.record().base.r#type.get().must().canonical_type();
            let mut actual = ArgBuf::new();
            for arg in arguments.iter() {
                actual.push(Some(arg.0))?;
            }
            self.analyzer
                .convert_arguments(actual.as_slice(), ty, Some(&chosen.candidate), 0)
        }
        pub(in super::super) fn nothrow(
            &self,
            function: Function<'arena, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.function_nothrow(function.record())
        }
        pub(in super::super) fn instantiate_default(
            &self,
            function: Function<'arena, 'id>,
            index: u32,
        ) -> Result<(), AnalyzerFailure> {
            assert!(
                !function.record().default_arguments.is_null()
                    && index
                        < function
                            .record()
                            .base
                            .r#type
                            .get()
                            .must()
                            .canonical_type()
                            .param_count()
            );
            self.analyzer
                .instantiate_default_argument(function.0, index)
        }
        pub(in super::super) fn odr_use(
            &self,
            function: Function<'arena, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.odr_use_node(function.0, true, None)
        }
        pub(in super::super) fn note_throwing(&self) {
            let count = &self.analyzer.potentially_throwing_;
            count.set(count.get().wrapping_add(1));
        }
        pub(in super::super) fn publish_allocator(
            &mut self,
            function: Function<'arena, 'id>,
            arguments: &[Argument<'arena, 'id>],
        ) -> Result<(), BadAlloc> {
            self.record.set_link(|c| &c.allocate, Some(function.0));
            if arguments.len() > 1 {
                let tail = &arguments[1..];
                let slice = self
                    .analyzer
                    .arena_
                    .alloc_draft_slice_with(tail.len(), |i| {
                        let mut dst = DraftVal::<'arena, OptChild<Expr>>::zeroed();
                        dst.set_child(|c| c, Some(tail[i].0));
                        dst
                    })?;
                self.record
                    .set_packed_cell_slice(|c| &c.allocation_arguments, slice.publish_cell_slice());
            }
            Ok(())
        }
        pub(in super::super) fn publish_deallocator(&mut self, function: Function<'arena, 'id>) {
            self.record.set_link(|c| &c.deallocate, Some(function.0));
        }
    }

    impl<'a> Analyzer<'a> {
        #[inline(always)]
        pub(in super::super) fn coroutine_allocation(
            &self,
            coroutine: ArenaNode<'a, CoroutineFacts>,
            scope: Option<ArenaNode<'a, Scope>>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            fn run<'call, 'arena, R>(
                a: &'call Analyzer<'arena>,
                record: ArenaNode<'arena, CoroutineFacts>,
                scope: Option<ArenaNode<'arena, Scope>>,
                body: impl for<'id> FnOnce(Frame<'call, 'arena, 'id>) -> R,
            ) -> R {
                body(Frame {
                    analyzer: a,
                    record,
                    scope,
                    brand: PhantomData,
                })
            }
            run(self, coroutine, scope, |frame| {
                frame.coroutine_allocation(location)
            })
        }
    }
}
