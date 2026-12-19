use super::*;
impl<'a> Analyzer<'a> {
    pub(in super::super) fn destructor_deleted(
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
                return Ok(true);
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
                return Ok(true);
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
                && let Some(dtor) = cls.destructor.get()
            {
                if entity.key.get() == TokenKind::KW_UNION && !dtor.trivial.get() {
                    return Ok(true);
                }
                let unusable = if cls.anonymous.get() {
                    dtor.deleted.get()
                } else {
                    !crate::compat::cpp_try!(
                        self.subobject_destructor_usable(dtor, cls, entity, true)
                    )
                };
                if unusable {
                    return Ok(true);
                }
            }
            member = current.next.get();
        }
        Ok(false)
    }
    // [class.dtor] The class owns one selected destructor. Resolve the
    // empty argument list here so cleanup, layout and traits use it alike.
    fn select_destructor(
        &self,
        first: ArenaNode<'a, super::super::semantic_graph_h::FunctionList>,
        location: u32,
    ) -> Result<ArenaNode<'a, FunctionEntity>, AnalyzerFailure> {
        let mut viable = SmallList::<Candidate<'a>, 2>::new();
        let mut node = Some(first);
        while let Some(entry) = node {
            let function =
                req(req(entry.get_same_link(|f| &f.binding)).get_same_link(|b| &b.entity))
                    .cast::<FunctionEntity>();
            node = entry.get_same_link(|e| &e.next);
            if !self.cxx20_.get() {
                return Ok(function);
            }
            if self.function_constraints_satisfied(Some(function.as_ref()))? {
                if node.is_none() && viable.is_empty() {
                    return Ok(function);
                }
                viable.push(Candidate {
                    function: Some(function),
                    ..Candidate::zeroed()
                })?;
            }
        }
        let mut selected = Candidate::zeroed();
        match self.select_candidate(viable.as_slice(), 0, false, &mut selected)? {
            Resolution::Selected => Ok(req(selected.function)),
            Resolution::NoViable => {
                Err(self.error(location, Message::new(c"no viable destructor")))
            }
            _ => Err(self.error(location, Message::new(c"ambiguous destructor"))),
        }
    }

    #[inline(never)]
    pub(in super::super) fn declare_destructor(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        let entry = self
            .names_
            .find(req(entity_ref.scope.get()), req(self.destructor_key_.get()));
        let existing_dtor = entry
            .and_then(|entry| entry.functions)
            .map(|first| self.select_destructor(first, location))
            .transpose()?;
        let mut trivial = true;
        let mut base = entity_ref.bases.get();
        while let Some(current) = base {
            let inherited = current.class().destructor.get();
            trivial = trivial && inherited.is_none_or(|d| d.trivial.get());
            base = current.next.get();
        }
        let mut member = entity_ref.members.get();
        while let Some(current) = member {
            let ty = req(req(current.variable.get()).r#type.get());
            let cls = if ty.is_reference() {
                None
            } else {
                object_class_ref(ty)
            };
            if let Some(cls) = cls
                && let Some(dtor) = cls.destructor.get()
            {
                trivial = trivial && dtor.trivial.get();
            }
            member = current.next.get();
        }
        let nothrow = if existing_dtor.is_some_and(|d| d.exception_spec.get()) {
            false
        } else {
            crate::compat::cpp_try!(self.implicit_destructor_nothrow(entity_ref))
        };
        let deleted = crate::compat::cpp_try!(self.destructor_deleted(entity_ref));
        let destructor = if let Some(destructor) = existing_dtor {
            destructor.trivial.set(
                (destructor.defaulted.get() || destructor.deleted.get())
                    && trivial
                    && !destructor.is_virtual.get(),
            );
            destructor
                .deleted
                .set(destructor.deleted.get() || (destructor.defaulted.get() && deleted));
            if !destructor.exception_spec.get() {
                destructor.nothrow.set(nothrow);
            }
            destructor
        } else {
            let void = req(self.types_.fundamental_ref(FundamentalType::Void));
            let ty = crate::compat::cpp_try!(self.types_.function(
                void,
                &[],
                false,
                0,
                RefQualifier::None,
            ));
            let destructor = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
                EntityKind::Function,
                self.destructor_key_.get(),
                entity.get_same_link(|c| &c.scope),
                Some(ty),
            ));
            let name_bytes = entity_ref
                .base
                .name
                .borrow()
                .map(|n| n.spelling_bytes())
                .or_else(|| entity_ref.local_label.as_cstr().map(CStr::to_bytes))
                .or_else(|| entity_ref.label.as_cstr().map(CStr::to_bytes))
                .unwrap_or(b"");
            let label = crate::compat::cpp_try!(ByteString::concat(b"~", name_bytes));
            let copied = crate::compat::cpp_try!(self.copy_label_bytes(label.as_bytes()));
            destructor.set_cstr_link(|f| &f.label, Some(copied));
            destructor.set_link_ref(|f| &f.signature, Some(ty));
            destructor.member.set(true);
            destructor.destructor.set(true);
            destructor.implicit.set(true);
            destructor.defined.set(true);
            destructor.is_inline.set(true);
            destructor.inline_member.set(true);
            destructor.nothrow.set(nothrow);
            destructor.trivial.set(trivial);
            destructor.deleted.set(deleted);
            crate::compat::cpp_try!(self.override_facts(destructor, entity, location));
            destructor
        };
        entity.set_same_link(|c| &c.destructor, Some(destructor));
        if !destructor.trivial.get() {
            self.graph_
                .nontrivial_destructors
                .set(self.graph_.nontrivial_destructors.get().wrapping_add(1));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn check_initializer_destruction(
        &self,
        init: &'a SubobjectInit,
        entity: &'a ClassEntity,
        scope: Option<&'a Scope>,
        location: u32,
        variant: bool,
    ) -> Result<(), AnalyzerFailure> {
        if variant
            && !init.designated()
            && init.mem_initializer.is_null()
            && init.default_initializer.is_null()
        {
            return Ok(());
        }
        if !init.inner.is_null() {
            let inner_variant = req(object_class_ref(req(req(req(init.member.get())
                .variable
                .get())
            .r#type
            .get())))
            .key
            .get()
                == TokenKind::KW_UNION;
            for inner in init.inner_slice() {
                crate::compat::cpp_try!(self.check_initializer_destruction(
                    inner,
                    entity,
                    scope,
                    location,
                    inner_variant,
                ));
            }
            return Ok(());
        }
        let ty = if let Some(base) = init.base.get() {
            req(base.class().base.r#type.get())
        } else {
            req(req(req(init.member.get()).variable.get()).r#type.get())
        };
        if let Some(base) = init.base.get()
            && base.is_virtual.get()
            && entity
                .virtuals
                .get()
                .is_some_and(|v| v.pure_count.get() != 0)
        {
            return Ok(());
        }
        let cls = if ty.is_reference() {
            None
        } else {
            object_class_ref(ty)
        };
        let Some(cls) = cls else {
            return Ok(());
        };
        let Some(destructor_handle) = cls.destructor.handle() else {
            return Ok(());
        };
        let destructor = destructor_handle.get();
        if destructor.implicit.get()
            && destructor.trivial.get()
            && !destructor.deleted.get()
            && !destructor.noexcept_pending.get()
        {
            return Ok(());
        }
        crate::compat::cpp_try!(self.check_not_deleted(destructor, location));
        let object = if !init.base.is_null() { entity } else { cls };
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(destructor),
            Some(cls),
            scope,
            location,
            Some(object),
        ));
        if destructor.noexcept_pending.get() {
            crate::compat::cpp_try!(self.function_nothrow(destructor));
        }
        if destructor.instantiated.get() && !destructor.definition_demanded.get() && self.semantic()
        {
            let dtor_node = req(self
                .types_
                .class_node(req(cls.base.r#type.get()))
                .and_then(|c| c.get_same_link(|c| &c.destructor)));
            crate::compat::cpp_try!(self.require_function_definition_node(dtor_node));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn check_subobject_destruction(
        &self,
        entity: &'a ClassEntity,
        scope: Option<&'a Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let abstract_class = entity
            .virtuals
            .get()
            .is_some_and(|v| v.pure_count.get() != 0);
        let check = |cls: &'a ClassEntity, object: &'a ClassEntity| {
            let destructor_handle = req(cls.destructor.handle());
            let destructor = destructor_handle.get();
            crate::compat::cpp_try!(self.check_not_deleted(destructor, location));
            crate::compat::cpp_try!(Self::check_special_access(
                self,
                Some(destructor),
                Some(cls),
                scope,
                location,
                Some(object),
            ));
            if destructor.noexcept_pending.get() {
                crate::compat::cpp_try!(self.function_nothrow(destructor));
            }
            if destructor.instantiated.get()
                && !destructor.definition_demanded.get()
                && self.semantic()
            {
                let dtor_node = req(self
                    .types_
                    .class_node(req(cls.base.r#type.get()))
                    .and_then(|c| c.get_same_link(|c| &c.destructor)));
                crate::compat::cpp_try!(self.require_function_definition_node(dtor_node));
            }
            Ok::<(), AnalyzerFailure>(())
        };
        let mut base = entity.bases.get();
        while let Some(current) = base {
            let cls = current.class();
            if !(cls.destructor.is_null() || (current.is_virtual.get() && abstract_class)) {
                crate::compat::cpp_try!(check(cls, entity));
            }
            base = current.next.get();
        }
        if !abstract_class {
            for vbase in virtual_bases_of(entity) {
                let cls = vbase.base_record().class();
                if !vbase.direct && !cls.destructor.is_null() {
                    crate::compat::cpp_try!(check(cls, entity));
                }
            }
        }
        if entity.key.get() == TokenKind::KW_UNION {
            return Ok(());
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
                && !cls.destructor.is_null()
                && !cls.anonymous.get()
            {
                crate::compat::cpp_try!(check(cls, cls));
            }
            member = current.next.get();
        }
        Ok(())
    }
}
pub(super) fn is_object_pointer_type(ty: &Type) -> bool {
    IsObjectPointer(ty) && !IsVoid(req(ty.element_type()))
}

impl<'a> Analyzer<'a> {
    fn allocation_literal(&self, location: u32) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let mut draft =
            crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<LiteralExpr>());
        draft
            .sub_mut(|s| &s.base_)
            .set(|b| &b.kind, ExprKind::Literal);
        draft.sub_mut(|s| &s.base_).set(|b| &b.location, location);
        Ok(draft.publish_derived().upcast())
    }
}

struct NewObjectType<'a> {
    ty: &'a Type,
    count: Option<Node<'a, Expr>>,
    count_value: Constant<'a>,
    constant_count: bool,
}
impl<'a> Analyzer<'a> {
    pub(in super::super) fn global_allocation_functions(
        &self,
        key: &'a Identifier,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let global = req(self.graph_.global.get());
        if self.lexical_limit_.get() {
            return Ok(crate::compat::cpp_try!(self.names_.qualified(
                global,
                key,
                LookupFilter::Ordinary,
            )));
        }
        let limit = self.names_.limit();
        self.names_.set_limit(NameLookup::kNoLimit);
        let found =
            crate::compat::cpp_try!(self.names_.qualified(global, key, LookupFilter::Ordinary,));
        self.names_.set_limit(limit);
        Ok(found)
    }
    pub(in super::super) fn sized_array_delete(
        &self,
        entity: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(entity) = entity else {
            return Ok(false);
        };
        let Some(entity_scope) = entity.scope.get() else {
            return Ok(false);
        };
        let found = crate::compat::cpp_try!(self.names_.qualified(
            entity_scope,
            req(self.delete_array_key_.get()),
            LookupFilter::Ordinary,
        ));
        if found.ambiguous
            || !found
                .binding
                .is_some_and(|binding| binding.kind == BindingKind::Function)
        {
            return Ok(false);
        }
        let usual = crate::compat::cpp_try!(
            self.usual_deallocation(found.functions, entity.base.r#type.get())
        );
        Ok(usual.is_some_and(|usual| {
            let params = req(usual.base.r#type.get()).canonical_type().param_list();
            usual.member.get()
                && params.len() > 1
                && ptr::eq(
                    params[1],
                    self.types_.fundamental(FundamentalType::UnsignedLongInt),
                )
        }))
    }
    pub(in super::super) fn new_deallocation(
        &self,
        expr: Node<'a, NewExpr>,
        entity: Option<&'a ClassEntity>,
        key: &'a Identifier,
        scope: Option<&'a Scope>,
        allocation: &'a FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        let expr_ref = expr.get();
        let mut frees = LookupResult::default();
        let mut naming = None;
        if !expr_ref.global
            && let Some(entity) = entity
            && let Some(entity_scope) = entity.scope.get()
        {
            frees = crate::compat::cpp_try!(self.names_.qualified(
                entity_scope,
                key,
                LookupFilter::Ordinary,
            ));
            naming = if frees.found() { Some(entity) } else { None };
        }
        if frees.ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"ambiguous class deallocation function name"),
                false,
            ));
            return Ok(());
        }
        if !frees.found() {
            frees = crate::compat::cpp_try!(self.global_allocation_functions(key));
        }
        if !frees
            .binding
            .is_some_and(|binding| binding.kind == BindingKind::Function)
        {
            return Ok(());
        }
        let mut dealloc_node: Option<ArenaNode<'a, FunctionEntity>> = None;
        if !expr_ref.has_placement || expr_ref.placement.is_empty() {
            let dealloc = crate::compat::cpp_try!(
                self.usual_deallocation(frees.functions, entity.and_then(|e| e.base.r#type.get()),)
            );
            dealloc_node = dealloc;
            self.arena_
                .set_ast_link(expr, |e| &e.deallocation, dealloc.map(ArenaNode::as_ref));
        } else {
            let wanted = req(allocation.base.r#type.get()).canonical_type();
            let wanted_params = wanted.param_list();
            let void = req(self.types_.fundamental_ref(FundamentalType::Void));
            let void_pointer = crate::compat::cpp_try!(self.types_.pointer(void));
            let mut node = frees.functions;
            while let Some(current) = node
                && expr_ref.deallocation.is_null()
            {
                let candidate_node =
                    req(req(current.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity))
                        .cast::<FunctionEntity>();
                let candidate = candidate_node.as_ref();
                let ty = req(candidate.base.r#type.get()).canonical_type();
                let params = ty.param_list();
                let mut same = params.len() == wanted_params.len()
                    && params.len() > 1
                    && ptr::eq(params[0], void_pointer)
                    && !ty.variadic
                    && !wanted.variadic;
                let mut i = 1;
                while same && i < params.len() {
                    same = ptr::eq(params[i], wanted_params[i]);
                    i += 1;
                }
                if same {
                    dealloc_node = Some(candidate_node);
                    self.arena_
                        .set_ast_link(expr, |e| &e.deallocation, Some(candidate));
                }
                node = current.get_same_link(|n| &n.next);
            }
        }
        if let Some(dealloc) = expr_ref.deallocation.get() {
            crate::compat::cpp_try!(self.note_allocation_alignment(dealloc));
        }
        if let Some(dealloc) = expr_ref.deallocation.get()
            && entity.is_some()
        {
            crate::compat::cpp_try!(Self::check_function_access(
                self,
                Some(dealloc),
                frees.functions.map(ArenaNode::as_ref),
                naming,
                None,
                scope,
                expr_ref.base_.location,
            ));
            if !expr_ref.deallocation.is_null() {
                if let Some(dealloc) = dealloc_node {
                    crate::compat::cpp_try!(self.odr_use_node(dealloc, true, None));
                } else if let Some(dealloc) = expr_ref.deallocation.get() {
                    crate::compat::cpp_try!(self.odr_use_ref(dealloc, true, None));
                }
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn deletion(
        &self,
        expr: Node<'a, DeleteExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let scope_node = req(scope);
        let operand_node = expr_ref.operand.get();
        let Some(mut operand) = crate::compat::cpp_try!(self.typed_value(operand_node, scope_node))
        else {
            return Ok(None);
        };
        let operand_node = req(operand_node);
        if let Some(cls) = ClassOfRef(req(operand.r#type.get())) {
            let Some(converter) = crate::compat::cpp_try!(self.unique_conversion(
                cls,
                is_object_pointer_type,
                Some(DraftView::from_ref(operand)),
            )) else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"a delete-expression's operand is not a pointer"),
                    false,
                ));
                return Ok(None);
            };
            self.expression_scope_.set(scope);
            crate::compat::cpp_try!(self.convert_class_operand(operand_node, converter));
            operand = req(operand_node.get().facts.get());
        }
        let pointer = crate::compat::cpp_try!(self.decayed(operand));
        if !IsObjectPointer(pointer) || IsVoid(req(pointer.element_type())) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"a delete-expression's operand is not a pointer to an object"),
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_operand(operand_node, pointer));
        let object = req(pointer.element_type());
        let mut element = object;
        while expr_ref.array
            && let Some(inner) = element.array_element()
        {
            element = inner;
        }
        let mut entity = ClassOfRef(element);
        let incomplete =
            entity.is_some() && !crate::compat::cpp_try!(self.require_complete(entity));
        if incomplete {
            entity = None;
        }
        if let Some(entity) = entity {
            crate::compat::cpp_try!(self.check_destruction(element, scope_node.as_ref(), location));
            if let Some(dtor) = entity.destructor.get()
                && !dtor.trivial.get()
            {
                let dtor_node = req(self
                    .types_
                    .class_node(req(entity.base.r#type.get()))
                    .and_then(|c| c.get_same_link(|c| &c.destructor)));
                debug_assert!(ptr::eq(dtor_node.as_ref(), dtor));
                crate::compat::cpp_try!(self.odr_use_node(dtor_node, true, None));
            }
        }
        let key = if expr_ref.array {
            req(self.delete_array_key_.get())
        } else {
            req(crate::compat::cpp_try!(
                self.operator_key(TokenKind::KW_DELETE)
            ))
        };
        let mut found = LookupResult::default();
        let mut naming = None;
        if !expr_ref.global
            && let Some(entity) = entity
            && let Some(entity_scope) = entity.scope.get()
        {
            found = crate::compat::cpp_try!(self.names_.qualified(
                entity_scope,
                key,
                LookupFilter::Ordinary,
            ));
            naming = if found.found() { Some(entity) } else { None };
        }
        if found.ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"ambiguous class deallocation function name"),
                false,
            ));
            return Ok(None);
        }
        if !found.found() {
            found = crate::compat::cpp_try!(self.global_allocation_functions(key));
        }
        if !found
            .binding
            .is_some_and(|binding| binding.kind == BindingKind::Function)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"no deallocation function for the delete-expression"),
            ));
        }
        let Some(function) = crate::compat::cpp_try!(self.usual_deallocation(
            found.functions,
            if incomplete { None } else { Some(element) },
        )) else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"no usual deallocation function for the delete-expression"),
            ));
        };
        crate::compat::cpp_try!(self.check_not_deleted(function.as_ref(), location));
        crate::compat::cpp_try!(Self::check_function_access(
            self,
            Some(function.as_ref()),
            found.functions.map(ArenaNode::as_ref),
            naming,
            None,
            scope.map(ArenaNode::as_ref),
            location,
        ));
        crate::compat::cpp_try!(self.odr_use_node(function, true, None));
        let void = req(self.types_.fundamental_ref(FundamentalType::Void));
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(void),
            ValueCategory::PRValue
        ));
        facts.set_link(|f| &f.entity, Some(function.upcast()));
        facts.set_tagged_p2(|f| &f.data, Some(object));
        if expr_ref.array && crate::compat::cpp_try!(self.sized_array_delete(entity)) {
            facts.or_flags(kSizedArrayDelete);
        }
        if incomplete {
            facts.or_flags(kIncompleteDelete);
        }
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn TypeIdHoldsAuto(ty: &TypeId) -> bool {
        for specifier in ty.specifiers.as_slice() {
            if specifier.kind == DeclSpecKind::Keyword && specifier.keyword == TokenKind::KW_AUTO {
                return true;
            }
        }
        false
    }
    pub(in super::super) fn new_auto_type(
        &self,
        expr: Node<'a, NewExpr>,
        type_syntax: RefNode<'a, TypeId>,
        array: bool,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let initializer = expr_ref.initializer.get();
        if array
            || initializer.is_none_or(|init| {
                let init_ref = init.get();
                init_ref.kind != InitializerKind::Parenthesized
                    || init_ref.arguments.len() != 1
                    || req(init_ref.arguments.as_nodes()[0]).kind == ExprKind::BracedInit
            })
        {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                Message::new(
                    c"auto in a new-expression without a new-initializer ( assignment-expression ) (5.3.4p2)",
                ),
            ));
        }
        let type_ref = type_syntax.get();
        let mut specifiers = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            type_ref.specifiers.view(),
            scope,
            &mut specifiers,
            false,
            false,
        ));
        if self.failed() {
            return Ok(None);
        }
        let saved_declarator = self.auto_declarator_.get();
        let spec_type = specifiers.r#type.map_or(ptr::null(), ptr::from_ref);
        self.auto_declarator_.set(
            spec_type == self.auto_placeholder() || spec_type == self.decltype_auto_placeholder(),
        );
        let info = crate::compat::cpp_try!(self.declarator(
            type_ref.declarator.get().map(RefNode::get),
            specifiers.r#type,
            scope,
            type_ref.location,
            None,
            DeclaratorUse::Declaration,
        ));
        self.auto_declarator_.set(saved_declarator);
        if self.failed() {
            return Ok(None);
        }
        if !self.holds_auto(info.r#type) {
            return Err(Self::error(
                self,
                type_ref.location,
                Message::new(
                    c"auto in a new-type-id that is no placeholder for the allocated type",
                ),
            ));
        }
        let saved_auto = self.auto_deduced_.get();
        self.auto_deduced_.set(None);
        let ty = crate::compat::cpp_try!(self.deduced_type(
            &specifiers,
            req(info.r#type),
            initializer,
            None,
            scope,
            expr_ref.base_.location,
            false,
        ));
        self.auto_deduced_.set(saved_auto);
        Ok(ty)
    }
    #[inline(never)]
    pub(in super::super) fn parenthesized_aggregate(
        &self,
        entity_ref: &'a ClassEntity,
        arguments: &[Option<Node<'a, Expr>>],
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        if arguments.len() > 1 {
            return Ok(true);
        }
        let single = req(arguments[0]);
        if let Some(braced) = single.downcast::<BracedInitList>() {
            crate::compat::cpp_try!(self.braced_argument(braced, scope));
        } else {
            let Some(argument) = crate::compat::cpp_try!(self.typed(Some(single), scope)) else {
                return Ok(false);
            };
            let source = if let Some(ty) = argument.r#type.get()
                && argument.flags() & (kOverloadSet | kBoundMember) == 0
            {
                ClassOfRef(ty)
            } else {
                None
            };
            let Some(source) = source else {
                return Ok(true);
            };
            if ptr::eq(source, entity_ref)
                || crate::compat::cpp_try!(
                    self.conversions()
                        .is_base_of(Some(entity_ref), Some(source))
                )
            {
                return Ok(false);
            }
            if !source.has_conversion_functions.get() {
                return Ok(true);
            }
        }
        if self.failed() {
            return Ok(false);
        }
        self.overload_set_.clear();
        let mut set = Vec::new();
        self.overload_set_.swap(&mut set);
        let mut guard = RestoreVec {
            slot: &self.overload_set_,
            saved: set,
        };
        crate::compat::cpp_try!(self.constructor_candidates(
            Some(entity_ref),
            arguments,
            ConstructionKind::Direct,
            &mut guard.saved,
        ));
        let saved_direct = self.direct_class_.get();
        let saved_standard = self.standard_only_.get();
        self.direct_class_.set(Some(entity_ref));
        self.standard_only_.set(false);
        let mut chosen = Candidate::zeroed();
        let resolution = crate::compat::cpp_try!(self.resolve_nodes(
            arguments,
            &guard.saved,
            None,
            &mut chosen,
            Some(entity_ref),
            false,
        ));
        self.direct_class_.set(saved_direct);
        self.standard_only_.set(saved_standard);
        Ok(resolution == Resolution::NoViable)
    }
    #[inline(never)]
    pub(in super::super) fn class_prvalue(
        &self,
        expr: Node<'a, Expr>,
        ty: &'a Type,
        view: &DraftView<'a, Initializer>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let entity_ref = req(ty.unqualified_type().entity.get_as::<ClassEntity>());
        if !crate::compat::cpp_try!(self.check_abstract_object(Some(ty), expr.location)) {
            return Ok(None);
        }
        let constructor;
        let view_args = view.opt_child_nodes(|v| &v.arguments);
        if expr.kind == ExprKind::FunctionalCast
            && view.kind == InitializerKind::Parenthesized
            && !view_args.is_empty()
            && crate::compat::cpp_try!(self.require_complete(Some(entity_ref)))
            && IsAggregateClass(entity_ref)
        {
            let scope_node = req(scope);
            let aggregate = crate::compat::cpp_try!(
                self.parenthesized_aggregate(entity_ref, view_args, scope_node)
            );
            if self.failed() {
                return Ok(None);
            }
            self.expression_scope_.set(scope);
            if !aggregate {
                constructor = crate::compat::cpp_try!(self.direct_initialization(
                    entity_ref,
                    view_args,
                    expr.location,
                    true,
                ));
            } else {
                let mut list_draft = crate::compat::cpp_try!(
                    self.arena_
                        .as_discard_arena()
                        .alloc_zeroed::<BracedInitList>()
                );
                list_draft
                    .sub_mut(|l| &l.base_)
                    .set(|b| &b.kind, ExprKind::BracedInit);
                list_draft
                    .sub_mut(|l| &l.base_)
                    .set(|b| &b.location, expr.location);
                list_draft.set_paired(
                    |l| &l.items,
                    ArenaSlice::from_opt_nodes(view_args),
                    None::<ArenaSlice<'a, OptIdent<Identifier>>>,
                );
                let list = list_draft.publish_derived();
                let cast_expr = req(expr.downcast::<FunctionalCastExpr>());
                self.arena_
                    .set_ast_link_node(cast_expr, |e| &e.aggregate, Some(list));
                let mut braced = DraftVal::<'a, Initializer>::zeroed();
                braced.set(|b| &b.kind, InitializerKind::Braced);
                braced.as_ref().array_copy.set(view.array_copy.get());
                braced.set(|b| &b.explicit_c_extension, view.explicit_c_extension);
                braced.set(|b| &b.location, view.location);
                braced.set_opt_child(|b| &b.expression, Some(list.upcast()));
                braced.set_opt_child_nodes(|b| &b.arguments, view_args);
                braced.set_link_node(|b| &b.array_element, view.link_node(|v| &v.array_element));
                let saved = self.aggregate_arguments_.get();
                self.aggregate_arguments_.set(Some(list));
                constructor = crate::compat::cpp_try!(self.initialize_class_view(
                    Some(entity_ref),
                    entity_ref.base.r#type.get(),
                    braced.as_view(),
                    scope,
                    expr.location,
                    true,
                ));
                self.aggregate_arguments_.set(saved);
            }
        } else {
            constructor = crate::compat::cpp_try!(self.initialize_class_view(
                Some(entity_ref),
                entity_ref.base.r#type.get(),
                view,
                scope,
                expr.location,
                true,
            ));
        }
        if self.failed() {
            return Ok(None);
        }
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(expr, Some(ty), ValueCategory::PRValue));
        facts.set_link(|f| &f.entity, constructor.map(ArenaNode::upcast));
        if let Some(constructor) = constructor
            && constructor.is_consteval().get()
        {
            crate::compat::cpp_try!(self.immediate_invocation(expr, constructor.as_ref()));
        }
        Ok(Some(facts.as_ref()))
    }
    #[inline(never)]
    pub(in super::super) fn allocation(
        &self,
        expr: Node<'a, NewExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let scope_node = req(scope);
        let uses = self.names_.dependent_uses();
        let Some(NewObjectType {
            ty,
            count,
            count_value,
            constant_count,
        }) = crate::compat::cpp_try!(self.new_object_type(expr, scope, scope_node, location))
        else {
            return Ok(None);
        };
        let mut element = ty;
        while let Some(inner) = element.array_element() {
            element = inner;
        }
        let entity_handle = object_class_handle(element);
        let entity = entity_handle.map(GraphRef::get);
        if entity.is_some() && !crate::compat::cpp_try!(self.require_complete(entity)) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"a new-expression allocates an incomplete class type"),
                true,
            ));
            return Ok(None);
        }
        if !crate::compat::cpp_try!(self.check_abstract_object(Some(element), location)) {
            return Ok(None);
        }
        let (mut element_size, mut element_alignment) = (0u64, 0u64);
        if constant_count
            && let Some(count_node) = count
            && crate::compat::cpp_try!(self.type_size(
                ty,
                &mut element_size,
                &mut element_alignment,
                location,
            ))
            && element_size != 0
            && count_value.bits > i64::MAX as u64 / element_size
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                count_node.location,
                Message::new(c"an array new-expression whose size exceeds PTRDIFF_MAX"),
                false,
            ));
            return Ok(None);
        }
        self.arena_.set_ast_link_node(expr, |e| &e.count, count);
        let Some(function) = crate::compat::cpp_try!(self.select_allocation_function(
            expr,
            (scope, scope_node),
            uses,
            ty,
            entity,
            (element_size, element_alignment)
        )) else {
            return Ok(None);
        };
        let mut constructor: Option<&'a FunctionEntity> = None;
        let list = if count.is_some()
            && let Some(init) = expr_ref.initializer.get()
            && init.get().kind == InitializerKind::Braced
        {
            init.get()
                .expression
                .get()
                .and_then(|e| e.downcast::<BracedInitList>())
        } else {
            None
        };
        let mut trailing = true;
        if let Some(list) = list
            && !crate::compat::cpp_try!(self.array_new_list(expr, list, ty, &mut trailing, scope))
        {
            return Ok(None);
        }
        if count.is_some() && entity.is_some() && !trailing {
            crate::compat::cpp_try!(self.check_destruction(element, scope_node.as_ref(), location));
            crate::compat::cpp_try!(self.new_deallocation(
                expr,
                entity,
                req(self.delete_array_key_.get()),
                scope.map(ArenaNode::as_ref),
                function.get(),
            ));
        } else if count.is_some()
            && let Some(entity_ref) = entity
        {
            if !crate::compat::cpp_try!(self.valid_array_new_initializer(expr_ref, list, location))
            {
                return Ok(None);
            }
            let Some(selected) =
                crate::compat::cpp_try!(self.default_constructor(entity_ref, location))
            else {
                return Ok(None);
            };
            crate::compat::cpp_try!(self.use_new_constructor(selected));
            crate::compat::cpp_try!(self.check_destruction(element, scope_node.as_ref(), location));
            constructor = Some(selected.as_ref());
            crate::compat::cpp_try!(self.new_deallocation(
                expr,
                entity,
                req(self.delete_array_key_.get()),
                scope.map(ArenaNode::as_ref),
                function.get(),
            ));
        } else if count.is_some() {
            if !crate::compat::cpp_try!(self.valid_array_new_initializer(expr_ref, list, location))
            {
                return Ok(None);
            }
            if element.cv & kConst != 0 && expr_ref.initializer.is_null() {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"a const object needs an initializer"),
                ));
            }
            if list.is_some_and(|list| !list.get().elements.is_empty()) {
                crate::compat::cpp_try!(self.new_deallocation(
                    expr,
                    None,
                    req(self.delete_array_key_.get()),
                    scope.map(ArenaNode::as_ref),
                    function.get(),
                ));
            }
        } else if let Some(init) = expr_ref.initializer.get() {
            constructor = crate::compat::cpp_try!(self.initialize_object_view(
                ty,
                DraftView::from_ref(init.get()),
                scope_node,
                location,
            ))
            .map(ArenaNode::as_ref);
            if self.failed() {
                return Ok(None);
            }
        } else if let Some(entity_handle) = entity_handle {
            let entity_ref = entity_handle.get();
            let Some(selected) =
                crate::compat::cpp_try!(self.default_constructor(entity_ref, location))
            else {
                return Ok(None);
            };
            if ty.cv & kConst != 0 {
                crate::compat::cpp_try!(self.check_const_default(
                    entity_ref,
                    Some(selected.as_ref()),
                    location,
                ));
            }
            crate::compat::cpp_try!(self.use_new_constructor(selected));
            constructor = Some(selected.as_ref());
        } else if ty.cv & kConst != 0 {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a const object needs an initializer"),
            ));
        }
        if count.is_none() && (entity.is_some() || !expr_ref.initializer.is_null()) {
            let key = req(crate::compat::cpp_try!(
                self.operator_key(TokenKind::KW_DELETE)
            ));
            crate::compat::cpp_try!(self.new_deallocation(
                expr,
                entity,
                key,
                scope.map(ArenaNode::as_ref),
                function.get(),
            ));
        }
        self.arena_
            .set_ast_link(expr, |e| &e.constructor, constructor);
        let pointer = crate::compat::cpp_try!(self.types_.pointer(ty));
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(pointer),
            ValueCategory::PRValue,
        ));
        facts.set_link_graph(|f| &f.entity, Some(function.upcast()));
        facts.set_tagged_p2(|f| &f.data, Some(ty));
        if count.is_some() && crate::compat::cpp_try!(self.sized_array_delete(entity)) {
            facts.or_flags(kSizedArrayDelete);
        }
        Ok(Some(facts.as_ref()))
    }

    fn use_new_constructor(
        &self,
        selected: ArenaNode<'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(self.odr_use_node(selected, true, None));
        if !selected.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }

        Ok(())
    }

    fn valid_array_new_initializer(
        &self,
        expr_ref: &'a NewExpr,
        list: Option<Node<'a, BracedInitList>>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(init) = expr_ref.initializer.get()
            && list.is_none()
            && (init.get().kind != InitializerKind::Parenthesized
                || !init.get().arguments.is_empty())
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"an array new-expression with this initializer is not supported",),
                false,
            ));
            return Ok(false);
        }

        Ok(true)
    }

    fn select_allocation_function(
        &self,
        expr: Node<'a, NewExpr>,
        (scope, scope_node): (Option<ArenaNode<'a, Scope>>, ArenaNode<'a, Scope>),
        uses: u64,
        ty: &'a Type,
        entity: Option<&'a ClassEntity>,
        (mut element_size, mut element_alignment): (u64, u64),
    ) -> Result<Option<GraphRef<'a, FunctionEntity>>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let size_node = crate::compat::cpp_try!(self.allocation_literal(location));
        let size_t = req(self
            .types_
            .fundamental_ref(FundamentalType::UnsignedLongInt));
        crate::compat::cpp_try!(self.new_facts_node(
            size_node,
            Some(size_t),
            ValueCategory::PRValue,
        ));
        let placements = if expr_ref.has_placement {
            expr_ref.placement.len()
        } else {
            0
        };
        let mut alignment: Option<&'a Type> = None;
        if self.cxx17_.get() {
            if !crate::compat::cpp_try!(self.type_size(
                ty,
                &mut element_size,
                &mut element_alignment,
                location,
            )) {
                return Ok(None);
            }
            if element_alignment > u64::from(default_new_alignment(self.types_.target())) {
                alignment = crate::compat::cpp_try!(self.alignment_type());
                if alignment.is_none() {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(
                            c"over-aligned allocation requires std::align_val_t from <new>",
                        ),
                    ));
                }
                expr_ref.implicit_alignment.set(element_alignment as u32);
            }
        }
        let capacity = placements.wrapping_add(2) as usize;
        let entries: &'a mut [Option<Node<'a, Expr>>] =
            crate::compat::cpp_try!(self.arena_.alloc_slice_fill(capacity, None));
        entries[0] = Some(size_node);
        let leading = if alignment.is_none() { 1 } else { 2 };
        if let Some(alignment) = alignment {
            let align_node = crate::compat::cpp_try!(self.allocation_literal(location));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                align_node,
                Some(alignment),
                ValueCategory::PRValue,
            ));
            facts.set_value(element_alignment);
            entries[1] = Some(align_node);
        }
        let placement_nodes = expr_ref.placement.as_nodes();
        for i in 0..placements as usize {
            let placement = placement_nodes[i];
            if crate::compat::cpp_try!(self.typed(placement, scope_node)).is_none() {
                return Ok(None);
            }
            entries[i.wrapping_add(leading as usize)] = placement;
        }
        let mut arg_len = placements.wrapping_add(leading);
        let bound =
            self.names_.limit() != NameLookup::kNoLimit && self.names_.dependent_uses() == uses;
        self.allocation_function(expr, entity, entries, &mut arg_len, scope, bound)
    }

    fn new_object_type(
        &self,
        expr: Node<'a, NewExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
        scope_node: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<NewObjectType<'a>>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let orig_type_id = req(expr_ref.r#type.get());
        let mut has_custom_decl = false;
        let mut count: Option<Node<'a, Expr>> = None;
        let mut count_value = Constant::zero();
        let mut constant_count = false;
        if let Some(orig_decl) = orig_type_id.get().declarator.get()
            && let Some(suffix) = orig_decl.get().suffixes.as_slice().first()
            && suffix.kind == DeclaratorSuffixKind::Array
        {
            count = suffix.bound.get();
            let Some(count_node) = count else {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"an array new-expression without a bound"),
                ));
            };
            has_custom_decl = true;
            let Some(mut bound) =
                crate::compat::cpp_try!(self.typed_value(Some(count_node), scope_node))
            else {
                return Ok(None);
            };
            if let Some(cls) = ClassOfRef(req(bound.r#type.get()))
                && let Some(converter) = crate::compat::cpp_try!(self.unique_conversion(
                    cls,
                    IsIntegralOrUnscopedEnum,
                    Some(DraftView::from_ref(bound)),
                ))
            {
                self.expression_scope_.set(scope);
                bound = crate::compat::cpp_try!(self.convert_class_operand(count_node, converter));
            }
            let bound_type = crate::compat::cpp_try!(self.decayed(bound));
            if !IsIntegralOrUnscopedEnum(bound_type) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    count_node.location,
                    Message::new(c"an array bound of non-integral type"),
                    false,
                ));
                return Ok(None);
            }
            let promoted = self.promoted(bound_type);
            crate::compat::cpp_try!(self.convert_operand(count_node, promoted));
            let mut kind = IntegralKind::new(0, false, false, false);
            constant_count = crate::compat::cpp_try!(self.constant_value(
                Some(count_node),
                scope,
                &mut count_value,
                false,
            ));
            if constant_count
                && IntegralKindOf(req(count_value.r#type), &mut kind)
                && kind.is_signed
                && (count_value.bits as i64) < 0
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    count_node.location,
                    Message::new(c"a negative array new-expression count"),
                    false,
                ));
                return Ok(None);
            }
        }
        let ty = if Self::TypeIdHoldsAuto(orig_type_id.get()) {
            crate::compat::cpp_try!(self.new_auto_type(
                expr,
                orig_type_id,
                count.is_some(),
                scope_node,
            ))
        } else if has_custom_decl {
            crate::compat::cpp_try!(
                self.type_id_without_outer_array(orig_type_id.get(), scope_node)
            )
        } else {
            crate::compat::cpp_try!(self.type_id(orig_type_id.get(), scope_node))
        };
        let Some(mut ty) = ty else {
            return Ok(None);
        };
        if count.is_none() && ty.kind == TypeKind::Array {
            if ty.bound == 0 {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"an array new-expression without a bound"),
                    false,
                ));
                return Ok(None);
            }
            let bound_node = crate::compat::cpp_try!(self.allocation_literal(location));
            let size_t = req(self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                bound_node,
                Some(size_t),
                ValueCategory::PRValue,
            ));
            facts.set_value(ty.bound);
            count = Some(bound_node);
            count_value = Constant {
                bits: facts.value(),
                r#type: facts.as_ref().r#type.get(),
            };
            constant_count = true;
            ty = req(ty.element_type());
        }
        if ty.kind == TypeKind::Function
            || ty.is_reference()
            || ptr::eq(
                ty.unqualified_type(),
                self.types_.fundamental(FundamentalType::Void),
            )
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"a new-expression allocates an object type"),
                false,
            ));
            return Ok(None);
        }

        Ok(Some(NewObjectType {
            ty,
            count,
            count_value,
            constant_count,
        }))
    }
}
