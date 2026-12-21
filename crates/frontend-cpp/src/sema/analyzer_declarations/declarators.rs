use super::*;
pub(super) fn AbiTagName(
    bytes: &[u8],
    name: &mut crate::compat::byte_string::ByteString,
) -> Result<bool, crate::compat::byte_string::StringError> {
    let mut inside = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'"' {
            inside = !inside;
        } else if inside
            && (c.is_ascii_lowercase()
                || c.is_ascii_uppercase()
                || c == b'_'
                || (c.is_ascii_digit() && !name.is_empty()))
        {
            crate::compat::cpp_try!(name.push_back(c));
        } else if !inside
            && c == b'u'
            && i + 2 < bytes.len()
            && bytes[i + 1] == b'8'
            && bytes[i + 2] == b'"'
        {
            i += 1;
        } else if inside || (c != b' ' && c != b'\t' && c != b'\n') {
            return Ok(false);
        }
        i += 1;
    }
    Ok(!name.is_empty())
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn collect_abi_tags(
        &self,
        mut attribute: Option<RefNode<'a, Attribute>>,
        on_class: bool,
        tags: &mut Vec<crate::compat::byte_string::ByteString>,
        implied: Option<&'a super::super::identifier_table_h::Identifier>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::ast_types_h::AttributeKind;
        use crate::compat::{byte_string::ByteString, vector};
        if attribute.is_none() {
            return Ok(());
        }
        let mut skipped = false;
        while let Some(attr) = attribute {
            let attr_ref = attr.get();
            if attr_ref.kind == AttributeKind::AbiTag && attr_ref.on_class == on_class {
                if !attr_ref.continued {
                    skipped = !tags.is_empty();
                }
                if !skipped {
                    if let Some(expr) = attr_ref.expression.get() {
                        let mut name = ByteString::new();
                        let literal = expr.cast::<super::super::ast_expressions_h::LiteralExpr>();
                        if !crate::compat::cpp_try!(AbiTagName(literal.spelling.bytes(), &mut name))
                        {
                            return Err(Self::error(
                                self,
                                attr_ref.location,
                                super::super::analyzer_h::Message::new(
                                    c"an ABI tag that is no identifier",
                                ),
                            ));
                        }
                        crate::compat::cpp_try!(vector::push_string_copy(tags, &name));
                    } else {
                        let Some(implied) = implied else {
                            return Err(Self::error(
                                self,
                                attr_ref.location,
                                super::super::analyzer_h::Message::new(
                                    c"an ABI tag attribute without arguments outside an inline namespace",
                                ),
                            ));
                        };
                        // C++ push_back(const char*) constructs a temporary
                        // string, then moves it into the vector.
                        crate::compat::cpp_try!(vector::push(
                            tags,
                            crate::compat::cpp_try!(ByteString::from_bytes(
                                implied.spelling_cstr().to_bytes(),
                            )),
                        ));
                    }
                }
            }
            attribute = attr_ref.next.get();
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn declare_abi_tags(
        &self,
        owner: *const std::ffi::c_void,
        tags: &mut Vec<crate::compat::byte_string::ByteString>,
        redeclaration: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        use crate::compat::{byte_string::ByteString, string_sort, vector};
        {
            string_sort::sort(tags, |a, b| a.as_bytes() < b.as_bytes());
            // std::__unique: adjacent_find, then forward move assignment.
            let mut first = 0;
            while first + 1 < tags.len() && tags[first].as_bytes() != tags[first + 1].as_bytes() {
                first += 1;
            }
            if first + 1 < tags.len() {
                let mut dest = first;
                let mut scan = first + 1;
                while scan + 1 < tags.len() {
                    scan += 1;
                    if tags[dest].as_bytes() != tags[scan].as_bytes() {
                        dest += 1;
                        let (head, tail) = tags.split_at_mut(scan);
                        head[dest].move_assign_from(&mut tail[0]);
                    }
                }
                tags.truncate(dest + 1);
            }
        }
        let known = self.graph_.abi_tags_slice(owner);
        if redeclaration {
            for tag in tags.iter() {
                let found = known.is_some_and(|known| {
                    known
                        .iter()
                        .any(|k| tag.as_bytes() == k.as_c_str().to_bytes())
                });
                if !found {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"a redeclaration adding an ABI tag",
                        ),
                    ));
                }
            }
            return Ok(());
        }
        if let Some(known) = known {
            for &entry in known {
                crate::compat::cpp_try!(vector::push(
                    tags,
                    crate::compat::cpp_try!(ByteString::from_bytes(entry.as_c_str().to_bytes())),
                ));
            }
            {
                string_sort::sort(tags, |a, b| a.as_bytes() < b.as_bytes());
                // std::__unique: adjacent_find, then forward move assignment.
                let mut first = 0;
                while first + 1 < tags.len() && tags[first].as_bytes() != tags[first + 1].as_bytes()
                {
                    first += 1;
                }
                if first + 1 < tags.len() {
                    let mut dest = first;
                    let mut scan = first + 1;
                    while scan + 1 < tags.len() {
                        scan += 1;
                        if tags[dest].as_bytes() != tags[scan].as_bytes() {
                            dest += 1;
                            let (head, tail) = tags.split_at_mut(scan);
                            head[dest].move_assign_from(&mut tail[0]);
                        }
                    }
                    tags.truncate(dest + 1);
                }
            }
        }
        let copy = crate::compat::cpp_try!(self.arena_.try_alloc_slice_with(tags.len(), |i| {
            self.copy_label_bytes(tags[i].as_bytes())
        }));
        crate::compat::cpp_try!(self.graph_.set_abi_tags_slice(owner, copy));
        Ok(())
    }
    pub(super) fn record_visibility(
        &self,
        entity: GraphRef<'a, Entity>,
        attribute: RefNode<'a, Attribute>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::ast_expressions_h::LiteralExpr;
        use super::super::ir_symbol_model_h::{SV_DEFAULT, source_visibility};
        let attribute = attribute.get();
        let literal = attribute.expression.get().must().cast::<LiteralExpr>();
        let mut name = ByteString::new();
        let mut visibility = SV_DEFAULT;
        if !TokenSafeSection(literal.spelling.bytes(), &mut name)?
            || !source_visibility(name.as_bytes(), name.len(), &mut visibility)
        {
            return Err(Self::error(
                self,
                attribute.location,
                super::super::analyzer_h::Message::new(
                    c"visibility must be default, internal, hidden or protected",
                ),
            ));
        }
        let conflict =
            self.graph_
                .update_symbol_attributes(entity.as_ptr().cast_const(), |own| {
                    if own.has_visibility && own.visibility != visibility {
                        true
                    } else {
                        own.has_visibility = true;
                        own.visibility = visibility;
                        false
                    }
                })?;
        if conflict {
            return Err(Self::error(
                self,
                attribute.location,
                super::super::analyzer_h::Message::new(
                    c"a visibility attribute conflicting with an earlier declaration's",
                ),
            ));
        }
        Ok(())
    }
    pub(in super::super) fn visibility_attributes(
        &self,
        entity: GraphRef<'a, Entity>,
        mut list: Option<RefNode<'a, Attribute>>,
        on_class: bool,
    ) -> Result<(), AnalyzerFailure> {
        while let Some(attr) = list {
            let attr_ref = attr.get();
            if attr_ref.kind == AttributeKind::Visibility
                && attr_ref.on_class == on_class
                && !(attr_ref.standard && attr_ref.on_type.get())
            {
                self.record_visibility(entity, attr)?;
            }
            list = attr_ref.next.get();
        }
        Ok(())
    }
    pub(in super::super) fn class_linkage_attributes(
        &self,
        entity: GraphRef<'a, super::super::entity_records_h::Entity>,
        list: Option<RefNode<'a, Attribute>>,
        on_class: bool,
        redeclaration: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if list.is_none() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.visibility_attributes(entity, list, on_class));
        let mut tags = Vec::new();
        crate::compat::cpp_try!(self.collect_abi_tags(list, on_class, &mut tags, None));
        let defined = entity.kind() == super::super::entity_records_h::EntityKind::Class
            && !entity.cast::<ClassEntity>().scope.is_null();
        if !tags.is_empty() && !(on_class && defined) {
            crate::compat::cpp_try!(self.declare_abi_tags(
                entity.as_ptr().cast(),
                &mut tags,
                redeclaration,
                location,
            ));
        }
        Ok(())
    }
    pub(in super::super) fn reject_noreturn(
        &self,
        mut list: Option<RefNode<'a, Attribute>>,
        message: &'static std::ffi::CStr,
    ) -> Result<(), AnalyzerFailure> {
        while let Some(attr) = list {
            let attr_ref = attr.get();
            if attr_ref.kind == super::super::ast_types_h::AttributeKind::NoReturn
                && attr_ref.standard
            {
                return Err(Self::error(
                    self,
                    attr_ref.location,
                    super::super::analyzer_h::Message::new(message),
                ));
            }
            list = attr_ref.next.get();
        }
        Ok(())
    }
    #[inline(always)]
    pub(in super::super) fn deduced_capture_type(
        &self,
        specifiers: &super::super::declaration_records_h::Specifiers<'a>,
        declared: &'a super::super::semantic_types_h::Type,
        initializer: RefNode<'a, super::super::ast_types_h::Initializer>,
        direct_clause: Option<Option<Node<'a, super::super::ast_expressions_h::Expr>>>,
        scope: ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        location: u32,
    ) -> Result<
        Option<&'a super::super::semantic_types_h::Type>,
        super::super::analyzer_h::AnalyzerFailure,
    > {
        self.deduced_type(
            specifiers,
            declared,
            Some(initializer),
            direct_clause,
            scope,
            location,
            false,
        )
    }
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(in super::super) fn deduced_type(
        &self,
        specifiers: &super::super::declaration_records_h::Specifiers<'a>,
        declared: &'a super::super::semantic_types_h::Type,
        initializer: Option<RefNode<'a, super::super::ast_types_h::Initializer>>,
        direct_clause: Option<Option<Node<'a, super::super::ast_expressions_h::Expr>>>,
        scope: ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        location: u32,
        array_decomposition: bool,
    ) -> Result<
        Option<&'a super::super::semantic_types_h::Type>,
        super::super::analyzer_h::AnalyzerFailure,
    > {
        use super::super::analysis_records_h::BodyContext;
        use super::super::ast_expressions_h::{BracedInitList, ExprKind};
        use super::super::ast_types_h::InitializerKind;
        use super::super::expression_facts_h::{ValueCategory, kImplicit, kOverloadSet};
        use super::super::semantic_types_h::TypeKind;
        use super::super::template_records_h::TypeList;
        use std::ptr;

        if declared.kind == TypeKind::Array {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"auto deduction for an array object"),
            ));
        }
        let init = initializer.map(RefNode::get);
        let init_kind = if direct_clause.is_some() {
            Some(InitializerKind::Assign)
        } else {
            init.map(|i| i.kind)
        };
        let expression = if let Some(clause) = direct_clause {
            clause
        } else {
            init.and_then(|init| {
                if init.kind == InitializerKind::Assign || init.kind == InitializerKind::Braced {
                    init.expression.get()
                } else if init.kind == InitializerKind::Parenthesized && init.arguments.len() == 1 {
                    init.arguments.get(0).must().get()
                } else {
                    None
                }
            })
        };
        let Some(mut expression) = expression else {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"auto without an initializer of one expression (7.1.6.4p3)",
                ),
            ));
        };
        if ptr::from_ref(declared) == self.decltype_auto_placeholder() {
            if expression.is::<BracedInitList>() {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a braced-init-list deduces no decltype(auto) type",
                    ),
                ));
            }
            if self.template_depth_.get() != 0 || !self.semantic() {
                return self.decltype_type(Some(expression), Some(scope));
            }
            let had_body = !self.body_.is_null();
            let saved_initializing = self.initializing_.get();
            if !had_body {
                self.initializing_.set(initializer);
            }
            let facts = self.with_body_context_if_null(BodyContext::zeroed, || {
                self.typed(Some(expression), scope)
            });
            self.initializing_.set(saved_initializing);
            let Some(facts) = crate::compat::cpp_try!(facts) else {
                return Ok(Some(declared));
            };
            if !crate::compat::cpp_try!(self.check_resolved(expression)) {
                return Ok(Some(declared));
            }
            if had_body {
                facts.or_flags(kImplicit);
            }
            let result = crate::compat::cpp_try!(self.decltype_result(expression, facts));
            if let Some(prior) = self.auto_deduced_.get()
                && !ptr::eq(result.must().canonical_type(), prior.canonical_type())
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"decltype(auto) deduced as different types by one declaration's declarators",
                    ),
                ));
            }
            self.auto_deduced_.set(result);
            if let Some(type_specifier) = specifiers.type_specifier {
                crate::compat::cpp_try!(self.check_placeholder_constraint(
                    Some(type_specifier),
                    result,
                    || Some(scope),
                    location
                ));
            }
            return Ok(result);
        }
        if let Some(list) = expression.downcast::<BracedInitList>() {
            if init_kind != Some(InitializerKind::Braced) {
                return self.list_deduced_type(specifiers, declared, list, Some(scope), location);
            }
            let element = if list.elements.len() == 1 {
                list.get().elements.get(0).must().get()
            } else {
                None
            };
            let Some(element) = element.filter(|element| !element.is::<BracedInitList>()) else {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"direct-list auto requires one expression",
                    ),
                ));
            };
            expression = element;
        }
        let p = crate::compat::cpp_try!(self.replaced_auto(
            declared,
            self.auto_placeholder_ref().must(),
            specifiers.cv,
        ));
        let mut deduced = TypeList::new();
        crate::compat::cpp_try!(deduced.push(None));
        let mut ty: Option<&'a Type> = None;
        let mut category = ValueCategory::PRValue;
        if self.semantic() && self.template_depth_.get() == 0 {
            let had_body = !self.body_.is_null();
            let saved_initializing = self.initializing_.get();
            if !had_body {
                self.initializing_.set(initializer);
            }
            let is_plain_auto = ptr::from_ref(declared) == self.auto_placeholder();
            let facts = self.with_body_context_if_null(BodyContext::zeroed, || {
                if is_plain_auto {
                    self.typed_value(Some(expression), scope)
                } else {
                    self.typed(Some(expression), scope)
                }
            });
            self.initializing_.set(saved_initializing);
            let Some(facts) = crate::compat::cpp_try!(facts) else {
                return Ok(Some(declared));
            };
            if had_body && facts.flags() & kOverloadSet == 0 {
                facts.or_flags(kImplicit);
            }
            if facts.flags() & kOverloadSet != 0 {
                crate::compat::cpp_try!(self.deduce_overloaded(
                    p,
                    facts.functions(),
                    0,
                    &mut deduced,
                ));
            } else {
                if !crate::compat::cpp_try!(self.check_resolved(expression)) {
                    return Ok(Some(declared));
                }
                ty = facts.r#type.get();
                category = facts.category();
            }
        } else {
            ty = crate::compat::cpp_try!(self.decltype_type(Some(expression), Some(scope)));
            let resolved = ty.must();
            if resolved.kind == TypeKind::LValueReference || expression.kind == ExprKind::Id {
                category = ValueCategory::LValue;
            }
            if resolved.is_reference() {
                ty = resolved.element_type();
            }
        }
        if array_decomposition && let Some(array_ty) = ty.filter(|t| t.kind == TypeKind::Array) {
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.qualified(array_ty, specifiers.cv)
            )));
        }
        if let Some(arg_ty) = ty
            && !crate::compat::cpp_try!(self.deduce_argument(p, arg_ty, category, 0, &mut deduced))
        {
            deduced[0] = None;
        }
        let Some(replacing) = deduced[0] else {
            if let Some(dep_ty) = ty
                && self.template_depth_.get() != 0
                && self.dependent_type(dep_ty)
            {
                return Ok(Some(dep_ty));
            }
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"auto deduction fails for the initializer (7.1.6.4p6)",
                ),
            ));
        };
        if let Some(prior) = self.auto_deduced_.get()
            && !ptr::eq(replacing.canonical_type(), prior.canonical_type())
            && (self.template_depth_.get() == 0
                || (!self.dependent_type(replacing) && !self.dependent_type(prior)))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"auto deduced as different types by one declaration's declarators (7.1.6.4p7)",
                ),
            ));
        }
        self.auto_deduced_.set(Some(replacing));
        if let Some(type_specifier) = specifiers.type_specifier {
            crate::compat::cpp_try!(self.check_placeholder_constraint(
                Some(type_specifier),
                Some(replacing),
                || Some(scope),
                location
            ));
        }
        Ok(Some(crate::compat::cpp_try!(self.replaced_auto(
            declared,
            replacing,
            specifiers.cv,
        ))))
    }
    #[inline(never)]
    pub(in super::super) fn replaced_auto(
        &self,
        declared: &'a super::super::semantic_types_h::Type,
        ty: &'a super::super::semantic_types_h::Type,
        cv: u8,
    ) -> Result<&'a super::super::semantic_types_h::Type, AnalyzerFailure> {
        use super::super::semantic_types_h::TypeKind;
        if declared.unqualified.ptr() == self.auto_placeholder()
            || declared.unqualified.ptr() == self.decltype_auto_placeholder()
        {
            return Ok(crate::compat::cpp_try!(
                self.types_.qualified(ty, cv | declared.cv)
            ));
        }
        let element = crate::compat::cpp_try!(self.replaced_auto(
            declared.unqualified_type().element_type().must(),
            ty,
            cv,
        ));
        if declared.kind == TypeKind::Array {
            return Ok(crate::compat::cpp_try!(self.types_.array(
                element,
                declared.bound,
                declared.owner_type(),
            )));
        }
        if declared.kind == TypeKind::Function {
            return Ok(crate::compat::cpp_try!(
                self.types_.function_with_exception(
                    element,
                    declared.param_list(),
                    declared.variadic,
                    declared.function_cv,
                    declared.r#ref,
                    declared.owner_type(),
                )
            ));
        }
        if declared.unqualified_type().kind == TypeKind::MemberPointer {
            let member = crate::compat::cpp_try!(
                self.types_
                    .member_pointer(declared.unqualified_type().owner_type().must(), element,)
            );
            return Ok(crate::compat::cpp_try!(
                self.types_.qualified(member, declared.cv)
            ));
        }
        if !declared.is_reference() {
            let pointer = crate::compat::cpp_try!(self.types_.pointer(element));
            return Ok(crate::compat::cpp_try!(
                self.types_.qualified(pointer, declared.cv)
            ));
        }
        if element.is_reference() {
            return Ok(crate::compat::cpp_try!(self.types_.reference(
                element.element_type().must(),
                declared.kind == TypeKind::RValueReference
                    && element.kind == TypeKind::RValueReference,
            )));
        }
        Ok(crate::compat::cpp_try!(self.types_.reference(
            element,
            declared.kind == TypeKind::RValueReference,
        )))
    }
}
impl<'id, 'g, 'a> CLinkageViews<'id, 'g, 'a> {
    pub(in super::super) fn block_lookup(
        &self,
        decl: &CBlockDeclaration<'id, '_, 'a>,
    ) -> Result<CVisible<'id, 'a>, AnalyzerFailure> {
        let got = self.analyzer.names_.unqualified(
            decl.block.as_ref().parent.get().must(),
            decl.name.key.must(),
            LookupFilter::Ordinary,
        )?;
        let binding = got.binding.map(|r| CLinkageNode(r, self.brand));
        let functions = got.functions.map(|r| CLinkageNode(r, self.brand));
        Ok((binding, functions))
    }
    pub(in super::super) fn overload_match(
        &self,
        decl: &CBlockDeclaration<'id, '_, 'a>,
        binding: CLinkageNode<'id, 'a, Binding>,
    ) -> Option<CLinkageNode<'id, 'a, FunctionList>> {
        self.analyzer
            .names_
            .overload(
                binding.get().declared_in.get().must(),
                decl.name.key.must(),
                decl.function.get().signature.ptr(),
                ptr::null(),
            )
            .map(|r| CLinkageNode(r, self.brand))
    }
    pub(in super::super) fn next_in_chain(
        &self,
        row: CLinkageNode<'id, 'a, FunctionList>,
    ) -> Option<CLinkageNode<'id, 'a, FunctionList>> {
        row.same_link(|r| &r.next)
    }
    pub(in super::super) fn chain_binding(
        &self,
        row: CLinkageNode<'id, 'a, FunctionList>,
    ) -> Option<CLinkageNode<'id, 'a, Binding>> {
        row.same_link(|r| &r.binding)
    }
    pub(in super::super) fn bound_function(
        &self,
        binding: CLinkageNode<'id, 'a, Binding>,
    ) -> CLinkageNode<'id, 'a, FunctionEntity> {
        CLinkageNode(
            binding.0.get_same_link(|b| &b.entity).must().cast(),
            self.brand,
        )
    }
    pub(super) fn binding_type(
        &self,
        binding: CLinkageNode<'id, 'a, Binding>,
    ) -> CLinkageType<'id, 'a> {
        CLinkageType(binding.get().r#type.get().must(), self.brand)
    }
    pub(super) fn block_written_type(
        &self,
        decl: &CBlockDeclaration<'id, '_, 'a>,
    ) -> CLinkageType<'id, 'a> {
        CLinkageType(decl.info.r#type.must(), self.brand)
    }
    pub(in super::super) fn file_written_type(
        &self,
        decl: &CDeclaredLinkage<'id, 'a>,
    ) -> CLinkageType<'id, 'a> {
        CLinkageType(decl.ty, self.brand)
    }
    pub(in super::super) fn function_by_name(
        &self,
        decl: &CBlockDeclaration<'id, '_, 'a>,
    ) -> Option<CLinkageNode<'id, 'a, FunctionEntity>> {
        let index = self
            .analyzer
            .c_function_index_
            .find(decl.name.key.map_or(ptr::null(), ptr::from_ref).cast());
        if index == PointerMap::kMissing {
            return None;
        }
        let function = self.analyzer.c_functions_.at(index as usize);
        Some(CLinkageNode(function, self.brand))
    }
    pub(in super::super) fn denoted(
        &self,
        function: CLinkageNode<'id, 'a, FunctionEntity>,
    ) -> Option<CLinkageNode<'id, 'a, FunctionEntity>> {
        function.same_link(|r| &r.denotes)
    }
    pub(in super::super) fn function_type(
        &self,
        function: CLinkageNode<'id, 'a, FunctionEntity>,
    ) -> Option<CLinkageType<'id, 'a>> {
        function
            .get()
            .base
            .r#type
            .get()
            .map(|ty| CLinkageType(ty, self.brand))
    }
    pub(in super::super) fn compatible_visible<'hold>(
        &'hold mut self,
        binding: CLinkageNode<'id, 'a, Binding>,
        decl: &'hold CBlockDeclaration<'id, '_, 'a>,
    ) -> Result<Option<CCompatibleFunctions<'hold, 'id, 'g, 'a>>, AnalyzerFailure> {
        let prior = self.binding_type(binding);
        let written = self.block_written_type(decl);
        Ok(self.compatible(prior, written)?.map(|mut pair| {
            pair.visible_edge = Some((binding, decl.info));
            pair
        }))
    }
    pub(in super::super) fn compatible<'hold>(
        &'hold mut self,
        prior: CLinkageType<'id, 'a>,
        declared: CLinkageType<'id, 'a>,
    ) -> Result<Option<CCompatibleFunctions<'hold, 'id, 'g, 'a>>, AnalyzerFailure> {
        let rules = self.analyzer.conversions();
        if !rules.c_function_compatible(prior.get(), declared.get())? {
            return Ok(None);
        }
        Ok(Some(CCompatibleFunctions {
            rules,
            prior,
            declared,
            visible_edge: None,
            _query: std::marker::PhantomData,
        }))
    }
    pub(in super::super) fn publish_type(
        &self,
        function: CLinkageNode<'id, 'a, FunctionEntity>,
        ty: CLinkageType<'id, 'a>,
    ) {
        function.0.set_link_ref(|f| &f.base.r#type, Some(ty.get()));
    }
    pub(in super::super) fn publish_denoted(
        &self,
        function: CLinkageNode<'id, 'a, FunctionEntity>,
        target: CLinkageNode<'id, 'a, FunctionEntity>,
    ) {
        function.0.set_same_link(|f| &f.denotes, Some(target.0));
    }
    pub(in super::super) fn global_scope(&self) -> CLinkageNode<'id, 'a, Scope> {
        CLinkageNode(self.analyzer.graph_.global_node().must(), self.brand)
    }
    pub(in super::super) fn file_binding(
        &self,
        scope: CLinkageNode<'id, 'a, Scope>,
        name: CFileName<'_, 'id, '_, 'a>,
    ) -> Option<CLinkageNode<'id, 'a, Binding>> {
        let key = match name {
            CFileName::Block(decl) => decl.name.key.must(),
            CFileName::Function(target) => target.get().base.name.borrow().must(),
        };
        self.analyzer
            .names_
            .find(scope.get(), key)
            .and_then(|row| row.value)
            .map(|binding| CLinkageNode(binding, self.brand))
    }
    pub(in super::super) fn new_global_function(
        &self,
        decl: &CBlockDeclaration<'id, '_, 'a>,
        global: CLinkageNode<'id, 'a, Scope>,
    ) -> Result<CLinkageNode<'id, 'a, FunctionEntity>, AnalyzerFailure> {
        let target = self.analyzer.new_function(
            (decl.specifiers, decl.info),
            decl.name,
            (decl.scope, global.0),
            decl.function.get().signature.get().must(),
            false,
            decl.location,
        )?;
        Ok(CLinkageNode(target, self.brand))
    }
    pub(in super::super) fn record_block(
        &self,
        decl: &CBlockDeclaration<'id, '_, 'a>,
        target: CLinkageNode<'id, 'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        self.analyzer.note_block_linkage(
            target.0.as_graph_ref().upcast(),
            decl.block.as_ref(),
            true,
        )
    }
    pub(in super::super) fn linkage_index(
        &self,
        target: CLinkageNode<'id, 'a, FunctionEntity>,
    ) -> u32 {
        self.analyzer
            .c_function_linkage_index_
            .find(target.identity().cast())
    }
    pub(in super::super) fn remembered_type(&self, index: u32) -> CLinkageType<'id, 'a> {
        let ty = self.analyzer.c_function_linkages_.at(index as usize).r#type;
        CLinkageType(ty, self.brand)
    }
    pub(in super::super) fn transfer_asm_label(
        &self,
        function: CLinkageNode<'id, 'a, FunctionEntity>,
        target: CLinkageNode<'id, 'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let graph = self.analyzer.graph_;
        let target_ptr = target.0.upcast().as_ptr().cast_const();
        if graph.asm_label_cstr(target_ptr).is_none()
            && let Some(label) = graph.asm_label_cstr(function.0.upcast().as_ptr().cast_const())
        {
            graph.set_asm_label(target_ptr, label)?;
        }
        Ok(())
    }
    pub(in super::super) fn remember_function(
        &self,
        target: CLinkageNode<'id, 'a, FunctionEntity>,
        ty: CLinkageType<'id, 'a>,
        file_declared: bool,
    ) -> Result<(), AnalyzerFailure> {
        // Index publication still precedes the append, including on failure.
        self.analyzer.c_function_linkage_index_.set(
            target.identity().cast(),
            self.analyzer.c_function_linkages_.len() as u32,
        )?;
        self.analyzer
            .c_function_linkages_
            .push(super::super::analyzer_h::CFunctionLinkage {
                r#type: ty.get(),
                file_declared,
            })?;
        Ok(())
    }
    pub(in super::super) fn update_remembered_type(&self, index: u32, ty: CLinkageType<'id, 'a>) {
        self.analyzer
            .c_function_linkages_
            .update_at(index as usize, |row| row.r#type = ty.get());
    }
    pub(in super::super) fn file_declared(&self, index: u32) -> bool {
        self.analyzer
            .c_function_linkages_
            .at(index as usize)
            .file_declared
    }
    pub(in super::super) fn mark_file_declared(&self, index: u32) {
        self.analyzer
            .c_function_linkages_
            .update_at(index as usize, |row| row.file_declared = true);
    }
}
pub(super) fn LocalFriendBlock<'a>(
    mut scope: Option<ArenaNode<'a, Scope>>,
) -> Option<ArenaNode<'a, Scope>> {
    while let Some(s) = scope
        && s.kind != ScopeKind::Namespace
    {
        if s.kind == ScopeKind::Block {
            return Some(s);
        }
        scope = s.get_same_link(|s| &s.parent);
    }
    None
}
pub(super) fn CompatibleVariableTypes(a: &Type, b: &Type) -> bool {
    if a.canonical.ptr() == b.canonical.ptr() {
        return true;
    }
    a.array_element().is_some_and(|ea| {
        b.array_element().is_some_and(|eb| {
            ea.canonical.ptr() == eb.canonical.ptr()
                && (!a.has_array_bound() || !b.has_array_bound())
        })
    })
}
pub(super) fn IncompleteCEnum(ty: &Type) -> bool {
    ty.enum_entity()
        .is_some_and(|entity| entity.underlying.is_null())
}
pub(super) fn IncompleteCTentativeType(ty: &Type) -> bool {
    if ty.kind == TypeKind::Array && !ty.has_array_bound() {
        return true;
    }
    // ClassOf, lending the record.
    if let Some(record) = ty.unqualified_type().class_entity() {
        return !record.complete.get();
    }
    IncompleteCEnum(ty)
}
pub(super) fn IsClassObjectType(mut ty: &Type) -> bool {
    if let Some(referee) = ty.referee() {
        ty = referee;
    }
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ty.unqualified_type().kind == TypeKind::Class
}

