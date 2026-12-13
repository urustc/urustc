use super::*;
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn append_type_label(
        &self,
        r#type: &'u SemanticType,
        out: &mut ByteString,
        limit: usize,
    ) -> Result<(), StringError> {
        if out.len() > limit {
            return Ok(());
        }
        if r#type.cv & kConst != 0 && r#type.kind != SemanticTypeKind::Pointer {
            crate::compat::cpp_try!(out.append(b"const "));
        }
        if r#type.cv & kVolatile != 0 && r#type.kind != SemanticTypeKind::Pointer {
            crate::compat::cpp_try!(out.append(b"volatile "));
        }
        match r#type.kind {
            SemanticTypeKind::Fundamental => crate::compat::cpp_try!(
                out.append(
                    super::super::fundamental_type_cpp::FundamentalTypeName(r#type.fundamental)
                        .to_bytes(),
                )
            ),
            SemanticTypeKind::BitInt => {
                if r#type.fundamental == FundamentalType::UnsignedInt {
                    crate::compat::cpp_try!(out.append(b"unsigned "));
                }
                let width = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                let mut label =
                    crate::compat::cpp_try!(ByteString::concat(b"_BitInt(", width.as_bytes()));
                crate::compat::cpp_try!(label.append(b")"));
                crate::compat::cpp_try!(out.append(label.as_bytes()));
            }
            SemanticTypeKind::Class => {
                let entity = r#type.class_entity().must();
                if entity
                    .templ
                    .get()
                    .is_some_and(|templ| templ.role.get() == TemplateRole::Specialization)
                {
                    crate::compat::cpp_try!(self.append_label_identity(entity, out));
                } else {
                    crate::compat::cpp_try!(out.append(ClassLabel(entity)));
                }
            }
            SemanticTypeKind::Enum => {
                let entity = r#type.enum_entity().must();
                crate::compat::cpp_try!(
                    out.append(
                        entity
                            .label
                            .as_cstr()
                            .map_or(b"".as_slice(), |c| c.to_bytes()),
                    )
                );
            }
            SemanticTypeKind::TemplateParameter | SemanticTypeKind::TemplateTemplateParameter => {
                crate::compat::cpp_try!(
                    out.append(
                        r#type
                            .entity
                            .get()
                            .must()
                            .name
                            .borrow()
                            .map_or(b"<parameter>".as_slice(), |n| n.spelling_cstr().to_bytes()),
                    )
                )
            }
            SemanticTypeKind::Template => {
                let entity = r#type.entity.get().must();
                crate::compat::cpp_try!(out.append(
                    if let Some(cls) = r#type.entity.get_as::<ClassEntity>() {
                        ClassLabel(cls)
                    } else {
                        entity.name.borrow().must().spelling_cstr().to_bytes()
                    },
                ));
            }
            SemanticTypeKind::Pointer => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                crate::compat::cpp_try!(out.push_back(b'*'));
                if r#type.cv & kConst != 0 {
                    crate::compat::cpp_try!(out.append(b" const"));
                }
                if r#type.cv & kVolatile != 0 {
                    crate::compat::cpp_try!(out.append(b" volatile"));
                }
            }
            SemanticTypeKind::LValueReference | SemanticTypeKind::RValueReference => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                crate::compat::cpp_try!(out.append(
                    if r#type.kind == SemanticTypeKind::LValueReference {
                        b"&"
                    } else {
                        b"&&"
                    },
                ));
            }
            SemanticTypeKind::MemberPointer => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                crate::compat::cpp_try!(out.push_back(b' '));
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.owner_type().must(),
                    out,
                    limit,
                ));
                crate::compat::cpp_try!(out.append(b"::*"));
            }
            SemanticTypeKind::Array => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                let mut suffix = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                crate::compat::cpp_try!(suffix.insert_prefix(b"["));
                crate::compat::cpp_try!(suffix.push_back(b']'));
                crate::compat::cpp_try!(out.append(suffix.as_bytes()));
            }
            SemanticTypeKind::Mode => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
            }
            SemanticTypeKind::Vector => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                let mut suffix = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                crate::compat::cpp_try!(suffix.insert_prefix(b" vector["));
                crate::compat::cpp_try!(suffix.push_back(b']'));
                crate::compat::cpp_try!(out.append(suffix.as_bytes()));
            }
            SemanticTypeKind::Complex => {
                crate::compat::cpp_try!(out.append(b"_Complex "));
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
            }
            SemanticTypeKind::BlockPointer => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                crate::compat::cpp_try!(out.append(b" block"));
            }
            SemanticTypeKind::Function => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                crate::compat::cpp_try!(out.push_back(b'('));
                let params = r#type.param_list();
                let mut i = 0usize;
                while i < params.len() && out.len() <= limit {
                    if i != 0 {
                        crate::compat::cpp_try!(out.append(b", "));
                    }
                    crate::compat::cpp_try!(self.append_type_label(params[i], out, limit));
                    i += 1;
                }
                crate::compat::cpp_try!(out.append(if r#type.variadic {
                    if !params.is_empty() {
                        b", ...)"
                    } else {
                        b"...)"
                    }
                } else {
                    b")"
                }));
            }
            SemanticTypeKind::Value => {
                if super::super::template_addresses_cpp::AddressArgument(r#type) {
                    let Some(entity) = r#type.entity.get() else {
                        crate::compat::cpp_try!(out.append(b"nullptr"));
                        return Ok(());
                    };
                    if !r#type.element_type().must().is_reference() {
                        crate::compat::cpp_try!(out.push_back(b'&'));
                    }
                    crate::compat::cpp_try!(
                        self.qualified_spelling(LinkageScope(entity.owner.get()), out)
                    );
                    crate::compat::cpp_try!(
                        out.append(
                            entity
                                .name
                                .borrow()
                                .map_or(b"".as_slice(), |n| n.spelling_cstr().to_bytes()),
                        )
                    );
                    return Ok(());
                }
                let value_type = r#type.element_type().must();
                if value_type.kind == SemanticTypeKind::Enum {
                    crate::compat::cpp_try!(out.push_back(b'('));
                    crate::compat::cpp_try!(self.append_type_label(value_type, out, limit));
                    crate::compat::cpp_try!(out.push_back(b')'));
                }
                if value_type.kind == SemanticTypeKind::Fundamental
                    && value_type.fundamental == FundamentalType::Bool
                {
                    crate::compat::cpp_try!(out.append(if r#type.bound != 0 {
                        b"true"
                    } else {
                        b"false"
                    }));
                } else if super::super::integral_arithmetic_cpp::IsSignedConstant(
                    &super::super::semantic_types_h::Constant {
                        bits: r#type.bound,
                        r#type: Some(value_type),
                    },
                ) {
                    crate::compat::cpp_try!(out.append(
                        crate::compat::cpp_try!(decimal::signed(r#type.bound as i64)).as_bytes(),
                    ));
                } else {
                    crate::compat::cpp_try!(out.append(
                        crate::compat::cpp_try!(decimal::unsigned(r#type.bound)).as_bytes(),
                    ));
                }
            }
            SemanticTypeKind::Pack => {
                let params = r#type.param_list();
                let mut i = 0usize;
                while i < params.len() && out.len() <= limit {
                    if i != 0 {
                        crate::compat::cpp_try!(out.append(b", "));
                    }
                    crate::compat::cpp_try!(self.append_type_label(params[i], out, limit));
                    i += 1;
                }
            }
            SemanticTypeKind::BoundPack => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
            }
            SemanticTypeKind::Expansion => {
                crate::compat::cpp_try!(self.append_type_label(
                    r#type.element_type().must(),
                    out,
                    limit,
                ));
                crate::compat::cpp_try!(out.append(b"..."));
            }
            _ => {}
        }
        Ok(())
    }
    pub fn append_class_label(
        &self,
        entity: &'u ClassEntity,
        out: &mut ByteString,
    ) -> Result<(), StringError> {
        if let Some(closure) = self.located_closure(entity) {
            crate::compat::cpp_try!(self.append_closure_label(entity, closure, out));
            return Ok(());
        }
        let start = out.len();
        crate::compat::cpp_try!(out.append(ClassLabel(entity)));
        let Some(facts) = entity.templ.get() else {
            return Ok(());
        };
        if facts.role.get() != TemplateRole::Specialization {
            return Ok(());
        }
        crate::compat::cpp_try!(out.push_back(b'<'));
        for (i, &arg) in facts.argument_types().unwrap_or(&[]).iter().enumerate() {
            if i != 0 {
                crate::compat::cpp_try!(out.append(b", "));
            }
            crate::compat::cpp_try!(self.append_type_label(
                arg.must(),
                out,
                start.wrapping_add(kLabelLimit),
            ));
        }
        crate::compat::cpp_try!(out.push_back(b'>'));
        if out.len().wrapping_sub(start) <= kLabelLimit {
            return Ok(());
        }
        crate::compat::cpp_try!(out.resize(start, 0));
        crate::compat::cpp_try!(out.append(ClassLabel(entity)));
        crate::compat::cpp_try!(out.push_back(b'<'));
        crate::compat::cpp_try!(self.append_label_identity(entity, out));
        crate::compat::cpp_try!(out.push_back(b'>'));
        Ok(())
    }
    pub fn located_closure(&self, entity: &'u ClassEntity) -> Option<&'u ClosureFacts> {
        if !entity.base.name.is_null() {
            return None;
        }
        let facts = self.unit_graph().closure_facts_ref(ptr::from_ref(entity))?;
        if !facts.enclosing.is_null() {
            Some(facts)
        } else {
            None
        }
    }
    pub fn closure_prefix(
        &self,
        facts: &'u ClosureFacts,
        out: &mut ByteString,
    ) -> Result<(), StringError> {
        let enclosing = facts.enclosing.get().must();
        let owner = enclosing.base.owner.get();
        let outer = owner
            .filter(|owner| owner.kind == ScopeKind::Class)
            .and_then(|owner| owner.entity.get_as::<ClassEntity>());
        if let Some(outer) = outer
            && self
                .unit_graph()
                .closure_call(ptr::from_ref(outer))
                .is_some_and(|call| ptr::eq(call, enclosing))
        {
            crate::compat::cpp_try!(
                out.append(crate::compat::cpp_try!(self.class_spelling(outer)).as_bytes())
            );
            crate::compat::cpp_try!(out.append(b"__"));
            return Ok(());
        }
        self.qualified_spelling(LinkageScope(owner), out)
    }
    #[inline(never)]
    pub fn append_closure_label(
        &self,
        entity: &'u ClassEntity,
        facts: &'u ClosureFacts,
        out: &mut ByteString,
    ) -> Result<(), StringError> {
        let function = facts.enclosing.get().must();
        let owner = function.base.owner.get();
        crate::compat::cpp_try!(out.append(b"__lambda_"));
        if let Some(owner_scope) = owner
            && owner_scope.kind == ScopeKind::Class
            && let Some(owner_cls) = owner_scope.entity.get_as::<ClassEntity>()
            && self
                .unit_graph()
                .closure_call(ptr::from_ref(owner_cls))
                .is_some_and(|call| ptr::eq(call, function))
        {
            crate::compat::cpp_try!(out.append(b"nested"));
        } else {
            crate::compat::cpp_try!(self.qualified_spelling(LinkageScope(owner), out));
            let label = if let Some(label) = function.label.as_cstr() {
                label.to_bytes()
            } else {
                function
                    .base
                    .name
                    .borrow()
                    .must()
                    .spelling_cstr()
                    .to_bytes()
            };
            crate::compat::cpp_try!(AppendIdentifierSpelling(label, out));
        }
        let clause = crate::compat::cpp_try!(decimal::unsigned(facts.clause_token.get() as u64));
        let mut suffix = crate::compat::cpp_try!(ByteString::concat(b"_t", clause.as_bytes()));
        crate::compat::cpp_try!(suffix.append(b"_"));
        let body = crate::compat::cpp_try!(decimal::unsigned(facts.body_token.get() as u64));
        crate::compat::cpp_try!(suffix.append(body.as_bytes()));
        crate::compat::cpp_try!(out.append(suffix.as_bytes()));
        if entity.local_discriminator.get() != 0 {
            let number = crate::compat::cpp_try!(decimal::unsigned(
                entity.local_discriminator.get() as u64,
            ));
            let suffix = crate::compat::cpp_try!(ByteString::concat(b"_n", number.as_bytes()));
            crate::compat::cpp_try!(out.append(suffix.as_bytes()));
        }
        Ok(())
    }
    pub fn owner_spelling(
        &self,
        entity: &'u ClassEntity,
        out: &mut ByteString,
    ) -> Result<(), StringError> {
        if let Some(closure) = self.located_closure(entity) {
            self.closure_prefix(closure, out)
        } else {
            self.qualified_spelling(entity.base.owner.get(), out)
        }
    }
    pub fn append_label_identity(
        &self,
        entity: &'u ClassEntity,
        out: &mut ByteString,
    ) -> Result<(), StringError> {
        let mut ordinal = self.label_identities_.find(ptr::from_ref(entity).cast());
        if ordinal == PointerMap::kMissing {
            ordinal = (self.label_identities_.size() as u32).wrapping_add(1);
            crate::compat::cpp_try!(
                self.label_identities_
                    .set(ptr::from_ref(entity).cast(), ordinal)
            );
        }
        crate::compat::cpp_try!(out.append(b"__cppgm_class_template_identity_"));
        crate::compat::cpp_try!(
            out.append(crate::compat::cpp_try!(decimal::unsigned(ordinal as u64)).as_bytes())
        );
        Ok(())
    }
    #[inline(never)]
    pub fn qualified_spelling(
        &self,
        scope: Option<&'u Scope>,
        out: &mut ByteString,
    ) -> Result<(), StringError> {
        let Some(scope) = scope else {
            return Ok(());
        };
        if scope.parent.is_null() {
            return Ok(());
        }
        if scope.kind == ScopeKind::Namespace {
            crate::compat::cpp_try!(self.qualified_spelling(scope.parent.get(), out));
            crate::compat::cpp_try!(out.append(NamespaceSpelling(scope)));
            crate::compat::cpp_try!(out.append(b"__"));
            return Ok(());
        }
        if scope.kind != ScopeKind::Class || scope.entity.is_null() {
            return Ok(());
        }
        let index = self.class_spelling_index_.find(ptr::from_ref(scope).cast());
        if index != PointerMap::kMissing {
            let spellings = self.class_spellings_.try_borrow().must();
            crate::compat::cpp_try!(out.append(spellings[index as usize].as_bytes()));
            return Ok(());
        }
        let start = out.len();
        let cls = scope.entity.get_as::<ClassEntity>().must();
        crate::compat::cpp_try!(self.owner_spelling(cls, out));
        let mut label = ByteString::new();
        crate::compat::cpp_try!(self.append_class_label(cls, &mut label));
        crate::compat::cpp_try!(AppendIdentifierSpelling(label.as_bytes(), out));
        crate::compat::cpp_try!(out.append(b"__"));
        let next_index = self.class_spellings_.try_borrow().must().len() as u32;
        crate::compat::cpp_try!(
            self.class_spelling_index_
                .set(ptr::from_ref(scope).cast(), next_index)
        );
        let suffix = crate::compat::cpp_try!(ByteString::from_bytes(&out.as_bytes()[start..]));
        crate::compat::cpp_try!(vector::push(
            &mut self.class_spellings_.try_borrow_mut().must(),
            suffix,
        ));
        Ok(())
    }
    #[inline(never)]
    pub fn function_spelling(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<ByteString, StringError> {
        if function.builtin.get() == BuiltinFunction::Library {
            return LibraryName(function);
        }
        if function.builtin.get() != BuiltinFunction::None
            || (function.c_linkage.get()
                && !function.overloadable().get()
                && !function.internal_linkage.get())
        {
            return ByteString::from_bytes(
                function
                    .base
                    .name
                    .borrow()
                    .must()
                    .spelling_cstr()
                    .to_bytes(),
            );
        }
        let mut spelling = ByteString::new();
        crate::compat::cpp_try!(
            self.qualified_spelling(LinkageScope(function.base.owner.get()), &mut spelling)
        );
        let label = if let Some(label) = function.label.as_cstr() {
            label.to_bytes()
        } else {
            function
                .base
                .name
                .borrow()
                .must()
                .spelling_cstr()
                .to_bytes()
        };
        crate::compat::cpp_try!(AppendIdentifierSpelling(label, &mut spelling));
        let ordinal = crate::compat::cpp_try!(self.overload_ordinal(function));
        if ordinal > 1 {
            let number = crate::compat::cpp_try!(decimal::unsigned(ordinal as u64));
            let suffix = crate::compat::cpp_try!(ByteString::concat(b"__ov", number.as_bytes()));
            crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
        }
        Ok(spelling)
    }
    #[inline(never)]
    pub fn class_spelling(&self, entity: &'u ClassEntity) -> Result<ByteString, StringError> {
        let mut spelling = ByteString::new();
        crate::compat::cpp_try!(self.owner_spelling(entity, &mut spelling));
        let mut label = ByteString::new();
        crate::compat::cpp_try!(self.append_class_label(entity, &mut label));
        crate::compat::cpp_try!(AppendIdentifierSpelling(label.as_bytes(), &mut spelling));
        Ok(spelling)
    }
    pub fn overload_ordinal(&self, function: &'u FunctionEntity) -> Result<u32, BadAlloc> {
        let known = self.overload_ordinals_.find(ptr::from_ref(function).cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let mut total = 0u32;
        let entry = self.unit_graph().names.find(
            function.base.owner.get().must(),
            function.base.name.borrow().must(),
        );
        let mut node = entry
            .and_then(|entry| entry.functions)
            .map(ArenaNode::as_ref);
        while let Some(current) = node {
            total = total.wrapping_add(u32::from(
                current.binding.get().must().entity.get().must().owner.ptr()
                    == function.base.owner.ptr(),
            ));
            node = current.next.get();
        }
        let mut position = 0u32;
        let mut node = entry
            .and_then(|entry| entry.functions)
            .map(ArenaNode::as_ref);
        while let Some(current) = node {
            let entity = current.binding.get().must().entity.get().must();
            if entity.owner.ptr() == function.base.owner.ptr() {
                crate::compat::cpp_try!(
                    self.overload_ordinals_
                        .set(ptr::from_ref(entity).cast(), total.wrapping_sub(position),)
                );
                position = position.wrapping_add(1);
            }
            node = current.next.get();
        }
        let ordinal = self.overload_ordinals_.find(ptr::from_ref(function).cast());
        if ordinal != PointerMap::kMissing {
            return Ok(ordinal);
        }
        crate::compat::cpp_try!(
            self.overload_ordinals_
                .set(ptr::from_ref(function).cast(), 1)
        );
        Ok(1)
    }
}
pub(super) fn LibraryName(function: &FunctionEntity) -> Result<ByteString, StringError> {
    ByteString::from_bytes(
        function
            .base
            .name
            .borrow()
            .must()
            .spelling_suffix_cstr(10)
            .to_bytes(),
    )
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn abi_scope(&self, scope: Option<&'u Scope>) -> Result<AbiNode, SymbolFailure> {
        let Some(scope) = scope else {
            return Ok(ABI_NONE);
        };
        let Some(parent_scope) = scope.parent.get() else {
            return Ok(ABI_NONE);
        };
        match scope.kind {
            ScopeKind::Namespace => {
                let spelling = NamespaceSpelling(scope);
                if parent_scope.parent.is_null() && spelling == b"std" {
                    return Ok(crate::compat::cpp_try!(self.abi_graph_.std_scope()));
                }
                let parent = crate::compat::cpp_try!(self.abi_scope(Some(parent_scope)));
                let unqualified = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
                let base = self.abi_scratch_.len();
                let count =
                    crate::compat::cpp_try!(self.push_abi_tags(ptr::from_ref(scope).cast()));
                let name = if count == 0 {
                    crate::compat::cpp_try!(self.abi_graph_.name(
                        parent,
                        unqualified,
                        AbiItems::Caller(&[]),
                        0,
                        false,
                    ))
                } else {
                    crate::compat::cpp_try!(
                        self.abi_scratch_
                            .with_range(base..base + count as usize, |tags| self
                                .abi_graph_
                                .tagged_namespace(parent, unqualified, tags),)
                    )
                };
                self.abi_scratch_.truncate(base);
                Ok(name)
            }
            ScopeKind::Class | ScopeKind::Enum => {
                if scope.kind == ScopeKind::Class {
                    return self.class_name(scope.entity.get_as::<ClassEntity>().must());
                }
                let entity = scope.entity.get().must();
                let name = crate::compat::cpp_try!(self.type_unqualified_name(entity));
                let parent = crate::compat::cpp_try!(self.abi_scope(entity.owner.get()));
                Ok(crate::compat::cpp_try!(self.abi_graph_.name(
                    parent,
                    name,
                    AbiItems::Caller(&[]),
                    0,
                    false,
                )))
            }
            ScopeKind::Block | ScopeKind::Function => {
                let mut function = Some(scope);
                while let Some(cur) = function
                    && cur.kind != ScopeKind::Function
                {
                    function = cur.parent.get();
                }
                let Some(enclosing) =
                    function.and_then(|scope| scope.entity.get_as::<FunctionEntity>())
                else {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        0,
                        c"a local entity's name is outside the procedural lowering slice",
                    ))
                    .into());
                };
                if IsMain(enclosing, enclosing.base.name.borrow()) || enclosing.c_linkage.get() {
                    let spelling = crate::compat::cpp_try!(ByteString::from_bytes(
                        enclosing
                            .base
                            .name
                            .borrow()
                            .must()
                            .spelling_cstr()
                            .to_bytes(),
                    ));
                    let length = crate::compat::cpp_try!(decimal::unsigned(spelling.len() as u64));
                    let mut raw =
                        crate::compat::cpp_try!(ByteString::concat(b"Z", length.as_bytes()));
                    crate::compat::cpp_try!(raw.append(spelling.as_bytes()));
                    crate::compat::cpp_try!(raw.append(b"E"));
                    let text = crate::compat::cpp_try!(self.abi_graph_.string(raw.as_bytes()));
                    return Ok(crate::compat::cpp_try!(
                        self.abi_graph_.raw_function_scope(text)
                    ));
                }
                for i in 0..self.0.encodings_underway_.len() {
                    let underway = self.0.encodings_underway_.at(i);
                    if ptr::eq(underway.function, enclosing) {
                        return Ok(crate::compat::cpp_try!(
                            self.abi_graph_.function_scope(underway.underived, 0)
                        ));
                    }
                }
                let encoding = crate::compat::cpp_try!(
                    self.function_encoding(enclosing, EntryVariant::Complete)
                );
                Ok(crate::compat::cpp_try!(
                    self.abi_graph_.function_scope(encoding, 0)
                ))
            }
            _ => Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a local entity's name is outside the procedural lowering slice",
            ))
            .into()),
        }
    }
    pub fn push_abi_tags(&self, owner: *const c_void) -> Result<u32, SymbolFailure> {
        let tags = if self.unit_graph().has_abi_tags() {
            self.unit_graph().abi_tags_slice(owner)
        } else {
            None
        };
        let Some(tags) = tags else {
            return Ok(0);
        };
        for &tag in tags {
            let node = crate::compat::cpp_try!(self.abi_graph_.string(tag.as_c_str().to_bytes()));
            crate::compat::cpp_try!(self.abi_scratch_.push(node));
        }
        Ok(tags.len() as u32)
    }
    #[inline(never)]
    pub fn tagged_name(
        &self,
        scope: AbiNode,
        unqualified: AbiNode,
        owner: *const c_void,
        discriminator: u32,
        internal_linkage: bool,
    ) -> Result<AbiNode, SymbolFailure> {
        let base = self.abi_scratch_.len();
        let count = crate::compat::cpp_try!(self.push_abi_tags(owner));
        let name = crate::compat::cpp_try!(self.abi_scratch_.with_range(
            base..base + count as usize,
            |tags| {
                self.abi_graph_.name(
                    scope,
                    unqualified,
                    AbiItems::Caller(tags),
                    discriminator,
                    internal_linkage,
                )
            },
        ));
        self.abi_scratch_.truncate(base);
        Ok(name)
    }
    #[inline(never)]
    pub fn with_implicit_tags(
        &self,
        entity: AbiNode,
        r#type: &'u SemanticType,
    ) -> Result<AbiNode, SymbolFailure> {
        if !self.unit_graph().has_abi_tags() {
            return Ok(entity);
        }
        self.abi_type_tags_.clear();
        let ty = crate::compat::cpp_try!(self.abi_type(r#type));
        crate::compat::cpp_try!(self.abi_graph_.collect_tags(ty, &self.abi_type_tags_, true));
        if self.abi_type_tags_.is_empty() {
            return Ok(entity);
        }
        self.abi_used_tags_.clear();
        crate::compat::cpp_try!(
            self.abi_graph_
                .collect_tags(entity, &self.abi_used_tags_, true)
        );
        self.abi_type_tags_.with_mut(|tags| {
            crate::compat::sort::sort(tags, |a, b| a < b);
            tags.dedup();
        });
        self.abi_used_tags_.with_mut(|tags| {
            crate::compat::sort::sort(tags, |a, b| a < b);
        });
        let mut added = 0;
        let mut u = 0;
        for t in 0..self.abi_type_tags_.len() {
            while u < self.abi_used_tags_.len()
                && self.abi_used_tags_.at(u) < self.abi_type_tags_.at(t)
            {
                u += 1;
            }
            if u == self.abi_used_tags_.len()
                || self.abi_used_tags_.at(u) != self.abi_type_tags_.at(t)
            {
                let stored = self.abi_type_tags_.at(t);
                self.abi_type_tags_.set_at(added, stored);
                added += 1;
            }
        }
        if added == 0 {
            return Ok(entity);
        }
        let data = self.abi_graph_.node(entity);
        let derived;
        if data.kind != ABI_NODE_FUNCTION_ENCODING {
            derived = crate::compat::cpp_try!(self.abi_type_tags_.with_range(..added, |tags| {
                self.abi_graph_.with_tags(entity, AbiItems::Caller(tags))
            }));
        } else {
            let name = crate::compat::cpp_try!(self.abi_type_tags_.with_range(..added, |tags| {
                self.abi_graph_.with_tags(data.a, AbiItems::Caller(tags))
            }));
            let base = self.abi_scratch_.len();
            crate::compat::cpp_try!(
                self.abi_graph_
                    .with_graph(|g| self.abi_scratch_.insert_copy(g.list(entity)))
            );
            derived = crate::compat::cpp_try!(self.abi_scratch_.with_range(
                base..base + data.list_size as usize,
                |params| {
                    self.abi_graph_.function_encoding(
                        name,
                        data.b,
                        params,
                        data.flags & ABI_FLAG_VARIADIC != 0,
                        data.code as u32,
                    )
                },
            ));
            self.abi_scratch_.truncate(base);
        }
        crate::compat::cpp_try!(self.abi_graph_.note_implicit_tags(derived, entity));
        Ok(derived)
    }
    pub fn abi_type(&self, r#type: &'u SemanticType) -> Result<AbiNode, SymbolFailure> {
        let bare = r#type.unqualified_type();
        let facts = bare.class_entity().and_then(|cls| cls.templ.get());
        let shared = !self.abi_bound_pattern_.get()
            && (bare.kind == SemanticTypeKind::Function
                || bare.kind == SemanticTypeKind::MemberPointer
                || facts.is_some_and(|facts| {
                    facts.role.get() == TemplateRole::Specialization
                        || facts.role.get() == TemplateRole::Template
                }));
        if !shared {
            return self.abi_type_node(r#type);
        }
        let known = self.abi_types_.find(ptr::from_ref(r#type).cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let saved = self.abi_level_dependent_.get();
        self.abi_level_dependent_.set(false);
        let node = crate::compat::cpp_try!(self.abi_type_node(r#type));
        if !self.abi_level_dependent_.get() {
            crate::compat::cpp_try!(self.abi_types_.set(ptr::from_ref(r#type).cast(), node));
        }
        self.abi_level_dependent_
            .set(self.abi_level_dependent_.get() || saved);
        Ok(node)
    }
    pub fn own_level(&self, parameter: &'u TemplateParameterEntity) -> u32 {
        if self.abi_bound_pattern_.get() {
            self.abi_own_level_
                .get()
                .wrapping_add(parameter.depth.get() as u32)
        } else {
            0
        }
    }
    pub fn abi_type_node(&self, r#type: &'u SemanticType) -> Result<AbiNode, SymbolFailure> {
        let bare = r#type.unqualified_type();
        let mut node = match bare.kind {
            SemanticTypeKind::Fundamental => {
                crate::compat::cpp_try!(self.abi_graph_.builtin(BuiltinKind(bare.fundamental)))
            }
            SemanticTypeKind::BlockPointer => {
                let name = crate::compat::cpp_try!(self.abi_graph_.string(b"block_pointer"));
                let ty = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.vendor_qualified(ty, name))
            }
            SemanticTypeKind::Complex => {
                let ty = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.complex_pair(ty))
            }
            SemanticTypeKind::Class => {
                if let Some(aliased) = self.analyzer().aliased_of(bare) {
                    crate::compat::cpp_try!(self.abi_type(aliased))
                } else {
                    crate::compat::cpp_try!(self.class_name(bare.class_entity().must()))
                }
            }
            SemanticTypeKind::Enum => {
                let entity = bare.entity.get().must();
                let name = crate::compat::cpp_try!(self.type_unqualified_name(entity));
                let scope = crate::compat::cpp_try!(self.abi_scope(entity.owner.get()));
                crate::compat::cpp_try!(self.tagged_name(
                    scope,
                    name,
                    ptr::from_ref(entity).cast(),
                    0,
                    false,
                ))
            }
            SemanticTypeKind::TemplateParameter => {
                crate::compat::cpp_try!(self.abi_template_parameter(bare))
            }
            SemanticTypeKind::BoundPack => {
                let parameter = bare.entity.get_as::<TemplateParameterEntity>().must();
                let level = bare.bound as u32;
                if parameter.non_type.get() {
                    let operand = crate::compat::cpp_try!(self.abi_graph_.template_param(
                        parameter.index.get() as u32,
                        false,
                        level,
                        0,
                    ));
                    crate::compat::cpp_try!(self.abi_graph_.expression_argument(operand))
                } else {
                    crate::compat::cpp_try!(self.abi_graph_.template_param(
                        parameter.index.get() as u32,
                        true,
                        level,
                        if parameter.template_template.get() {
                            3
                        } else {
                            1
                        },
                    ))
                }
            }
            SemanticTypeKind::Pointer => {
                let ty = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.pointer(ty))
            }
            SemanticTypeKind::LValueReference => {
                let ty = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.lvalue_reference(ty))
            }
            SemanticTypeKind::RValueReference => {
                let ty = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.rvalue_reference(ty))
            }
            SemanticTypeKind::MemberPointer => {
                let element = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                let owner = crate::compat::cpp_try!(self.abi_type(bare.owner_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.member_pointer(owner, element))
            }
            SemanticTypeKind::Mode => {
                crate::compat::cpp_try!(self.abi_type(bare.element_type().must()))
            }
            SemanticTypeKind::Vector => {
                let element = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.array(
                    element,
                    ABI_ARRAY_BOUND_VECTOR,
                    bare.bound as i64,
                    ABI_NONE,
                ))
            }
            SemanticTypeKind::Array => {
                crate::compat::cpp_try!(self.abi_array_type(bare))
            }
            SemanticTypeKind::Function => {
                let result = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                let base = self.abi_scratch_.len();
                for &parameter in bare.param_list() {
                    let param = crate::compat::cpp_try!(self.abi_type(parameter));
                    crate::compat::cpp_try!(self.abi_scratch_.push(param));
                }
                let mut qualifiers = 0;
                if bare.function_cv & kConst != 0 {
                    qualifiers |= ABI_QUALIFIER_CONST.0 as u32;
                }
                if bare.function_cv & kVolatile != 0 {
                    qualifiers |= ABI_QUALIFIER_VOLATILE.0 as u32;
                }
                if bare.r#ref == RefQualifier::LValue {
                    qualifiers |= ABI_QUALIFIER_LVALUE_REF.0 as u32;
                } else if bare.r#ref == RefQualifier::RValue {
                    qualifiers |= ABI_QUALIFIER_RVALUE_REF.0 as u32;
                }
                let exception = if let Some(owner) = bare.owner_type()
                    && !bare.is_nothrow_function()
                {
                    crate::compat::cpp_try!(self.placeholder_expression(
                        owner.entity.get_as::<TemplateParameterEntity>().must(),
                    ))
                } else {
                    ABI_NONE
                };
                let node = crate::compat::cpp_try!(self.abi_scratch_.with_range(
                    base..base + bare.param_count() as usize,
                    |params| {
                        self.abi_graph_.function_type(
                            result,
                            params,
                            bare.variadic,
                            qualifiers,
                            bare.is_nothrow_function(),
                            exception,
                        )
                    },
                ));
                self.abi_scratch_.truncate(base);
                node
            }
            SemanticTypeKind::Value => {
                if ClassTemplateValue(bare) {
                    let expression = self.aggregate_argument_expression(bare)?;
                    if self.abi_graph_.kind(expression) == ABI_NODE_LITERAL {
                        expression
                    } else {
                        self.abi_graph_.expression_argument(expression)?
                    }
                } else if super::super::template_addresses_cpp::AddressArgument(bare)
                    && !bare.entity.is_null()
                {
                    if SubobjectOf(bare).is_some() {
                        let expression = self.aggregate_address_expression(bare)?;
                        self.abi_graph_.expression_argument(expression)?
                    } else {
                        let entity = if let Some(function) = bare.entity.get_as::<FunctionEntity>()
                        {
                            self.function_encoding(function, EntryVariant::Complete)?
                        } else {
                            self.address_argument_variable(
                                bare.entity.get_as::<VariableEntity>().must(),
                            )?
                        };
                        self.abi_graph_
                            .entity_argument(entity, !bare.element_type().must().is_reference())?
                    }
                } else {
                    self.abi_literal(bare.element_type().must(), bare.bound)?
                }
            }
            SemanticTypeKind::Template => {
                let entity = bare.entity.get().must();
                let spelling = entity.name.borrow().must().spelling_cstr().to_bytes();
                let name = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
                let scope = crate::compat::cpp_try!(self.abi_scope(entity.owner.get()));
                crate::compat::cpp_try!(self.abi_graph_.name(
                    scope,
                    name,
                    AbiItems::Caller(&[]),
                    0,
                    false,
                ))
            }
            SemanticTypeKind::TemplateTemplateParameter => {
                let parameter = bare.entity.get_as::<TemplateParameterEntity>().must();
                if let Some(qualifier) = parameter.qualifier.get() {
                    let spelling = parameter
                        .base
                        .name
                        .borrow()
                        .must()
                        .spelling_cstr()
                        .to_bytes();
                    let name = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
                    let qualifier = crate::compat::cpp_try!(self.abi_type(qualifier));
                    crate::compat::cpp_try!(self.abi_graph_.name(
                        qualifier,
                        name,
                        AbiItems::Caller(&[]),
                        0,
                        false,
                    ))
                } else {
                    crate::compat::cpp_try!(self.abi_graph_.template_param(
                        parameter.index.get() as u32,
                        true,
                        self.own_level(parameter),
                        if parameter.pack.get() { 3 } else { 2 },
                    ))
                }
            }
            SemanticTypeKind::Pack => {
                let base = self.abi_scratch_.len();
                for &parameter in bare.param_list() {
                    let element = crate::compat::cpp_try!(self.abi_type(parameter));
                    crate::compat::cpp_try!(self.abi_scratch_.push(element));
                }
                let node = crate::compat::cpp_try!(
                    self.abi_scratch_
                        .with_range(base..base + bare.param_count() as usize, |items| self
                            .abi_graph_
                            .argument_pack(items),)
                );
                self.abi_scratch_.truncate(base);
                node
            }
            SemanticTypeKind::Expansion => {
                let pattern = bare.element_type().must();
                let parameter = if pattern.kind == SemanticTypeKind::TemplateParameter {
                    pattern.entity.get_as::<TemplateParameterEntity>()
                } else {
                    None
                };
                let bound = !self.abi_bound_pattern_.get() && NamesBoundPack(pattern);
                self.abi_bound_pattern_
                    .set(self.abi_bound_pattern_.get() || bound);
                self.abi_level_dependent_
                    .set(self.abi_level_dependent_.get() || bound);
                let operand = match parameter {
                    None => ABI_NONE,
                    Some(parameter) if !parameter.non_type.get() => ABI_NONE,
                    Some(parameter) if parameter.expression.is_null() => {
                        crate::compat::cpp_try!(self.abi_graph_.template_param(
                            parameter.index.get() as u32,
                            false,
                            self.own_level(parameter),
                            0,
                        ))
                    }
                    Some(parameter) => {
                        crate::compat::cpp_try!(self.placeholder_expression(parameter))
                    }
                };
                let node = if operand != ABI_NONE {
                    let operation = crate::compat::cpp_try!(self.abi_graph_.operation(
                        abi_pack_operation_code(b's' as i8, b'p' as i8),
                        std::slice::from_ref(&operand),
                        false,
                    ));
                    crate::compat::cpp_try!(self.abi_graph_.expression_argument(operation))
                } else {
                    let ty = crate::compat::cpp_try!(self.abi_type(pattern));
                    crate::compat::cpp_try!(self.abi_graph_.pack_expansion(ty))
                };
                self.abi_bound_pattern_
                    .set(self.abi_bound_pattern_.get() && !bound);
                node
            }
            _ => {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    0,
                    c"a type outside the procedural lowering slice",
                ))
                .into());
            }
        };
        if r#type.cv & kAtomic != 0 {
            let qualifier = crate::compat::cpp_try!(self.abi_graph_.string(b"_Atomic"));
            node = crate::compat::cpp_try!(self.abi_graph_.vendor_qualified(node, qualifier));
        }
        let mut cv = 0;
        if r#type.cv & kConst != 0 {
            cv |= ABI_QUALIFIER_CONST.0 as u32;
        }
        if r#type.cv & kVolatile != 0 {
            cv |= ABI_QUALIFIER_VOLATILE.0 as u32;
        }
        Ok(if cv != 0 {
            crate::compat::cpp_try!(self.abi_graph_.qualified(node, cv))
        } else {
            node
        })
    }

    fn abi_array_type(&self, bare: &'u SemanticType) -> Result<AbiNode, SymbolFailure> {
        Ok({
            let bound = if let Some(owner) = bare.owner_type()
                && BoundParameter(bare).is_none()
            {
                crate::compat::cpp_try!(self.placeholder_expression(
                    owner.entity.get_as::<TemplateParameterEntity>().must(),
                ))
            } else {
                ABI_NONE
            };
            if let Some(parameter) = BoundParameter(bare) {
                let param = crate::compat::cpp_try!(self.abi_graph_.template_param(
                    parameter.index.get() as u32,
                    true,
                    0,
                    0,
                ));
                let element = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.array(
                    element,
                    ABI_ARRAY_BOUND_EXPRESSION,
                    0,
                    param,
                ))
            } else if bound != ABI_NONE {
                let element = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.array(
                    element,
                    ABI_ARRAY_BOUND_EXPRESSION,
                    0,
                    bound,
                ))
            } else {
                let element = crate::compat::cpp_try!(self.abi_type(bare.element_type().must()));
                crate::compat::cpp_try!(self.abi_graph_.array(
                    element,
                    if bare.has_array_bound() {
                        ABI_ARRAY_BOUND_VALUE
                    } else {
                        ABI_ARRAY_BOUND_NONE
                    },
                    bare.bound as i64,
                    ABI_NONE,
                ))
            }
        })
    }

    fn abi_template_parameter(&self, bare: &'u SemanticType) -> Result<AbiNode, SymbolFailure> {
        Ok({
            let parameter = bare.entity.get_as::<TemplateParameterEntity>().must();
            let placeholder = if !parameter.expression.is_null() {
                crate::compat::cpp_try!(self.placeholder_type(parameter))
            } else {
                ABI_NONE
            };
            if self.has_analyzer()
                && self
                    .analyzer()
                    .auto_placeholder_ref()
                    .is_some_and(|p| ptr::eq(bare, p))
            {
                crate::compat::cpp_try!(self.abi_graph_.builtin(ABI_BUILTIN_TYPE_AUTO))
            } else if self.has_analyzer()
                && self
                    .analyzer()
                    .decltype_auto_placeholder_ref()
                    .is_some_and(|p| ptr::eq(bare, p))
            {
                crate::compat::cpp_try!(self.abi_graph_.builtin(ABI_BUILTIN_TYPE_DECLTYPE_AUTO))
            } else if placeholder != ABI_NONE {
                placeholder
            } else if let Some(qualifier) = parameter.qualifier.get() {
                let spelling = parameter
                    .base
                    .name
                    .borrow()
                    .must()
                    .spelling_cstr()
                    .to_bytes();
                let name = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
                let scope = crate::compat::cpp_try!(self.abi_type(qualifier));
                crate::compat::cpp_try!(self.abi_graph_.name(
                    scope,
                    name,
                    AbiItems::Caller(&[]),
                    0,
                    false,
                ))
            } else if parameter.non_type.get() {
                let operand = crate::compat::cpp_try!(self.abi_graph_.template_param(
                    parameter.index.get() as u32,
                    false,
                    self.own_level(parameter),
                    0,
                ));
                crate::compat::cpp_try!(self.abi_graph_.expression_argument(operand))
            } else {
                crate::compat::cpp_try!(self.abi_graph_.template_param(
                    parameter.index.get() as u32,
                    true,
                    self.own_level(parameter),
                    u32::from(parameter.pack.get()),
                ))
            }
        })
    }
    pub fn abi_literal(
        &self,
        r#type: &'u SemanticType,
        mut bits: u64,
    ) -> Result<AbiNode, SymbolFailure> {
        let mut kind =
            super::super::integral_arithmetic_h::IntegralKind::new(0, false, false, false);
        let unsigned_value = r#type.unqualified_type().kind == SemanticTypeKind::Enum
            && super::super::integral_arithmetic_cpp::IntegralKindOf(r#type, &mut kind)
            && !kind.is_signed;
        if unsigned_value && kind.bits < 64 {
            bits &= (1u64 << kind.bits) - 1;
        }
        let ty = crate::compat::cpp_try!(self.abi_type(r#type));
        Ok(crate::compat::cpp_try!(self.abi_graph_.literal(
            ty,
            bits as i64,
            unsigned_value,
        )))
    }
    pub fn type_unqualified_name(&self, entity: &'u Entity) -> Result<AbiNode, SymbolFailure> {
        if let Some(name) = entity.name.borrow() {
            let spelling = name.spelling_cstr().to_bytes();
            return Ok(crate::compat::cpp_try!(self.abi_graph_.string(spelling)));
        }
        if let Some(closure) = entity_as_class(entity)
            && let Some(lambda) = self.closure_call(closure)
        {
            if !self.numbered_closure(closure) {
                return self.anonymous_name(entity);
            }
            let call = lambda.base.r#type.get().must().canonical_type();
            let base = self.abi_scratch_.len();
            let facts = self.unit_graph().closure_facts_ref(ptr::from_ref(closure));
            let explicit_parameters = if let Some(facts) = facts
                && let Some(lambda_expr) = facts.lambda.get()
            {
                lambda_expr.explicit_template_parameter_count
            } else {
                0
            };
            if explicit_parameters != 0 {
                let head = head_ref(lambda).must();
                for i in 0..explicit_parameters {
                    let declaration = self.declaration_node(head.parameter_list()[i as usize])?;
                    self.abi_scratch_.push(declaration)?;
                }
            }
            for &param in call.param_list() {
                let parameter = crate::compat::cpp_try!(self.abi_type(param));
                crate::compat::cpp_try!(self.abi_scratch_.push(parameter));
            }
            let numbering = if self.object_mode_.get() { facts } else { None };
            let number = match numbering {
                None => closure.local_discriminator.get(),
                Some(numbering) if !numbering.context.is_null() => numbering.context_number.get(),
                Some(numbering) => numbering.closure_number.get(),
            };
            let name = crate::compat::cpp_try!(self.abi_scratch_.with_range(base.., |sig| {
                self.abi_graph_.closure_name(
                    sig,
                    number as u32,
                    numbering.is_some() && call.variadic,
                    explicit_parameters,
                )
            }));
            self.abi_scratch_.truncate(base);
            return Ok(name);
        }
        let owner = entity.owner.get();
        if let Some(owner) = owner
            && owner.kind == ScopeKind::Class
        {
            return if crate::compat::cpp_try!(self.visible_type(owner.entity.get().must())) {
                let ordinal = crate::compat::cpp_try!(self.unnamed_ordinal(entity));
                Ok(crate::compat::cpp_try!(
                    self.abi_graph_.unnamed_type_name(ordinal)
                ))
            } else {
                self.anonymous_name(entity)
            };
        }
        let local = self
            .unit_graph()
            .unnamed_local_ordinal(ptr::from_ref(entity));
        if local != PointerMap::kMissing && crate::compat::cpp_try!(self.visible_type(entity)) {
            return Ok(crate::compat::cpp_try!(
                self.abi_graph_.unnamed_type_name(local)
            ));
        }
        self.anonymous_name(entity)
    }
    pub fn closure_context_scope(
        &self,
        closure: &'u ClassEntity,
        scope: AbiNode,
    ) -> Result<AbiNode, SymbolFailure> {
        let Some(facts) = self.unit_graph().closure_facts_ref(ptr::from_ref(closure)) else {
            return Ok(scope);
        };
        let Some(context) = facts.context.get() else {
            return Ok(scope);
        };
        if context.kind() == EntityKind::Variable {
            let spelling = context.name.borrow().must().spelling_cstr().to_bytes();
            let member = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
            return Ok(crate::compat::cpp_try!(
                self.abi_graph_.data_member_prefix(scope, member)
            ));
        }
        let function = facts.context.get_as::<FunctionEntity>().must();
        let encoding =
            crate::compat::cpp_try!(self.function_encoding(function, EntryVariant::Complete));
        Ok(crate::compat::cpp_try!(
            self.abi_graph_.function_scope(
                encoding,
                function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .param_count()
                    .wrapping_sub(facts.default_argument.get()),
            )
        ))
    }
    pub fn unnamed_ordinal(&self, entity: &'u Entity) -> Result<u32, SymbolFailure> {
        let mut ordinal = self.unnamed_ordinals_.find(ptr::from_ref(entity).cast());
        if ordinal != PointerMap::kMissing {
            return Ok(ordinal);
        }
        let mut next = 0u32;
        let mut binding = entity.owner.get().must().bindings.get();
        while let Some(current) = binding {
            if current.kind == BindingKind::Type
                && let Some(ty) = current.entity.get()
                && ty.name.is_null()
                && ty.owner.ptr() == entity.owner.ptr()
                && (ty.kind() == EntityKind::Class || ty.kind() == EntityKind::Enum)
                && self.unnamed_ordinals_.find(ptr::from_ref(ty).cast()) == PointerMap::kMissing
            {
                let old = next;
                next = next.wrapping_add(1);
                crate::compat::cpp_try!(self.unnamed_ordinals_.set(ptr::from_ref(ty).cast(), old));
            }
            binding = current.next.get();
        }
        ordinal = self.unnamed_ordinals_.find(ptr::from_ref(entity).cast());
        if ordinal == PointerMap::kMissing {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"an unnamed member type missing from its class's declarations",
            ))
            .into());
        }
        Ok(ordinal)
    }
    pub fn class_name(&self, entity: &'u ClassEntity) -> Result<AbiNode, SymbolFailure> {
        let known = if self.abi_bound_pattern_.get() {
            PointerMap::kMissing
        } else {
            self.class_names_.find(ptr::from_ref(entity).cast())
        };
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let saved = self.abi_level_dependent_.get();
        self.abi_level_dependent_.set(false);
        let name = crate::compat::cpp_try!(self.class_name_node(entity));
        if !self.abi_bound_pattern_.get() && !self.abi_level_dependent_.get() {
            crate::compat::cpp_try!(self.class_names_.set(ptr::from_ref(entity).cast(), name));
        }
        self.abi_level_dependent_
            .set(self.abi_level_dependent_.get() || saved);
        Ok(name)
    }
    pub fn class_name_node(&self, entity: &'u ClassEntity) -> Result<AbiNode, SymbolFailure> {
        let facts = entity.templ.get();
        if let Some(facts) = facts
            && facts.role.get() == TemplateRole::Specialization
            && let Some(template_name) = facts
                .pattern
                .get()
                .must()
                .templ
                .get()
                .must()
                .template_name
                .get()
        {
            return self.name_template_id(
                template_name.base.r#type.get().must(),
                facts.argument_types().unwrap_or(&[]),
            );
        }
        let tagged = if let Some(facts) = facts
            && let Some(pattern) = facts.pattern.get()
            && (facts.role.get() == TemplateRole::Specialization
                || facts.role.get() == TemplateRole::MemberInstance)
        {
            ptr::from_ref(pattern).cast::<c_void>()
        } else {
            ptr::from_ref(entity).cast()
        };
        let scope = crate::compat::cpp_try!(self.abi_scope(entity.base.owner.get()));
        let scope = if self.object_mode_.get() {
            crate::compat::cpp_try!(self.closure_context_scope(entity, scope))
        } else {
            scope
        };
        let discriminator = if self.closure_call(entity).is_some() {
            0
        } else {
            crate::compat::cpp_try!(
                self.local_discriminator(&entity.base, entity.local_discriminator.get() as u32)
            )
        };
        let unqualified = crate::compat::cpp_try!(self.type_unqualified_name(&entity.base));
        let mut name = crate::compat::cpp_try!(self.tagged_name(
            scope,
            unqualified,
            tagged,
            discriminator,
            false,
        ));
        if let Some(facts) = facts
            && (facts.role.get() == TemplateRole::Specialization
                || (facts.role.get() == TemplateRole::Template && !facts.head.is_null()))
        {
            let specialization = facts.role.get() == TemplateRole::Specialization;
            let base = self.abi_scratch_.len();
            let args = if specialization {
                facts.argument_types().unwrap_or(&[])
            } else {
                &[]
            };
            let params = if specialization {
                &[]
            } else {
                facts.head.get().must().parameter_list()
            };
            let count = if specialization {
                facts.argument_count()
            } else {
                params.len() as u32
            };
            for i in 0..count {
                let mut ty = if specialization {
                    args[i as usize].must()
                } else {
                    params[i as usize].base.r#type.get().must()
                };
                let argument_type = specialization.then_some(ty);
                if let Some(argument_type) = argument_type
                    && argument_type.kind == SemanticTypeKind::Pack
                    && argument_type.param_count() == 1
                    && let Some(head) = facts.pattern.get().must().templ.get().must().head.get()
                    && count == head.parameter_count()
                    && head.parameter_list()[i as usize].non_type.get()
                    && ProgramLowering::scalar_sizeof_pack_argument(argument_type.param_list()[0])
                {
                    ty = argument_type.param_list()[0];
                }
                let argument = crate::compat::cpp_try!(self.abi_type(ty));
                crate::compat::cpp_try!(self.abi_scratch_.push(argument));
            }
            name = crate::compat::cpp_try!(self.abi_scratch_.with_range(
                base..base + count as usize,
                |items| {
                    self.abi_graph_
                        .abbreviated_template_id(name, AbiItems::Caller(items))
                },
            ));
            self.abi_scratch_.truncate(base);
        }
        Ok(name)
    }
    #[inline(never)]
    pub fn name_template_id(
        &self,
        name: &'u SemanticType,
        arguments: &[Option<&'u SemanticType>],
    ) -> Result<AbiNode, SymbolFailure> {
        let count = arguments.len() as u32;
        let templ = crate::compat::cpp_try!(self.abi_type(name));
        let parameter =
            if name.unqualified_type().kind == SemanticTypeKind::TemplateTemplateParameter {
                name.unqualified_type()
                    .entity
                    .get_as::<TemplateParameterEntity>()
            } else {
                None
            };
        let head = parameter
            .filter(|parameter| parameter.qualifier.is_null())
            .and_then(|parameter| parameter.template_head.get());
        let mut pack = 0u32;
        while let Some(head) = head
            && pack < head.parameter_count()
            && !head.parameter_list()[pack as usize].pack.get()
        {
            pack += 1;
        }
        let mut packed = head.is_some_and(|head| pack < head.parameter_count()) && pack <= count;
        let mut i = 0u32;
        while packed && i < pack {
            packed = arguments[i as usize].must().kind != SemanticTypeKind::Expansion;
            i += 1;
        }
        let base = self.abi_scratch_.len();
        for &arg in arguments {
            let argument = crate::compat::cpp_try!(self.abi_type(arg.must()));
            crate::compat::cpp_try!(self.abi_scratch_.push(argument));
        }
        if packed {
            let first = base.wrapping_add(pack as usize);
            let elements = crate::compat::cpp_try!(
                self.abi_scratch_
                    .with_range(first.., |items| self.abi_graph_.argument_pack(items))
            );
            self.abi_scratch_.truncate(first);
            crate::compat::cpp_try!(self.abi_scratch_.push(elements));
        }
        let id = crate::compat::cpp_try!(self.abi_scratch_.with_range(base.., |items| {
            self.abi_graph_.template_id(templ, AbiItems::Caller(items))
        }));
        self.abi_scratch_.truncate(base);
        Ok(id)
    }
}
