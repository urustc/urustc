use super::*;
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn function_object(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
    ) -> Result<ByteString, SymbolFailure> {
        if function.builtin.get() == BuiltinFunction::Memcpy {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                b"cppgm_builtin_memcpy",
            )));
        }
        if function.builtin.get() == BuiltinFunction::Memmove {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                b"cppgm_builtin_memmove",
            )));
        }
        if function.builtin.get() == BuiltinFunction::Strlen {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                b"cppgm_builtin_strlen",
            )));
        }
        if function.builtin.get() == BuiltinFunction::Abort {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(b"abort")));
        }
        if function.builtin.get() == BuiltinFunction::Library {
            return Ok(crate::compat::cpp_try!(LibraryName(function)));
        }
        if let Some(label) = self
            .unit_graph()
            .asm_label_cstr(ptr::from_ref(&function.base))
        {
            return Ok(crate::compat::cpp_try!(
                self.asm_object_name(label.as_c_str().to_bytes())
            ));
        }
        match function.allocation.get() {
            AllocationRole::New => {
                return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                    if is_wasm(self.program_.target()) {
                        b"_Znwm"
                    } else {
                        b"cppgm_builtin_operator_new"
                    },
                )));
            }
            AllocationRole::NewArray => {
                return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                    if is_wasm(self.program_.target()) {
                        b"_Znam"
                    } else {
                        b"cppgm_builtin_operator_new_array"
                    },
                )));
            }
            AllocationRole::Delete => {
                return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                    if is_wasm(self.program_.target()) {
                        b"_ZdlPv"
                    } else {
                        b"cppgm_builtin_operator_delete"
                    },
                )));
            }
            AllocationRole::DeleteArray => {
                return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                    if is_wasm(self.program_.target()) {
                        b"_ZdaPv"
                    } else {
                        b"cppgm_builtin_operator_delete_array"
                    },
                )));
            }
            _ => {}
        }
        if function.builtin.get() != BuiltinFunction::None
            || (function.c_linkage.get() && !function.overloadable().get())
            || IsMain(function, function.base.name.borrow())
        {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                function
                    .base
                    .name
                    .borrow()
                    .must()
                    .spelling_cstr()
                    .to_bytes(),
            )));
        }
        let target = AbiTarget {
            kind: ABI_TARGET_ENTITY,
            node: crate::compat::cpp_try!(self.function_encoding(function, variant)),
            ..Default::default()
        };
        let mut out = ByteString::new();
        crate::compat::cpp_try!(
            self.abi_graph_
                .encode_with(&self.encoder_, &target, &mut out)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .mangled_names
                .set(self.counters_.mangled_names.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.counters_.mangled_names.get();
            counter.pre_increment();
            self.counters_.mangled_names.set(counter);
        }
        Ok(out)
    }
    #[inline(never)]
    pub fn function_encoding(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
    ) -> Result<AbiNode, SymbolFailure> {
        if (function.c_linkage.get() && !function.overloadable().get())
            || IsMain(function, function.base.name.borrow())
        {
            let spelling = function
                .base
                .name
                .borrow()
                .must()
                .spelling_cstr()
                .to_bytes();
            let name = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
            return Ok(crate::compat::cpp_try!(self.abi_graph_.name(
                ABI_NONE,
                name,
                AbiItems::Caller(&[]),
                0,
                false,
            )));
        }
        let inherited = if self.object_mode_.get() && function.inherits_full.get() {
            self.unit_graph().inherited_root(function)
        } else {
            None
        };
        let inherited_base = if let Some(inherited) = inherited {
            let owner = inherited.base.owner.get().must();
            let entity = owner.entity.get().must();
            crate::compat::cpp_try!(self.abi_type(entity.r#type.get().must()))
        } else {
            ABI_NONE
        };
        let specialization = inherited
            .filter(|inherited| !inherited.primary.is_null() && !ArgumentsOf(inherited).is_null())
            .unwrap_or(function);
        let primary = if !specialization.primary.is_null() && !ArgumentsOf(specialization).is_null()
        {
            specialization.primary.get()
        } else {
            None
        };
        let ty = if let Some(primary) = primary {
            primary.base.r#type.get().must().canonical_type()
        } else {
            function.base.r#type.get().must().canonical_type()
        };
        let specialized = specialization.base.r#type.get().must().canonical_type();

        let unqualified = if function.constructor.get() {
            crate::compat::cpp_try!(self.abi_graph_.ctor_dtor_name(
                if variant == EntryVariant::Base {
                    ABI_TERMINAL_CONSTRUCTOR_BASE
                } else {
                    ABI_TERMINAL_CONSTRUCTOR_COMPLETE
                },
                inherited_base,
            ))
        } else if function.destructor.get() {
            crate::compat::cpp_try!(self.abi_graph_.ctor_dtor_name(
                if variant == EntryVariant::Base {
                    ABI_TERMINAL_DESTRUCTOR_BASE
                } else if variant == EntryVariant::Deleting {
                    ABI_TERMINAL_DESTRUCTOR_DELETING
                } else {
                    ABI_TERMINAL_DESTRUCTOR_COMPLETE
                },
                ABI_NONE,
            ))
        } else if function.conversion.get() {
            let result = crate::compat::cpp_try!(self.abi_type(ty.element_type().must()));
            crate::compat::cpp_try!(self.abi_graph_.conversion_name(result))
        } else if function.is_operator.get() {
            let operands = ty.param_count().wrapping_add(u32::from(
                function.member.get() && !function.is_static.get(),
            ));
            let kind = abi_terminal_for_operands(
                OperatorTerminal(function.operator_token.get(), function.operator_array.get()),
                operands as usize,
            );
            if kind == ABI_TERMINAL_NONE {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    0,
                    c"an operator function outside the procedural lowering slice",
                ))
                .into());
            }
            crate::compat::cpp_try!(self.abi_graph_.operator_name(kind))
        } else if IsLiteralOperator(function) {
            let suffix = function
                .base
                .name
                .borrow()
                .must()
                .spelling_suffix_cstr(kLiteralOperatorPrefix.len() - 1)
                .to_bytes();
            let name = crate::compat::cpp_try!(self.abi_graph_.string(suffix));
            crate::compat::cpp_try!(self.abi_graph_.literal_operator_name(name))
        } else {
            let name = function
                .base
                .name
                .borrow()
                .must()
                .spelling_cstr()
                .to_bytes();
            crate::compat::cpp_try!(self.abi_graph_.string(name))
        };
        let owner = LinkageScope(function.base.owner.get());
        let local_internal = function.internal_linkage.get() && !NamespaceInternal(owner);
        let scope = crate::compat::cpp_try!(self.abi_scope(owner));
        let mut name = crate::compat::cpp_try!(self.tagged_name(
            scope,
            unqualified,
            ptr::from_ref(primary.unwrap_or(function)).cast(),
            0,
            local_internal,
        ));
        let mut result = ABI_NONE;
        let saved_level = self.abi_own_level_.get();
        let saved_pattern = self.abi_bound_pattern_.get();
        self.abi_own_level_.set(if let Some(primary) = primary {
            super::super::template_packs_cpp::InstanceLevels(primary.base.owner.get())
        } else {
            0
        });
        self.abi_bound_pattern_.set(false);
        if let Some(primary) = primary {
            let base = self.abi_scratch_.len();
            let head = head_ref(primary).must();
            let arguments = arguments_slice(specialization);
            for i in 0..head.parameter_count() {
                let given = arguments[i as usize];
                let argument = crate::compat::cpp_try!(self.abi_type(given));
                let argument = crate::compat::cpp_try!(self.declared_argument(
                    head.parameter_list()[i as usize],
                    given,
                    argument,
                ));
                crate::compat::cpp_try!(self.abi_scratch_.push(argument));
            }
            name = crate::compat::cpp_try!(self.abi_scratch_.with_range(base.., |items| {
                self.abi_graph_.template_id(name, AbiItems::Caller(items))
            }));
            self.abi_scratch_.truncate(base);
            if !function.constructor.get()
                && !function.destructor.get()
                && !function.conversion.get()
            {
                let declared = if primary.placeholder_result.get()
                    && let Some(definition_type) = primary.templ.get().must().definition_type.get()
                {
                    definition_type.canonical_type().element_type().must()
                } else {
                    ty.element_type().must()
                };
                let unmangled = crate::compat::cpp_try!(self.unmangled_placeholder(declared));
                result = crate::compat::cpp_try!(self.abi_type(if unmangled {
                    specialized.element_type().must()
                } else {
                    declared
                }));
            }
        }
        let base = self.abi_scratch_.len();
        for (i, &source) in ty.param_list().iter().enumerate() {
            let chosen = if primary.is_some()
                && crate::compat::cpp_try!(self.unmangled_placeholder(source))
            {
                specialized.param_list()[i]
            } else {
                source
            };
            let param = crate::compat::cpp_try!(self.abi_type(chosen));
            crate::compat::cpp_try!(self.abi_scratch_.push(param));
        }
        let mut qualifiers = 0;
        if function.explicit_object().get() {
            qualifiers |= ABI_QUALIFIER_EXPLICIT_OBJECT.0 as u32;
        }
        if ty.function_cv & kConst != 0 {
            qualifiers |= ABI_QUALIFIER_CONST.0 as u32;
        }
        if ty.function_cv & kVolatile != 0 {
            qualifiers |= ABI_QUALIFIER_VOLATILE.0 as u32;
        }
        if ty.r#ref == RefQualifier::LValue {
            qualifiers |= ABI_QUALIFIER_LVALUE_REF.0 as u32;
        } else if ty.r#ref == RefQualifier::RValue {
            qualifiers |= ABI_QUALIFIER_RVALUE_REF.0 as u32;
        }
        let mut encoding =
            crate::compat::cpp_try!(self.abi_scratch_.with_range(base.., |params| {
                self.abi_graph_
                    .function_encoding(name, result, params, ty.variadic, qualifiers)
            },));
        self.abi_scratch_.truncate(base);
        self.abi_own_level_.set(saved_level);
        self.abi_bound_pattern_.set(saved_pattern);
        if self.unit_graph().has_abi_tags() {
            let scope_encoding = variant == EntryVariant::Complete;
            if scope_encoding {
                crate::compat::cpp_try!(self.0.encodings_underway_.push(EncodingUnderway {
                    function,
                    underived: encoding,
                }));
            }
            encoding = crate::compat::cpp_try!(
                self.with_implicit_tags(encoding, specialized.element_type().must())
            );
            if scope_encoding {
                self.0.encodings_underway_.pop();
            }
        }
        Ok(encoding)
    }
    #[inline(never)]
    pub fn declared_argument(
        &self,
        parameter: &'u TemplateParameterEntity,
        given: &'u SemanticType,
        argument: AbiNode,
    ) -> Result<AbiNode, SymbolFailure> {
        if !parameter.non_type.get() && !parameter.template_template.get() {
            return Ok(argument);
        }
        let mut first = Some(given);
        let mut empty = false;
        if parameter.pack.get() && given.kind == SemanticTypeKind::Pack {
            empty = given.param_count() == 0;
            first = if empty {
                None
            } else {
                Some(given.param_list()[0])
            };
        }
        if parameter.non_type.get()
            && parameter.pack.get()
            && NamesBoundPack(parameter.value_type.get().must())
        {
            let base = self.abi_scratch_.len();
            if given.kind == SemanticTypeKind::Pack {
                for &value in given.param_list() {
                    if value.kind != SemanticTypeKind::Value {
                        return Err(crate::compat::cpp_try!(LoweringError::new(
                            0,
                            c"an expanded template parameter pack's argument is not a value",
                        ))
                        .into());
                    }
                    let ty = crate::compat::cpp_try!(self.abi_type(value.element_type().must()));
                    let declaration = crate::compat::cpp_try!(self.abi_graph_.template_param_decl(
                        ABI_PARAM_DECL_NON_TYPE,
                        false,
                        ty,
                        &[],
                    ));
                    crate::compat::cpp_try!(self.abi_scratch_.push(declaration));
                }
            }
            let count = self.abi_scratch_.len() - base;
            let declared = if count == 0 {
                argument
            } else {
                crate::compat::cpp_try!(self.abi_scratch_.with_range(base..base + count, |decls| {
                    self.abi_graph_.declared_argument(decls, argument)
                },))
            };
            self.abi_scratch_.truncate(base);
            return Ok(declared);
        }
        if parameter.non_type.get()
            && !empty
            && !self.declared_type_dependent(parameter.value_type.get().must())
        {
            return Ok(argument);
        }
        let mut declaration = self
            .parameter_declarations_
            .find(ptr::from_ref(parameter).cast());
        if declaration == PointerMap::kMissing {
            declaration = crate::compat::cpp_try!(self.declaration_node(parameter));
            crate::compat::cpp_try!(
                self.parameter_declarations_
                    .set(ptr::from_ref(parameter).cast(), declaration)
            );
        }
        if parameter.template_template.get() && !empty {
            let templ = first.must().unqualified_type();
            let head = if templ.kind == SemanticTypeKind::Template
                && templ.entity.get().must().kind() == EntityKind::AliasTemplate
            {
                templ
                    .entity
                    .get_as::<AliasTemplateEntity>()
                    .must()
                    .head
                    .get()
            } else if templ.kind == SemanticTypeKind::Template {
                templ
                    .entity
                    .get_as::<ClassEntity>()
                    .must()
                    .templ
                    .get()
                    .must()
                    .head
                    .get()
            } else if templ.kind == SemanticTypeKind::TemplateTemplateParameter {
                templ
                    .entity
                    .get_as::<TemplateParameterEntity>()
                    .must()
                    .template_head
                    .get()
            } else {
                None
            };
            if let Some(head) = head
                && !parameter.template_head.is_null()
                && crate::compat::cpp_try!(self.argument_head_declaration(
                    head,
                    parameter.pack.get(),
                    (parameter.depth.get() as u32).wrapping_add(1),
                )) == declaration
            {
                return Ok(argument);
            }
        }
        Ok(crate::compat::cpp_try!(self.abi_graph_.declared_argument(
            std::slice::from_ref(&declaration),
            argument,
        )))
    }
    pub fn declared_type_dependent(&self, r#type: &'u SemanticType) -> bool {
        let bare = r#type.unqualified_type();
        match bare.kind {
            SemanticTypeKind::Template => DeducedClassParameter(bare),
            SemanticTypeKind::TemplateParameter => {
                let parameter = bare.entity.get_as::<TemplateParameterEntity>().must();
                parameter.expression.is_null()
                    || parameter.key.get().is_none_or(|key| {
                        key.len()
                            <= super::super::placeholder_words_h::kPlaceholderKeyPrefix as usize
                            || (key.word_bits(0) & 1) != 0
                    })
            }
            SemanticTypeKind::Pointer
            | SemanticTypeKind::LValueReference
            | SemanticTypeKind::RValueReference => {
                self.declared_type_dependent(bare.element_type().must())
            }
            SemanticTypeKind::MemberPointer => {
                self.declared_type_dependent(bare.owner_type().must())
                    || self.declared_type_dependent(bare.element_type().must())
            }
            SemanticTypeKind::Function => {
                for &param in bare.param_list() {
                    if self.declared_type_dependent(param) {
                        return true;
                    }
                }
                self.declared_type_dependent(bare.element_type().must())
            }
            _ => self.analyzer().dependent(bare),
        }
    }
    pub fn declaration_node(
        &self,
        parameter: &'u TemplateParameterEntity,
    ) -> Result<AbiNode, SymbolFailure> {
        if parameter.template_template.get() {
            return self.head_declaration(parameter.template_head.get(), parameter.pack.get(), 0);
        }
        if !parameter.non_type.get() {
            return Ok(crate::compat::cpp_try!(
                self.abi_graph_.template_param_decl(
                    ABI_PARAM_DECL_TYPE,
                    parameter.pack.get(),
                    ABI_NONE,
                    &[],
                )
            ));
        }
        let ty = crate::compat::cpp_try!(self.abi_type(parameter.value_type.get().must()));
        Ok(crate::compat::cpp_try!(
            self.abi_graph_.template_param_decl(
                ABI_PARAM_DECL_NON_TYPE,
                parameter.pack.get(),
                ty,
                &[],
            )
        ))
    }
    pub fn argument_head_declaration(
        &self,
        head: &'u TemplateHead,
        pack: bool,
        level: u32,
    ) -> Result<AbiNode, SymbolFailure> {
        let key = level.wrapping_shl(1) | u32::from(pack);
        let found = self
            .head_declaration_index_
            .find(ptr::from_ref(head).cast());
        if found != PointerMap::kMissing && self.head_declarations_.at(found as usize).key == key {
            return Ok(self.head_declarations_.at(found as usize).node);
        }
        let node = crate::compat::cpp_try!(self.head_declaration(Some(head), pack, level));
        if found != PointerMap::kMissing {
            self.head_declarations_
                .set_at(found as usize, HeadDeclaration { key, node });
        } else {
            crate::compat::cpp_try!(self.head_declaration_index_.set(
                ptr::from_ref(head).cast(),
                self.head_declarations_.len() as u32
            ));
            crate::compat::cpp_try!(self.head_declarations_.push(HeadDeclaration { key, node }));
        }
        Ok(node)
    }
    pub fn head_declaration(
        &self,
        head: Option<&'u TemplateHead>,
        pack: bool,
        level: u32,
    ) -> Result<AbiNode, SymbolFailure> {
        let saved_level = self.abi_own_level_.get();
        let saved_pattern = self.abi_bound_pattern_.get();
        self.abi_own_level_.set(level);
        self.abi_bound_pattern_.set(true);
        let base = self.abi_scratch_.len();
        if let Some(head) = head {
            for &param in head.parameter_list() {
                let declaration = crate::compat::cpp_try!(self.declaration_node(param));
                crate::compat::cpp_try!(self.abi_scratch_.push(declaration));
            }
        }
        let node = crate::compat::cpp_try!(self.abi_scratch_.with_range(base.., |params| {
            self.abi_graph_
                .template_param_decl(ABI_PARAM_DECL_TEMPLATE, pack, ABI_NONE, params)
        }));
        self.abi_scratch_.truncate(base);
        self.abi_own_level_.set(saved_level);
        self.abi_bound_pattern_.set(saved_pattern);
        Ok(node)
    }
    #[inline(never)]
    pub fn variable_object(
        &self,
        variable: &'u VariableEntity,
    ) -> Result<ByteString, SymbolFailure> {
        if variable.is_template_parameter_object() {
            let argument = self.template_parameter_argument(variable);
            let node = self.abi_type(argument)?;
            return self.special_object(ABI_TARGET_TEMPLATE_PARAMETER_OBJECT, node);
        }
        if let Some(label) = self
            .unit_graph()
            .asm_label_cstr(ptr::from_ref(&variable.base))
        {
            return Ok(crate::compat::cpp_try!(
                self.asm_object_name(label.as_c_str().to_bytes())
            ));
        }
        let owner = LinkageScope(variable.base.owner.get());
        let global_scope = owner.must().parent.is_null();
        let local_internal = variable.internal_linkage.get() && !NamespaceInternal(owner);
        let specialization = variable
            .templ
            .get()
            .and_then(VariableTemplateFacts::argument_types)
            .is_some();
        let named = !variable.base.name.is_null();
        if named
            && (variable.c_linkage.get()
                || (global_scope
                    && !local_internal
                    && !specialization
                    && !self.unit_graph().has_abi_tags()))
        {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                variable
                    .base
                    .name
                    .borrow()
                    .must()
                    .spelling_cstr()
                    .to_bytes(),
            )));
        }
        let name = crate::compat::cpp_try!(self.variable_name(variable));
        if named
            && !variable.c_linkage.get()
            && global_scope
            && !local_internal
            && !specialization
            && self.abi_graph_.list_size(name) == 0
        {
            return Ok(crate::compat::cpp_try!(ByteString::from_bytes(
                variable
                    .base
                    .name
                    .borrow()
                    .must()
                    .spelling_cstr()
                    .to_bytes(),
            )));
        }
        let target = AbiTarget {
            kind: ABI_TARGET_ENTITY,
            node: name,
            ..Default::default()
        };
        let mut out = ByteString::new();
        crate::compat::cpp_try!(
            self.abi_graph_
                .encode_with(&self.encoder_, &target, &mut out)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .mangled_names
                .set(self.counters_.mangled_names.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.counters_.mangled_names.get();
            counter.pre_increment();
            self.counters_.mangled_names.set(counter);
        }
        Ok(out)
    }
    pub(super) fn aggregate_argument_expression(
        &self,
        value: &'u SemanticType,
    ) -> Result<AbiNode, SymbolFailure> {
        let ty = value.element_type().must();
        if IsFloating(ty) {
            let node = self.abi_type(ty)?;
            return Ok(self.abi_graph_.floating_literal(node, value.bound)?);
        }
        if super::super::template_addresses_cpp::AddressArgument(value) && !value.entity.is_null() {
            return self.aggregate_address_expression(value);
        }
        if !matches!(ty.kind, SemanticTypeKind::Class | SemanticTypeKind::Array) {
            return self.abi_literal(ty, value.bound);
        }
        let target = self.abi_type(ty)?;
        let cls = ClassOfRef(ty);
        let list = abi_pack_operation_code(b't' as i8, b'l' as i8);
        if let Some(cls) = cls
            && cls.key.get() == TokenKind::KW_UNION
        {
            if value.bound == 0 {
                return Ok(self.abi_graph_.type_literal(target)?);
            }
            let first_member = cls.members.get().must();
            let mut member = first_member;
            while u64::from(member.ordinal.get().wrapping_add(1)) != value.bound {
                member = member.next.get().must();
            }
            // An anonymous struct or union member is designated by its first
            // named member, as GCC and Clang mangle it.
            let variable = member.variable.get().must();
            let name = match variable.name.borrow() {
                Some(name) => Some(name),
                None => FirstNamedMember(ClassOfRef(variable.r#type.get().must())),
            };
            let subobject = value.param_list()[0];
            let Some(name) = name else {
                return Ok(self.abi_graph_.expression_list(list, target, &[])?);
            };
            if ptr::eq(member, first_member)
                && subobject.bound == 0
                && subobject.param_count() == 0
                && subobject.entity.is_null()
            {
                return Ok(self.abi_graph_.expression_list(list, target, &[])?);
            }
            let source_name = self.abi_graph_.string(name.spelling_bytes())?;
            let init = self.aggregate_argument_expression(subobject)?;
            let designated = self.abi_graph_.expression_list(
                abi_pack_operation_code(b'd' as i8, b'i' as i8),
                source_name,
                std::slice::from_ref(&init),
            )?;
            return Ok(self.abi_graph_.expression_list(
                list,
                target,
                std::slice::from_ref(&designated),
            )?);
        }
        let base = self.abi_scratch_.len();
        for &param in value.param_list() {
            let subobject = self.aggregate_argument_expression(param)?;
            self.abi_scratch_.push(subobject)?;
        }
        let node = self
            .abi_scratch_
            .with_range(base..base + value.param_count() as usize, |items| {
                self.abi_graph_.expression_list(list, target, items)
            })?;
        self.abi_scratch_.truncate(base);
        Ok(node)
    }
    pub(super) fn aggregate_address_expression(
        &self,
        value: &'u SemanticType,
    ) -> Result<AbiNode, SymbolFailure> {
        let entity = if let Some(function) = value.entity.get_as::<FunctionEntity>() {
            self.function_encoding(function, EntryVariant::Complete)?
        } else {
            let variable = value.entity.get_as::<VariableEntity>().must();
            if variable.is_template_parameter_object() {
                let symbol = self.variable_object(variable)?;
                let name = self.abi_graph_.string(symbol.as_bytes())?;
                self.abi_graph_.external_symbol(name)?
            } else {
                self.address_argument_variable(variable)?
            }
        };
        let mut reference = self.abi_graph_.entity_reference(entity)?;
        let address = SubobjectOf(value);
        let element = value.element_type().must();
        let erased = address.is_some()
            && element.kind == SemanticTypeKind::Pointer
            && IsVoid(element.element_type().must());
        if let Some(address) = address
            && !address.whole_object()
        {
            let referent = self.abi_type(if erased {
                address.referent.get().must()
            } else {
                element.element_type().must()
            })?;
            let base = self.abi_scratch_.len();
            let mut variant = address.variant.get();
            while let Some(cur) = variant {
                self.abi_scratch_
                    .push(cur.member.get().must().ordinal.get())?;
                variant = cur.outer.get();
            }
            self.abi_scratch_.with_mut(|v| v[base..].reverse());
            let count = self.abi_scratch_.len() - base;
            reference = self
                .abi_scratch_
                .with_range(base..base + count, |variants| {
                    self.abi_graph_.subobject(
                        referent,
                        reference,
                        address.offset,
                        address.one_past,
                        variants,
                    )
                })?;
            self.abi_scratch_.truncate(base);
        }
        if element.is_reference() {
            return Ok(reference);
        }
        let pointer = self.abi_graph_.operation(
            abi_pack_operation_code(b'a' as i8, b'd' as i8),
            std::slice::from_ref(&reference),
            false,
        )?;
        if erased {
            let ty = self.abi_type(element)?;
            return Ok(self.abi_graph_.cast(
                abi_pack_operation_code(b'c' as i8, b'v' as i8),
                ty,
                pointer,
            )?);
        }
        Ok(pointer)
    }
    pub(super) fn address_argument_variable(
        &self,
        variable: &'u VariableEntity,
    ) -> Result<AbiNode, SymbolFailure> {
        if variable.is_static.get()
            && variable.base.owner.get().is_some_and(|owner| {
                owner.kind == ScopeKind::Block || owner.kind == ScopeKind::Function
            })
        {
            self.local_static_name(variable)
        } else {
            self.variable_name(variable)
        }
    }
    #[inline(never)]
    pub fn variable_source_name(
        &self,
        variable: &'u VariableEntity,
    ) -> Result<AbiNode, SymbolFailure> {
        if let Some(name) = variable.base.name.borrow() {
            let spelling = name.spelling_cstr().to_bytes();
            return Ok(crate::compat::cpp_try!(self.abi_graph_.string(spelling)));
        }
        let Some(decomposition) = self
            .unit_graph()
            .decomposition_ref(ptr::from_ref(&variable.base))
        else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"an unnamed variable without an Itanium name",
            ))
            .into());
        };
        let base = self.abi_scratch_.len();
        for binding in decomposition.binding_slice() {
            let spelling = binding
                .get()
                .must()
                .base
                .base
                .name
                .borrow()
                .must()
                .spelling_cstr()
                .to_bytes();
            let name = crate::compat::cpp_try!(self.abi_graph_.string(spelling));
            crate::compat::cpp_try!(self.abi_scratch_.push(name));
        }
        let name = crate::compat::cpp_try!(
            self.abi_scratch_
                .with_range(base..base + decomposition.count() as usize, |names| self
                    .abi_graph_
                    .decomposition_name(names),)
        );
        self.abi_scratch_.truncate(base);
        Ok(name)
    }
    #[inline(never)]
    pub fn variable_name(&self, variable: &'u VariableEntity) -> Result<AbiNode, SymbolFailure> {
        let spelling = crate::compat::cpp_try!(self.variable_source_name(variable));
        if variable.c_linkage.get() {
            return Ok(crate::compat::cpp_try!(self.abi_graph_.name(
                ABI_NONE,
                spelling,
                AbiItems::Caller(&[]),
                0,
                false,
            )));
        }
        let owner = LinkageScope(variable.base.owner.get());
        let local_internal = variable.internal_linkage.get() && !NamespaceInternal(owner);
        let facts = variable.templ.get();
        let specialization = facts.and_then(VariableTemplateFacts::argument_types);
        let scope = crate::compat::cpp_try!(self.abi_scope(owner));
        let tagged = if specialization.is_some()
            && let Some(pattern) = facts.must().pattern.get()
        {
            ptr::from_ref(pattern).cast::<c_void>()
        } else {
            ptr::from_ref(variable).cast()
        };
        let mut name =
            crate::compat::cpp_try!(self.tagged_name(scope, spelling, tagged, 0, local_internal,));
        if let Some(args) = specialization {
            let base = self.abi_scratch_.len();
            for &arg in args {
                let argument = crate::compat::cpp_try!(self.abi_type(arg.must()));
                crate::compat::cpp_try!(self.abi_scratch_.push(argument));
            }
            name = crate::compat::cpp_try!(
                self.abi_scratch_
                    .with_range(base..base + args.len(), |items| self
                        .abi_graph_
                        .template_id(name, AbiItems::Caller(items)),)
            );
            self.abi_scratch_.truncate(base);
        }
        if self.unit_graph().has_abi_tags() {
            self.with_implicit_tags(name, variable.base.r#type.get().must())
        } else {
            Ok(name)
        }
    }
}
pub(super) fn ExplicitVisibility(
    graph: &super::super::semantic_unit_h::SemanticGraph<'_>,
    entity: &Entity,
) -> Option<SymbolVisibility> {
    let attributes = graph.symbol_attributes_copy(ptr::from_ref(entity))?;
    attributes.has_visibility.then_some(attributes.visibility)
}
pub(super) fn DeclaredClassInstantiation(mut scope: Option<&Scope>) -> bool {
    while let Some(cur) = scope
        && cur.kind == ScopeKind::Class
    {
        let owner = cur.entity.get_as::<ClassEntity>().must();
        let Some(facts) = owner.templ.get() else {
            return false;
        };
        if facts.extern_instantiation.get() || facts.explicit_instantiation.get() {
            return true;
        }
        if facts.role.get() != TemplateRole::MemberInstance {
            return false;
        }
        scope = owner.base.owner.get();
    }
    false
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub(super) fn enclosing_visibility(
        &self,
        mut scope: Option<&'u Scope>,
    ) -> Option<SymbolVisibility> {
        let graph = self.unit_graph();
        if graph.symbol_attribute_list.is_empty() {
            return None;
        }
        while let Some(cur_scope) = scope {
            if cur_scope.kind == ScopeKind::Class {
                let mut cls = cur_scope.entity.get_as::<ClassEntity>();
                while let Some(cur_cls) = cls {
                    if let Some(visibility) = ExplicitVisibility(graph, &cur_cls.base) {
                        return Some(visibility);
                    }
                    cls = cur_cls
                        .templ
                        .get()
                        .and_then(|templ| templ.pattern.get())
                        .filter(|&pattern| !ptr::eq(pattern, cur_cls));
                }
            }
            scope = cur_scope.parent.get();
        }
        None
    }
    #[inline(never)]
    pub(in super::super) fn function_visibility(
        &self,
        function: &'u FunctionEntity,
    ) -> SymbolVisibility {
        let graph = self.unit_graph();
        if !graph.symbol_attribute_list.is_empty() {
            let mut declaration = Some(function);
            while let Some(cur) = declaration {
                if let Some(visibility) = ExplicitVisibility(graph, &cur.base) {
                    return visibility;
                }
                declaration = pattern_ref(cur).filter(|&pattern| !ptr::eq(pattern, cur));
            }
        }
        let emitted = function.defined.get()
            && !function.extern_instantiation.get()
            && !InlineOnlyDefinition(function, self.analyzer().c_source());
        if self.visibility_inlines_hidden_.get()
            && !self.analyzer().c_source()
            && function.is_inline.get()
            && emitted
            && !function.explicit_instantiation.get()
            && !DeclaredClassInstantiation(function.base.owner.get())
        {
            return SV_HIDDEN;
        }
        if let Some(visibility) = self.enclosing_visibility(function.base.owner.get()) {
            return visibility;
        }
        if emitted && function.allocation.get() == AllocationRole::None {
            self.default_visibility_.get()
        } else {
            SV_DEFAULT
        }
    }
    #[inline(never)]
    pub(in super::super) fn variable_visibility(
        &self,
        variable: &'u VariableEntity,
    ) -> SymbolVisibility {
        let graph = self.unit_graph();
        if !graph.symbol_attribute_list.is_empty() {
            let mut declaration = Some(variable);
            while let Some(cur) = declaration {
                if let Some(visibility) = ExplicitVisibility(graph, &cur.base) {
                    return visibility;
                }
                declaration = cur
                    .templ
                    .get()
                    .and_then(|templ| templ.pattern.get())
                    .filter(|&pattern| !ptr::eq(pattern, cur));
            }
        }
        if let Some(visibility) = self.enclosing_visibility(variable.base.owner.get()) {
            return visibility;
        }
        if variable.defined.get() {
            self.default_visibility_.get()
        } else {
            SV_DEFAULT
        }
    }
    #[inline(never)]
    pub(in super::super) fn class_visibility(
        &self,
        cls: &'u ClassEntity,
        definition: bool,
    ) -> SymbolVisibility {
        let graph = self.unit_graph();
        if !graph.symbol_attribute_list.is_empty() {
            let mut declaration = Some(cls);
            while let Some(cur) = declaration {
                if let Some(visibility) = ExplicitVisibility(graph, &cur.base) {
                    return visibility;
                }
                declaration = cur
                    .templ
                    .get()
                    .and_then(|templ| templ.pattern.get())
                    .filter(|&pattern| !ptr::eq(pattern, cur));
            }
            if let Some(visibility) = self.enclosing_visibility(cls.base.owner.get()) {
                return visibility;
            }
        }
        if definition {
            self.default_visibility_.get()
        } else {
            SV_DEFAULT
        }
    }
}
impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn external_symbol(
        &self,
        object: &[u8],
        spelling: &[u8],
    ) -> Result<SymbolId, SymbolFailure> {
        let key = crate::compat::cpp_try!(self.intern_bytes(object));
        if (key as usize) < self.by_object_.len()
            && self.by_object_.at(key as usize) != kNoId
            && self.by_object_.at(key as usize) != super::super::program_lowering_h::kLocalObject
        {
            return Ok(self.by_object_.at(key as usize));
        }
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling));
        if self.by_object_.len() <= key as usize {
            let size = (key.wrapping_add(1) as usize).max(self.by_object_.len().wrapping_mul(2));
            crate::compat::cpp_try!(self.by_object_.resize(size, kNoId));
        }
        self.by_object_.set_at(key as usize, symbol);
        self.symbol_objects_.set_at(symbol as usize, key);
        Ok(symbol)
    }
    #[inline(never)]
    pub fn local_object(&self, object: &[u8], c_linkage: bool) -> Result<NameId, BadAlloc> {
        if c_linkage {
            return Ok(0);
        }
        let key = crate::compat::cpp_try!(self.intern_bytes(object));
        if (key as usize) < self.by_object_.len() && self.by_object_.at(key as usize) != kNoId {
            return Ok(0);
        }
        if self.by_object_.len() <= key as usize {
            let size = (key.wrapping_add(1) as usize).max(self.by_object_.len().wrapping_mul(2));
            crate::compat::cpp_try!(self.by_object_.resize(size, kNoId));
        }
        self.by_object_
            .set_at(key as usize, super::super::program_lowering_h::kLocalObject);
        Ok(key)
    }
    pub fn special_object(
        &self,
        kind: AbiTargetKind,
        name: AbiNode,
    ) -> Result<ByteString, SymbolFailure> {
        let target = AbiTarget {
            kind,
            node: name,
            ..Default::default()
        };
        let mut out = ByteString::new();
        crate::compat::cpp_try!(
            self.abi_graph_
                .encode_with(&self.encoder_, &target, &mut out)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .mangled_names
                .set(self.counters_.mangled_names.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.counters_.mangled_names.get();
            counter.pre_increment();
            self.counters_.mangled_names.set(counter);
        }
        Ok(out)
    }
    pub fn HiddenBaseParameters(function: &FunctionEntity, variant: EntryVariant) -> bool {
        if variant != EntryVariant::Base {
            return false;
        }
        (function.constructor.get() || function.destructor.get())
            && VirtualBaseCount(
                ClassOfRef(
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
                )
                .must(),
            ) != 0
    }
    pub fn vtt_name(&self) -> Result<NameId, BadAlloc> {
        if self.vtt_name_.get() == 0 {
            self.vtt_name_
                .set(crate::compat::cpp_try!(self.intern_bytes(&b"__vtt"[..5])));
        }
        Ok(self.vtt_name_.get())
    }
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn set_pending(
        &self,
        symbol: SymbolId,
        pending: &PendingDeclaration,
        entity: Option<&'u FunctionEntity>,
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.grow_symbol_tables());
        let previous = self.pending_index_.at(symbol as usize);
        if previous != 0 {
            let prior_idx = previous as usize - 1;
            let prior = self.pending_.at(prior_idx);
            if !prior.function
                || prior.signature != kNoId
                || self.pending_entity(prior_idx).is_some()
            {
                return Ok(());
            }
        }
        crate::compat::cpp_try!(self.pending_.push(*pending));
        let rel = self.pending_.len() - 1 - self.0.first_pending_;
        if self.0.pending_entities_.len() < rel {
            crate::compat::cpp_try!(self.0.pending_entities_.resize(rel, None));
        }
        crate::compat::cpp_try!(self.0.pending_entities_.push(entity));
        let stored = self.pending_.len() as u32;
        self.pending_index_.set_at(symbol as usize, stored);
        self.program_
            .set_symbol_visibility(symbol as usize, pending.metadata.facts.visibility);
        if !pending.function || pending.metadata.facts.binding == SBM_INTERNAL {
            crate::compat::cpp_try!(self.program_.set_forward_global(
                symbol,
                pending.metadata.facts.binding.0,
                pending.metadata.facts.storage.0,
                pending.defined_here,
            ));
        }
        Ok(())
    }
    #[inline(never)]
    pub fn state_pending_signatures(&self, first: usize) -> Result<(), SymbolFailure> {
        let mut i = first;
        while i < self.pending_.len() {
            let p = self.pending_.at(i);
            if p.function
                && self.program_.symbol(p.symbol as usize).kind == SymbolKind::Unresolved
                && p.signature == kNoId
                && let Some(entity) = self.pending_entity(i)
            {
                let ty = entity.base.r#type.get().must().canonical_type();
                let mut complete = true;
                let mut parameter_index = 0usize;
                let params = ty.param_list();
                while parameter_index < params.len() && complete {
                    let parameter = params[parameter_index].unqualified_type();
                    complete = parameter.kind != SemanticTypeKind::Class
                        || parameter.class_entity().must().complete.get();
                    parameter_index += 1;
                }
                if complete && !ty.c_unprototyped() {
                    let signature =
                        crate::compat::cpp_try!(self.function_signature(entity, false, p.variant));
                    let mut updated = self.pending_.at(i);
                    updated.signature = signature;
                    self.pending_.set_at(i, updated);
                }
            }
            self.clear_pending_entity(i);
            i += 1;
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn code_label(
        &self,
        expr: Node<'u, LabelAddressExpr>,
    ) -> Result<SymbolId, SymbolFailure> {
        let function =
            crate::compat::cpp_try!(self.function_symbol(expr.get().function.get().must()));
        let program = &self.program_;
        let fn_name = program.symbol(function as usize).name;
        let mut name = crate::compat::cpp_try!(program.spelling_bytes_with(fn_name, |spelling| {
            ByteString::concat(spelling, b".code_label.")
        }));
        let label = expr.get().label.get().must();
        crate::compat::cpp_try!(name.append(label.spelling_bytes()));
        let name = crate::compat::cpp_try!(program.intern_bytes(name.as_bytes()));
        let symbol = crate::compat::cpp_try!(program.symbol_for(name));
        if program.symbol(symbol as usize).kind == SymbolKind::Unresolved {
            let global = Global {
                typed: true,
                r#type: IrType::scalar(IrTypeKind::I8),
                init: GlobalInit::None,
                constant: Constant {
                    kind: ValueKind::None,
                    float_kind: IrTypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                },
                address: 0,
                addend: 0,
                first_item: 0,
                item_count: 0,
            };
            crate::compat::cpp_try!(program.declare_global(
                symbol,
                SymbolKind::GlobalDeclaration,
                &global,
            ));
            program.set_symbol_binding(symbol as usize, SBM_INTERNAL);
            crate::compat::cpp_try!(self.0.code_labels_.push(PendingCodeLabel {
                function,
                symbol,
                label,
            }));
        }
        Ok(symbol)
    }
    #[inline(never)]
    pub fn function_symbol(
        &self,
        mut function: &'u FunctionEntity,
    ) -> Result<SymbolId, SymbolFailure> {
        if let Some(denoted) = function.denotes.get() {
            function = denoted;
        }
        let found = self.symbols_.find(ptr::from_ref(function).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let object =
            crate::compat::cpp_try!(self.function_object(function, EntryVariant::Complete));
        let symbol;
        if crate::compat::cpp_try!(self.unit_local_function(function)) {
            let spelling = crate::compat::cpp_try!(self.function_spelling(function));
            symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            drop(spelling);
            let key = crate::compat::cpp_try!(self.local_object(
                object.as_bytes(),
                function.c_linkage.get() && !function.overloadable().get(),
            ));
            self.symbol_objects_.set_at(symbol as usize, key);
        } else {
            let spelling = crate::compat::cpp_try!(self.function_spelling(function));
            symbol = crate::compat::cpp_try!(
                self.external_symbol(object.as_bytes(), spelling.as_bytes())
            );
        }
        crate::compat::cpp_try!(self.symbols_.set(ptr::from_ref(function).cast(), symbol));
        if is_wasm(self.program_.target()) {
            crate::compat::cpp_try!(self.function_bindings(function, symbol, &object));
        }
        if self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved {
            let mut pending = PendingDeclaration {
                symbol,
                function: true,
                variant: EntryVariant::Complete,
                signature: kNoId,
                typed: false,
                r#type: IrType::scalar(IrTypeKind::Void),
                metadata: SymbolMetadata::default(),
                defined_here: false,
            };
            pending.metadata = crate::compat::cpp_try!(self.function_metadata(function, symbol));
            crate::compat::cpp_try!(self.set_pending(symbol, &pending, Some(function)));
        }
        Ok(symbol)
    }
    #[inline(never)]
    pub fn entry_symbol(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
    ) -> Result<SymbolId, SymbolFailure> {
        if variant == EntryVariant::Complete
            || !(function.constructor.get() || function.destructor.get())
        {
            return self.function_symbol(function);
        }
        let symbols = if variant == EntryVariant::Base {
            &self.base_symbols_
        } else {
            &self.deleting_symbols_
        };
        let found = symbols.find(ptr::from_ref(function).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let object = crate::compat::cpp_try!(self.function_object(function, variant));
        let mut spelling = crate::compat::cpp_try!(self.function_spelling(function));
        crate::compat::cpp_try!(spelling.append(if variant == EntryVariant::Base {
            b"__base_entry"
        } else {
            b"__deleting_entry"
        }));
        let symbol;
        if crate::compat::cpp_try!(self.unit_local_function(function)) {
            symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            let key = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
            self.symbol_objects_.set_at(symbol as usize, key);
        } else {
            symbol = crate::compat::cpp_try!(
                self.external_symbol(object.as_bytes(), spelling.as_bytes())
            );
        }
        crate::compat::cpp_try!(symbols.set(ptr::from_ref(function).cast(), symbol));
        if self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved {
            let mut pending = PendingDeclaration {
                symbol,
                function: true,
                variant,
                signature: kNoId,
                typed: false,
                r#type: IrType::scalar(IrTypeKind::Void),
                metadata: SymbolMetadata::default(),
                defined_here: false,
            };
            pending.metadata = crate::compat::cpp_try!(self.function_metadata(function, symbol));
            crate::compat::cpp_try!(self.set_pending(symbol, &pending, Some(function)));
        }
        Ok(symbol)
    }
    #[inline(never)]
    pub fn function_metadata(
        &self,
        function: &'u FunctionEntity,
        symbol: SymbolId,
    ) -> Result<SymbolMetadata, SymbolFailure> {
        let mut metadata = SymbolMetadata::default();
        if IsMain(function, function.base.name.borrow()) && !self.analyzer().c_freestanding() {
            metadata.facts.role = SR_ENTRY;
            metadata.facts.binding = SBM_STRONG;
            metadata.facts.flags = SF_KEEP_ALIAS.0;
            return Ok(metadata);
        }
        if function.c_linkage.get()
            && (function.builtin.get() == BuiltinFunction::None
                || function.builtin.get() == BuiltinFunction::Library)
        {
            metadata.facts.linkage = LLM_C;
        }
        metadata.facts.no_builtin = function.c_linkage.get()
            && function.builtin.get() == BuiltinFunction::None
            && self.analyzer().c_freestanding();
        let array_form = function.allocation.get() == AllocationRole::NewArray
            || function.allocation.get() == AllocationRole::DeleteArray;
        if array_form
            && (self.object_mode_.get()
                || ((symbol as usize) < self.program_.symbols_len()
                    && self.program_.symbol(symbol as usize).kind
                        == SymbolKind::FunctionDefinition))
        {
        } else if function.allocation.get() == AllocationRole::New
            || function.allocation.get() == AllocationRole::NewArray
        {
            metadata.facts.role = SR_ALLOCATE_MEMORY;
        } else if function.allocation.get() != AllocationRole::None {
            metadata.facts.role = SR_FREE_MEMORY;
        } else if function.builtin.get() == BuiltinFunction::Abort && !self.object_mode_.get() {
            metadata.facts.role = SR_TERMINATE;
        }
        if function.allocation.get() == AllocationRole::NewArray
            || function.allocation.get() == AllocationRole::DeleteArray
            || (function.builtin.get() == BuiltinFunction::Abort && !self.object_mode_.get())
        {
            if self.secondary_roles_.len() <= symbol as usize {
                let size = (symbol.wrapping_add(1) as usize)
                    .max(self.secondary_roles_.len().wrapping_mul(2));
                crate::compat::cpp_try!(self.secondary_roles_.resize(size, false));
            }
            self.secondary_roles_.set_bit(symbol as usize, true);
        }
        let mergeable_inline = function.is_inline.get() && !self.analyzer().c_source();
        metadata.facts.binding = if crate::compat::cpp_try!(self.unit_local_function(function)) {
            SBM_INTERNAL
        } else if mergeable_inline || function.instantiated.get() {
            SBM_WEAK
        } else {
            SBM_STRONG
        };
        if metadata.facts.binding != SBM_INTERNAL {
            metadata.facts.visibility = self.function_visibility(function);
        }
        let attributes = self
            .unit_graph()
            .symbol_attributes_copy(ptr::from_ref(&function.base));
        if let Some(attributes) = attributes {
            if let Some(section) = attributes.section {
                let section = section.as_c_str().to_bytes();
                metadata.section = crate::compat::cpp_try!(self.intern_bytes(section));
            }
            if attributes.weak && metadata.facts.binding != SBM_INTERNAL {
                metadata.facts.binding = SBM_WEAK;
                metadata.facts.flags |= SF_REPLACEABLE.0;
            }
        }
        if let Some(owner) = function.base.owner.get()
            && owner.kind == ScopeKind::Class
            && crate::compat::cpp_try!(self.entity_locality(owner.entity.get().must()))
                == Locality::Local
        {
            metadata.facts.flags |= SF_PREFER_LOCAL.0;
        }
        let object = self.symbol_objects_.at(symbol as usize);
        if object != 0 && object != self.program_.symbol(symbol as usize).name {
            metadata.object = object;
        }
        crate::compat::cpp_try!(self.mark_source_inline(function, symbol));
        if function.is_inline.get() {
            metadata.facts.flags |= SF_INLINE_HINT.0;
        }
        if function.no_inline.get() {
            metadata.facts.flags |= SF_NO_INLINE.0;
        }
        if function.cold.get() {
            metadata.facts.flags |= SF_COLD.0;
        }
        if function.used().get() {
            metadata.facts.flags |= SF_OBJECT_ROOT.0;
        }
        let closure = if let Some(owner) = function.base.owner.get()
            && owner.kind == ScopeKind::Class
        {
            let r#type = owner.entity.get().must().r#type.get().must();
            ClassOfRef(r#type)
                .and_then(|cls| self.unit_graph().closure_facts_ref(ptr::from_ref(cls)))
        } else {
            None
        };
        if let Some(closure) = closure
            && closure
                .invoker
                .get()
                .is_some_and(|invoker| ptr::eq(invoker, function))
        {
            metadata.facts.flags |= SF_OBJECT_ROOT.0;
        }
        Ok(metadata)
    }
}