struct VariableTarget<'a> {
    where_: ArenaNode<'a, Scope>,
    print: ArenaNode<'a, Scope>,
    name: DeclaredName<'a>,
    ty: &'a Type,
    qualified: bool,
    typed_initialization: bool,
    member: bool,
    is_extern: bool,
    inline_member: bool,
    definition: bool,
    initialized_in_class: bool,
    variable: Option<ArenaNode<'a, VariableEntity>>,
}

struct DeclaredVariable<'a> {
    variable: ArenaNode<'a, VariableEntity>,
    ty: &'a Type,
    definition: bool,
    bound_from_list: bool,
}
impl<'a> Analyzer<'a> {
    pub(super) fn enclosing_namespace_node(
        mut scope: ArenaNode<'a, Scope>,
    ) -> ArenaNode<'a, Scope> {
        while scope.kind != ScopeKind::Namespace {
            let Some(parent) = scope.get_same_link(|s| &s.parent) else {
                break;
            };
            scope = parent;
        }
        scope
    }
    #[inline(never)]
    pub(in super::super) fn check_parameter_redeclaration(
        &self,
        name: Option<&'a super::super::identifier_table_h::Identifier>,
        scope: &'a Scope,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if scope.kind != ScopeKind::Block || !super::super::semantic_graph_h::Scope::guarded(scope)
        {
            return Ok(());
        }
        let name = name.must();
        let construct = scope.parent.get().must();
        let mut entry = self.names_.find(construct, name);
        if entry.and_then(|entry| entry.value).is_none()
            && construct.kind == ScopeKind::Block
            && super::super::semantic_graph_h::Scope::guarded(construct)
            && let Some(grandparent) = construct.parent.get()
            && super::super::semantic_graph_h::Scope::selection_init(grandparent)
        {
            entry = self.names_.find(grandparent, name);
        }
        if entry.and_then(|entry| entry.value).is_some() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"redeclaration of a name of the enclosing construct",
                ),
            ));
        }
        Ok(())
    }
    pub(in super::super) fn declare_variable(
        &self,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        structured_binding: bool,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        self.declare_variable_with_alignment(
            s,
            info,
            initializer,
            scope,
            location,
            (structured_binding, None),
        )
    }
    pub(super) fn declare_variable_with_alignment(
        &self,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        (structured_binding, c_alignment): (bool, Option<&AlignmentRequest<'a>>),
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        let target =
            crate::compat::cpp_try!(self.variable_target(s, info, initializer, scope, location));
        let declared = crate::compat::cpp_try!(self.record_variable_definition(
            &target,
            (s, info),
            initializer,
            scope,
            location,
            (structured_binding, c_alignment)
        ));
        let VariableTarget {
            where_,
            print,
            name,
            qualified,
            typed_initialization,
            member,
            inline_member,
            ..
        } = target;
        let where_ref = where_.as_ref();
        let DeclaredVariable {
            variable,
            ty,
            definition,
            ..
        } = declared;
        let variable_ref = variable.as_ref();
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Variable,
            name.key,
            Some(variable.upcast()),
            Some(ty),
        ));
        let binding_ref = binding.as_ref();
        if self.c_source_.get() && s.alias_alignment != 0 {
            self.record_alias_alignment(s, binding_ref, 0)?;
        }
        if let Some(request) = c_alignment {
            self.request_alignment(
                variable_ref,
                request.bytes,
                request.specifier.map(RefNode::get),
            )?;
        }
        Self::print_in_node(print, binding);
        crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
        if where_ref.kind == ScopeKind::Block {
            let cppgm_binding_flag_value = self.names_.dependent_uses() != s.uses;
            crate::semantic_graph_h::Binding::set_dependent(binding_ref, cppgm_binding_flag_value);
        }
        let lookup = if qualified { info.after.must() } else { scope };
        if s.is_constexpr && self.semantic() && self.template_depth_.get() == 0 && !member {
            crate::compat::cpp_try!(self.check_constexpr_variable(variable_ref, location));
        }
        if initializer.is_some()
            && where_ref.kind == ScopeKind::Class
            && !member
            && !qualified
            && !s.is_constexpr
            && !inline_member
            && self.template_depth_.get() == 0
            && ((ty.cv & kConst) == 0
                || (!IsIntegralType(ty) && ty.unqualified_type().kind != TypeKind::Enum))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a static data member initialized in its class must be const integral or constexpr",
                ),
            ));
        }
        let pattern_body = self.body_field(|body| &body.pattern).unwrap_or(false);
        let counted = !self.c_source_.get()
            && (typed_initialization || pattern_body)
            && !self.body_.is_null()
            && where_ref.kind == ScopeKind::Block
            && !s.is_static
            && !s.is_extern
            && !s.is_thread_local;
        if ty.layout_flags.c_variably_modified() {
            self.note_variably_modified_declaration(where_ref);
        }
        if counted && initializer.is_some() {
            where_ref
                .initialized
                .set(where_ref.initialized.get().wrapping_add(1));
            self.switch_mut(|sw| sw.initialized = sw.initialized.wrapping_add(1));
        }
        let ty = crate::compat::cpp_try!(self.apply_variable_initializer(
            &target,
            &declared,
            s,
            initializer,
            binding,
            (lookup, location, pattern_body)
        ));
        if typed_initialization && definition && !member {
            crate::compat::cpp_try!(self.check_destruction(ty, scope.as_ref(), location));
        }
        if self.cxx17_.get()
            && self.body_field(|body| &body.lambda).flatten().is_some()
            && where_ref.kind == ScopeKind::Block
            && definition
            && self.template_depth_.get() == 0
        {
            crate::compat::cpp_try!(self.constexpr_lambda_local(
                variable_ref,
                initializer.map(RefNode::get),
                location,
            ));
        }
        if counted
            && initializer.is_none()
            && !pattern_body
            && (variable_ref
                .constructor
                .get()
                .is_some_and(|ctor| !ctor.trivial.get())
                || Self::nontrivial_destruction(ty))
        {
            where_ref
                .initialized
                .set(where_ref.initialized.get().wrapping_add(1));
            self.switch_mut(|sw| sw.initialized = sw.initialized.wrapping_add(1));
        }
        self.redeclared_.set(target.variable.is_some());
        Ok(Some(binding))
    }

    fn apply_variable_initializer(
        &self,
        target: &VariableTarget<'a>,
        declared: &DeclaredVariable<'a>,
        s: &Specifiers<'a>,
        initializer: Option<RefNode<'a, Initializer>>,
        binding: ArenaNode<'a, Binding>,
        (lookup, location, pattern_body): (ArenaNode<'a, Scope>, u32, bool),
    ) -> Result<&'a Type, AnalyzerFailure> {
        use super::super::declaration_records_h::DeferredBody;
        use super::super::expression_facts_h::kValueDependentUse;
        let VariableTarget {
            where_,
            qualified,
            typed_initialization,
            member,
            inline_member,
            initialized_in_class,
            ..
        } = *target;
        let where_ref = where_.as_ref();
        let DeclaredVariable {
            variable,
            mut ty,
            definition,
            bound_from_list,
        } = *declared;
        let variable_ref = variable.as_ref();
        let binding_ref = binding.as_ref();
        if let Some(init_node) = initializer {
            let init_ref = init_node.get();
            let values = self.names_.value_parameter_uses();
            let uses = self.names_.dependent_uses();
            let mut deferred = false;
            if self.template_depth_.get() != 0
                && where_ref.kind == ScopeKind::Class
                && variable_ref.is_static.get()
                && !qualified
            {
                variable.set_link_ref_node(|v| &v.member_initializer, Some(init_node));
            }
            if typed_initialization {
                if where_ref.kind == ScopeKind::Class && !qualified {
                    variable.set_link_ref_node(|v| &v.member_initializer, Some(init_node));
                }
                // Instantiating a class declares its static member. Its
                // initializer is needed later, unless it supplies the type.
                if s.is_static
                    && s.is_constexpr
                    && !qualified
                    && !s.auto_type
                    && !bound_from_list
                    && Self::instance_class(Some(where_ref))
                {
                    self.defer_member_initializer(variable_ref, lookup)?;
                    return Ok(ty);
                }
                deferred = !crate::compat::cpp_try!(
                    self.typed_initializer(variable, ty, init_ref, lookup, location,)
                );
            }
            if deferred {
                self.update_body(|body| body.pattern = true);
                crate::compat::cpp_try!(self.initializer_names(
                    init_node,
                    lookup,
                    IsClassObjectType(ty),
                ));
                self.update_body(|body| body.pattern = false);
            } else if typed_initialization {
                if bound_from_list {
                    ty = init_ref
                        .expression
                        .get()
                        .must()
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must();
                    if !ty.has_array_bound() {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(c"variable of incomplete type"),
                        ));
                    }
                    variable.set_link_ref(|v| &v.base.r#type, Some(ty));
                    binding.set_link_ref(|b| &b.r#type, Some(ty));
                    if self.c_source_.get()
                        && where_ref.kind == ScopeKind::Namespace
                        && !self.c_variable_linkages_.is_empty()
                    {
                        self.note_c_variable_linkage(variable, ty, where_ref, location)?;
                    }
                }
            } else if member && self.semantic() && !qualified {
                variable.set_link_ref_node(|v| &v.member_initializer, Some(init_node));
                crate::compat::cpp_try!(self.deferred_.push(DeferredBody {
                    function: None,
                    r#type: Some(ty),
                    parameters: None,
                    body: None,
                    print: Some(lookup),
                    parent: Some(lookup),
                    member: Some(variable),
                    constant: None,
                }));
            } else {
                crate::compat::cpp_try!(self.initializer_names(
                    init_node,
                    lookup,
                    IsClassObjectType(ty),
                ));
            }
            let initial = init_ref
                .expression
                .get()
                .and_then(|expr| expr.get().facts.get());
            if variable_ref.is_constexpr.get()
                || ((ty.cv & kConst) != 0 && (IsIntegralType(ty) || ty.kind == TypeKind::Enum))
            {
                let cppgm_binding_flag_value = self.names_.value_parameter_uses() != values
                    || self.names_.dependent_uses() != uses
                    || initial.is_some_and(|facts| (facts.flags() & kValueDependentUse) != 0);
                crate::semantic_graph_h::Binding::set_value_dependent(
                    binding_ref,
                    cppgm_binding_flag_value,
                );
            }
            if self.semantic()
                && self.template_depth_.get() != 0
                && where_ref.kind == ScopeKind::Class
                && variable_ref.is_static.get()
                && variable_ref.is_constexpr.get()
                && !qualified
                && !Binding::value_dependent(binding_ref)
                && ClassOfRef(ty).is_some()
                && !self.dependent_type(ty)
            {
                crate::compat::cpp_try!(
                    self.record_fixed_class_initializer(variable, init_ref, lookup,)
                );
            }
            if self.semantic()
                && self.template_depth_.get() != 0
                && pattern_body
                && where_ref.kind == ScopeKind::Block
                && (ty.cv & kConst) != 0
                && (IsIntegralType(ty) || ty.kind == TypeKind::Enum)
                && !crate::semantic_graph_h::Binding::dependent(binding_ref)
                && !crate::semantic_graph_h::Binding::value_dependent(binding_ref)
            {
                let operand = if init_ref.kind == InitializerKind::Parenthesized {
                    if init_ref.arguments.len() == 1 {
                        init_ref.arguments.get(0).and_then(|a| a.get())
                    } else {
                        None
                    }
                } else {
                    init_ref.expression.get()
                };
                if operand.is_some() {
                    let cppgm_binding_flag_value = crate::compat::cpp_try!(
                        self.instantiation_dependent(operand, lookup.as_ref(), false)
                    );
                    crate::semantic_graph_h::Binding::set_value_dependent(
                        binding_ref,
                        cppgm_binding_flag_value,
                    );
                }
                if !crate::semantic_graph_h::Binding::value_dependent(binding_ref)
                    && operand.is_some()
                {
                    let depth = self.template_depth_.get();
                    self.template_depth_.set(0);
                    crate::compat::cpp_try!(
                        self.initialize_variable(variable, ty, init_ref, lookup, location,)
                    );
                    crate::compat::cpp_try!(self.record_constant_initializer(
                        variable.as_in_arena(),
                        Some(init_ref),
                        Some(lookup),
                    ));
                    self.template_depth_.set(depth);
                }
            }
            if self.template_depth_.get() == 0 && !deferred {
                crate::compat::cpp_try!(self.record_constant_initializer(
                    variable.as_in_arena(),
                    Some(init_ref),
                    Some(lookup),
                ));
            }
            if self.semantic()
                && self.template_depth_.get() == 0
                && where_ref.kind == ScopeKind::Class
                && !member
                && !qualified
                && !s.is_constexpr
                && !inline_member
                && variable_ref.constant.get() == ConstantState::None
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a static data member's in-class initializer is not a constant expression",
                    ),
                ));
            }
        } else if typed_initialization && definition && !initialized_in_class {
            self.expression_scope_.set(Some(lookup));
            crate::compat::cpp_try!(self.default_initialize(variable_ref, ty, location));
            if variable_ref.is_constexpr.get()
                || variable_ref.is_constinit().get()
                || variable_ref
                    .constructor
                    .get()
                    .is_some_and(|ctor| ctor.is_consteval().get())
            {
                crate::compat::cpp_try!(self.record_constant_initializer(
                    variable.as_in_arena(),
                    None,
                    Some(lookup),
                ));
            }
        }

        Ok(ty)
    }

    fn record_variable_definition(
        &self,
        target: &VariableTarget<'a>,
        (s, info): (&Specifiers<'a>, &DeclaratorInfo<'a>),
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        (structured_binding, c_alignment): (bool, Option<&AlignmentRequest<'a>>),
    ) -> Result<DeclaredVariable<'a>, AnalyzerFailure> {
        let VariableTarget {
            where_,
            name,
            mut ty,
            qualified,
            typed_initialization,
            member,
            is_extern,
            inline_member,
            mut definition,
            variable,
            ..
        } = *target;
        let where_ref = where_.as_ref();
        let variable = if let Some(earlier) = variable {
            ty = self.redeclare_variable(
                earlier,
                ty,
                (s, info),
                where_ref,
                (qualified, initializer.is_some(), &mut definition),
                location,
            )?;
            earlier
        } else {
            crate::compat::cpp_try!(self.new_variable(
                s,
                (info.asm_label, &name),
                where_,
                ty,
                super::VariableStorage {
                    is_extern,
                    member,
                    initialized: initializer.is_some()
                },
                (location, structured_binding),
            ))
            .must()
        };
        let variable_ref = variable.as_ref();
        if self.c_source_.get()
            && if where_ref.kind == ScopeKind::Block {
                is_extern
            } else {
                where_ref.kind == ScopeKind::Namespace && !self.c_variable_linkages_.is_empty()
            }
        {
            self.note_c_variable_linkage(variable, ty, where_ref, location)?;
        }
        if self.c_source_.get()
            && (c_alignment.is_some()
                || variable_ref.alignment_request.get() != 0
                || s.alias_alignment != 0)
            && variable_ref.base.owner.get().must().kind == ScopeKind::Namespace
        {
            self.check_c_alignment(
                variable_ref,
                ty,
                c_alignment,
                definition && initializer.is_some(),
                if s.r#type.is_some_and(|st| ptr::eq(ty, st)) {
                    s.alias_alignment
                } else {
                    0
                },
                location,
            )?;
        }
        let c_tentative = self.c_source_.get()
            && where_ref.kind == ScopeKind::Namespace
            && definition
            && initializer.is_none();
        let deferred_tentative =
            c_tentative && self.defer_c_tentative_definition(variable, location)?;
        let bound_from_list = crate::compat::cpp_try!(self.check_variable_object(
            s,
            ty,
            where_ref,
            initializer,
            super::ObjectInitialization {
                member,
                definition: definition && !deferred_tentative,
                typed_initialization
            },
            location,
        ));
        if (qualified
            || (inline_member
                && self
                    .template_scope_
                    .get()
                    .is_none_or(|ts| !ptr::eq(ts.as_ptr(), scope.as_ptr()))))
            && definition
            && self.template_depth_.get() != 0
            && Self::templated_class(Some(where_ref))
        {
            let facts = crate::compat::cpp_try!(self.variable_template_facts(variable));
            facts.set_link_ref_node(
                |f| &f.initializer,
                if qualified { initializer } else { None },
            );
            facts.set_link_node(|f| &f.bound, info.bound);
            facts.set_same_link(
                |f| &f.parameters,
                if scope.kind == ScopeKind::TemplateParameters {
                    Some(scope)
                } else {
                    None
                },
            );
            facts.set_same_link(|f| &f.scope, info.after);
            let facts_ref = facts.as_ref();
            facts_ref.location().set(location);
            facts_ref.definition_ordinal.set(self.definition_point());
        }
        if self.c_source_.get() && where_ref.kind == ScopeKind::Namespace && definition {
            variable_ref.c_tentative().set(initializer.is_none());
        }
        variable_ref
            .defined
            .set(variable_ref.defined.get() || definition);
        if !self.c_inline_constraint_.is_null() && definition {
            self.note_c_inline_object(
                variable_ref.base.r#type.get().must(),
                variable_ref.base.owner.get().must(),
                variable_ref.is_static.get() || variable_ref.is_thread_local().get(),
                location,
            );
        }
        variable_ref
            .is_constexpr
            .set(variable_ref.is_constexpr.get() || s.is_constexpr);
        variable_ref
            .inline_member_definition()
            .set(variable_ref.inline_member_definition().get() || inline_member);
        variable_ref
            .is_inline()
            .set(variable_ref.is_inline().get() || (self.hosted_.get() && s.is_inline));
        variable_ref
            .is_constinit()
            .set(variable_ref.is_constinit().get() || s.is_constinit);
        variable_ref
            .is_mutable
            .set(variable_ref.is_mutable.get() || s.is_mutable);
        if self
            .template_scope_
            .get()
            .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
            && !qualified
            && (where_ref.kind == ScopeKind::Namespace
                || (where_ref.kind == ScopeKind::Class && s.is_static))
        {
            if !self.cxx14_.get()
                && let Some(positions) = self.positions_.get()
            {
                let message = c"variable templates are a C++14 extension";
                if !positions.allow_cxx_extension(location, 14, message, true)? {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(message),
                    ));
                }
            }
            crate::compat::cpp_try!(self.declare_variable_template(
                variable,
                initializer,
                scope,
                scope,
                location,
            ));
        } else if self
            .template_scope_
            .get()
            .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
            && qualified
        {
            let found = crate::compat::cpp_try!(self.names_.qualified(
                where_ref,
                name.key.must(),
                LookupFilter::Ordinary,
            ));
            if Self::variable_template_of(found.binding.map(ArenaNode::as_ref)).is_some() {
                crate::compat::cpp_try!(self.declare_variable_template(
                    variable,
                    initializer,
                    scope,
                    info.after.must(),
                    location,
                ));
            }
        }

        Ok(DeclaredVariable {
            variable,
            ty,
            definition,
            bound_from_list,
        })
    }

    fn variable_target(
        &self,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<VariableTarget<'a>, AnalyzerFailure> {
        if s.is_consteval {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"consteval requires a function declaration",
                ),
            ));
        }
        if s.is_inline
            && !self.cxx17_.get()
            && let Some(positions) = self.positions_.get()
        {
            let message = c"inline variables are a C++17 extension";
            if !positions.allow_cxx_extension(location, 17, message, true)? {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(message),
                ));
            }
        }
        let mut ty = info.r#type.must();
        if s.is_constexpr {
            ty = crate::compat::cpp_try!(self.types_.qualified(ty, kConst));
        }
        let mut where_ = self.declaration_scope_node(scope);
        let mut print = scope;
        let qualified = info.qualifier.is_some();
        if qualified {
            where_ = crate::compat::cpp_try!(self.declarator_target(
                info.name.map(RefNode::get),
                info.qualifier,
                scope,
                location,
            ));
            print = where_;
        }
        let where_ref = where_.as_ref();
        let typed_initialization = self.semantic()
            && self.template_depth_.get() == 0
            && (where_ref.kind != ScopeKind::Class
                || qualified
                || (s.is_static && (initializer.is_some() || (self.hosted_.get() && s.is_inline))));
        let mut name =
            crate::compat::cpp_try!(self.declared_name(info.name.must().get(), where_ref));
        if name.label.is_some()
            && name.kind == NameComponentKind::Identifier
            && !qualified
            && where_ref.kind == ScopeKind::Class
            && !s.is_static
            && !where_ref
                .entity
                .get_as::<ClassEntity>()
                .must()
                .user_declared_constructor
                .get()
        {
            name = DeclaredName {
                key: info.name.must().get().last_component().identifier(),
                label: None,
                kind: name.kind,
            };
        }
        if name.label.is_some() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"invalid variable name"),
            ));
        }
        if !qualified {
            crate::compat::cpp_try!(self.check_template_parameter_name(
                Some(scope.as_ref()),
                name.key,
                location,
            ));
        }
        if super::super::conversions_h::IsVoid(ty)
            && !(self.c_source_.get()
                && s.is_extern
                && initializer.is_none()
                && where_ref.kind != ScopeKind::Class)
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"variable of type void"),
            ));
        }
        let member = where_ref.kind == ScopeKind::Class && !s.is_static;
        if member {
            crate::compat::cpp_try!(self.check_type_packs(Some(ty), location));
        }
        if member
            && !qualified
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a non-static data member cannot be a template",
                ),
            ));
        }
        let is_extern =
            s.is_extern || (self.linkage_extern_.get() && where_ref.kind == ScopeKind::Namespace);
        if s.is_constinit
            && ((member && !qualified)
                || (where_ref.kind == ScopeKind::Block
                    && !s.is_static
                    && !s.is_thread_local
                    && !is_extern))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"__constinit requires a variable with static or thread storage duration",
                ),
            ));
        }
        let inline_member = self.hosted_.get()
            && (s.is_inline || (self.cxx17_.get() && s.is_constexpr))
            && s.is_static
            && where_ref.kind == ScopeKind::Class
            && !qualified;
        let mut definition = ((where_ref.kind != ScopeKind::Class || qualified)
            && (!is_extern || initializer.is_some()))
            || inline_member;
        crate::compat::cpp_try!(self.check_variable_specifiers(
            s,
            ty,
            where_ref,
            super::VariableDeclaration {
                qualified,
                member,
                definition,
                initialized: initializer.is_some()
            },
            location,
        ));
        crate::compat::cpp_try!(self.check_parameter_redeclaration(name.key, where_ref, location));
        let c_visible = if self.c_source_.get() && s.is_extern && where_ref.kind == ScopeKind::Block
        {
            self.names_
                .unqualified(where_ref, name.key.must(), LookupFilter::Ordinary)?
                .binding
        } else {
            None
        };
        let variable = crate::compat::cpp_try!(self.earlier_variable(
            s,
            &name,
            where_,
            (qualified, initializer.is_some(), &mut definition),
            location,
            c_visible,
        ));
        if let Some(earlier) = variable {
            let earlier_ref = earlier.as_ref();
            if self.c_source_.get() {
                ty = self.c_variable_declaration_type(
                    earlier_ref,
                    ty,
                    where_ref,
                    c_visible,
                    location,
                )?;
            } else if ty.kind == TypeKind::Array
                && !ty.has_array_bound()
                && CompatibleVariableTypes(earlier_ref.base.r#type.get().must(), ty)
            {
                ty = earlier_ref.base.r#type.get().must();
            }
        }
        ty = crate::compat::cpp_try!(self.complete_array_from_initializer(
            ty,
            initializer.map(RefNode::get),
            typed_initialization,
        ));

        let initialized_in_class = qualified
            && where_ref.kind == ScopeKind::Class
            && variable.is_some_and(|v| {
                let v = v.as_ref();
                v.is_static.get()
                    && (v.constant.get() == ConstantState::Value || v.is_constexpr.get())
            });
        if initialized_in_class && initializer.is_some() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"the definition of a static data member initialized in its class repeats the initializer",
                ),
            ));
        }
        if initialized_in_class
            && self.cxx17_.get()
            && variable.must().as_ref().is_inline().get()
            && initializer.is_none()
        {
            definition = false;
        }

        Ok(VariableTarget {
            where_,
            print,
            name,
            ty,
            qualified,
            typed_initialization,
            member,
            is_extern,
            inline_member,
            definition,
            initialized_in_class,
            variable,
        })
    }

    pub(super) fn c_variable_linkage(&self, name: Option<&Identifier>) -> Option<usize> {
        let index = self
            .c_variable_linkage_index_
            .find(name.map_or(ptr::null(), ptr::from_ref).cast());
        (index != PointerMap::kMissing).then_some(index as usize)
    }
    pub(super) fn c_variable_declaration_type(
        &self,
        variable: &'a VariableEntity,
        ty: &'a Type,
        where_: &'a Scope,
        visible: Option<ArenaNode<'a, Binding>>,
        location: u32,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let mut prior = variable.base.r#type.get().must();
        if where_.kind == ScopeKind::Block {
            let Some(visible) = visible else {
                return Ok(ty);
            };
            if visible.as_ref().entity.ptr().cast_const() != ptr::from_ref(&variable.base) {
                return Ok(ty);
            }
            prior = visible.as_ref().r#type.get().must();
        } else if let Some(index) = self.c_variable_linkage(variable.base.name.borrow())
            && !self.c_variable_linkages_.at(index).file_declared
        {
            return Ok(ty);
        }
        let rules = self.conversions();
        if !rules.c_type_compatible(prior, ty, false)? {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"conflicting declaration of a variable"),
            ));
        }
        rules.c_composite_type(prior, ty)
    }
}
