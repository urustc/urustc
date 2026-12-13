use super::*;
impl<'a> Analyzer<'a> {
    pub(in super::super) fn check_member_overload(
        &self,
        scope: &'a Scope,
        key: &'a Identifier,
        ty: &'a Type,
        is_static: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let canonical = crate::compat::cpp_try!(self.declared_type(ty));
        let result = if ptr::from_ref(key)
            == self
                .conversion_key_
                .get()
                .map_or(ptr::null(), ptr::from_ref)
        {
            canonical.element_type().unwrap()
        } else {
            self.types_
                .fundamental_ref(super::super::fundamental_type_h::FundamentalType::Void)
                .unwrap()
        };
        let plain = !is_static && canonical.r#ref == RefQualifier::None;
        let params = canonical.param_list();
        for cv in 0..=(kConst | kVolatile) {
            for ref_ in [
                RefQualifier::None,
                RefQualifier::LValue,
                RefQualifier::RValue,
            ] {
                if plain
                    && if ref_ == RefQualifier::None {
                        cv != 0 || canonical.function_cv == 0
                    } else {
                        self.ref_qualified_members_.get() == 0
                    }
                {
                    continue;
                }
                let Some(signature) =
                    self.types_
                        .find_function(result, params, canonical.variadic, cv, ref_)
                else {
                    continue;
                };
                let Some(node) = self.names_.overload(scope, key, signature, ptr::null()) else {
                    continue;
                };
                let Some(other) = node
                    .binding
                    .get()
                    .and_then(|b| b.entity.get_as::<FunctionEntity>())
                else {
                    continue;
                };
                if !ptr::eq(other.base.owner.ptr(), scope) || other.templated.get() {
                    continue;
                }
                if other.is_static.get() != is_static {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"a static and a non-static member function with the same parameters",
                        ),
                    ));
                }
                if (ref_ == RefQualifier::None) != (canonical.r#ref == RefQualifier::None) {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"member functions with the same parameters, some with a ref-qualifier and some without",
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}
pub(super) fn WrittenInitializerList<'a>(
    initializer: Option<RefNode<'a, Initializer>>,
) -> Option<Node<'a, super::super::ast_expressions_h::BracedInitList>> {
    let init = initializer?.get();
    if matches!(init.kind, InitializerKind::Assign | InitializerKind::Braced) {
        init.expression
            .get()
            .and_then(|e| e.downcast::<super::super::ast_expressions_h::BracedInitList>())
    } else {
        None
    }
}
pub(super) fn DeclaratorId<'a>(
    mut d: Option<RefNode<'a, Declarator>>,
) -> Option<RefNode<'a, Name>> {
    while let Some(part) = d {
        if let Some(name) = part.get().name.get() {
            return Some(name);
        }
        d = part.get().nested.get();
    }
    None
}
pub(super) fn AlignmentSpecifier<'a>(
    mut list: Option<RefNode<'a, Attribute>>,
) -> Option<RefNode<'a, Attribute>> {
    while let Some(attr) = list {
        if attr.kind == AttributeKind::Alignas && !attr.gnu {
            return Some(attr);
        }
        list = attr.get().next.get();
    }
    None
}
pub(super) fn StandardNoReturn(mut list: Option<RefNode<'_, Attribute>>) -> bool {
    while let Some(attr) = list {
        if attr.kind == AttributeKind::NoReturn && attr.standard {
            return true;
        }
        list = attr.get().next.get();
    }
    false
}
pub(super) fn DeclaratorStandardNoReturn(mut d: Option<RefNode<'_, Declarator>>) -> bool {
    while let Some(part) = d {
        if StandardNoReturn(part.get().attributes.get()) {
            return true;
        }
        d = part.get().nested.get();
    }
    false
}
pub(super) fn DeclarationAttribute<'a>(
    leading: Option<RefNode<'a, Attribute>>,
    declarator: Option<RefNode<'a, Declarator>>,
    kind: AttributeKind,
) -> Option<RefNode<'a, Attribute>> {
    let mut attribute = leading;
    while let Some(attr) = attribute {
        if attr.kind == kind {
            return Some(attr);
        }
        attribute = attr.get().next.get();
    }
    let mut part = declarator;
    while let Some(d) = part {
        let mut attribute = d.get().attributes.get();
        while let Some(attr) = attribute {
            if attr.kind == kind {
                return Some(attr);
            }
            attribute = attr.get().next.get();
        }
        part = d.get().nested.get();
    }
    None
}
pub(super) fn TokenSafeSection(
    spelling: &[u8],
    name: &mut ByteString,
) -> Result<bool, AnalyzerFailure> {
    let mut inside = false;
    for &c in spelling {
        if c == b'"' {
            inside = !inside;
        } else if inside && (c.is_ascii_alphanumeric() || c == b'_' || c == b'.') {
            crate::compat::cpp_try!(name.push_back(c));
        } else if inside || (c != b' ' && c != b'\t' && c != b'\n') {
            return Ok(false);
        }
    }
    Ok(!name.is_empty())
}
pub(super) fn CSymbolAttributeTarget<'a>(
    entity: GraphRef<'a, Entity>,
    c_source: bool,
) -> GraphRef<'a, Entity> {
    if c_source
        && let Some(function) = entity.downcast::<FunctionEntity>()
        && let Some(target) = function.get().denotes.handle()
    {
        return target.upcast();
    }
    entity
}

struct DeclarationAttributes<'a> {
    decl_attributes: Option<RefNode<'a, Attribute>>,
    declaration_alignment: Option<RefNode<'a, Attribute>>,
    alignment: u64,
    c_standard_alignment: u32,
    packed: bool,
    no_inline: bool,
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn symbol_attributes(
        &self,
        entity: GraphRef<'a, Entity>,
        leading: Option<RefNode<'a, Attribute>>,
        declarator: Option<RefNode<'a, Declarator>>,
        visibility: super::super::visibility_pragma_h::VisibilityPragma,
    ) -> Result<(), AnalyzerFailure> {
        let mut has_attrs = leading.is_some();
        if !has_attrs {
            let mut part = declarator;
            while let Some(d) = part {
                if !d.get().attributes.is_null() {
                    has_attrs = true;
                    break;
                }
                part = d.get().nested.get();
            }
        }
        if !has_attrs {
            if visibility.specified
                && entity
                    .get()
                    .owner
                    .get()
                    .is_some_and(|o| o.kind == ScopeKind::Namespace)
                && matches!(entity.kind(), EntityKind::Variable | EntityKind::Function)
            {
                self.graph_
                    .default_symbol_visibility(entity.as_ptr().cast_const(), visibility.value)?;
            }
            return Ok(());
        }
        if super::super::target_model_h::is_wasm(self.graph_.types.target()) {
            crate::compat::cpp_try!(self.wasm_binding_attributes(entity, leading, declarator));
        }
        crate::compat::cpp_try!(self.apply_symbol_attributes(entity, leading));
        let mut part = declarator;
        while let Some(d) = part {
            crate::compat::cpp_try!(self.apply_symbol_attributes(entity, d.get().attributes.get()));
            part = d.get().nested.get();
        }
        if visibility.specified
            && entity
                .get()
                .owner
                .get()
                .is_some_and(|o| o.kind == ScopeKind::Namespace)
            && matches!(entity.kind(), EntityKind::Variable | EntityKind::Function)
        {
            self.graph_
                .default_symbol_visibility(entity.as_ptr().cast_const(), visibility.value)?;
        }
        let mut tags = Vec::new();
        crate::compat::cpp_try!(self.collect_abi_tags(leading, false, &mut tags, None));
        part = declarator;
        while let Some(d) = part {
            crate::compat::cpp_try!(self.collect_abi_tags(
                d.get().attributes.get(),
                false,
                &mut tags,
                None,
            ));
            part = d.get().nested.get();
        }
        if tags.is_empty() {
            return Ok(());
        }
        let data_member = entity
            .downcast::<VariableEntity>()
            .is_some_and(|var| var.get().member.get());
        let location = declarator.map_or(0, |d| d.location);
        if !matches!(entity.kind(), EntityKind::Function | EntityKind::Variable) || data_member {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"an ABI tag on a declaration of no function, variable or class",
                ),
            ));
        }
        self.declare_abi_tags(
            entity.as_ptr().cast(),
            &mut tags,
            self.redeclared_.get(),
            location,
        )
    }

    fn apply_symbol_attributes(
        &self,
        entity: GraphRef<'a, Entity>,
        mut list: Option<RefNode<'a, Attribute>>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::ast_expressions_h::LiteralExpr;
        use super::super::target_model_h::{ObjectFormat, describe};

        while let Some(attr_node) = list {
            let attribute = attr_node.get();
            if attribute.kind == AttributeKind::Used
                && self.c_source_.get()
                && let Some(var) = entity.downcast::<VariableEntity>()
                && (entity
                    .get()
                    .owner
                    .get()
                    .is_some_and(|o| o.kind == ScopeKind::Namespace)
                    || var.get().is_static.get())
                && !(attribute.standard && attribute.on_type.get())
            {
                self.graph_
                    .update_symbol_attributes(entity.as_ptr().cast_const(), |own| {
                        own.used = true;
                    })?;
                list = attribute.next.get();
                continue;
            }
            if attribute.kind == AttributeKind::ObjectAlias {
                crate::compat::cpp_try!(self.object_alias_attribute(entity, attr_node));
                list = attribute.next.get();
                continue;
            }
            if attribute.kind == AttributeKind::Startup || attribute.kind == AttributeKind::Shutdown
            {
                let owner = entity
                    .get()
                    .owner
                    .handle()
                    .map(|h| self.arena_.own_graph(h));
                crate::compat::cpp_try!(self.startup_attribute(entity, owner, attr_node));
                list = attribute.next.get();
                continue;
            }
            if attribute.kind == AttributeKind::Visibility {
                if !attribute.on_class
                    && !(attribute.standard && attribute.on_type.get())
                    && matches!(entity.kind(), EntityKind::Function | EntityKind::Variable)
                {
                    self.record_visibility(
                        CSymbolAttributeTarget(entity, self.c_source_.get()),
                        attr_node,
                    )?;
                }
                list = attribute.next.get();
                continue;
            }
            if (attribute.kind != AttributeKind::Weak && attribute.kind != AttributeKind::Section)
                || (attribute.standard && attribute.on_type.get())
            {
                list = attribute.next.get();
                continue;
            }
            let object = entity.downcast::<VariableEntity>();
            let variable = object.is_some();
            if !variable && entity.kind() != EntityKind::Function {
                if attribute.kind == AttributeKind::Section {
                    return Err(Self::error(
                        self,
                        attribute.location,
                        super::super::analyzer_h::Message::new(
                            c"a section attribute on a declaration of no object",
                        ),
                    ));
                }
                list = attribute.next.get();
                continue;
            }
            if !variable
                && attribute.kind == AttributeKind::Section
                && describe(self.types_.target()).object_format != ObjectFormat::Elf
            {
                list = attribute.next.get();
                continue;
            }
            let internal = if let Some(var) = object {
                var.get().internal_linkage.get()
            } else {
                entity.cast::<FunctionEntity>().get().internal_linkage.get()
            };
            let home = entity.get().owner.get().must().kind;
            let static_storage = object.is_none_or(|var| {
                let v = var.get();
                home == ScopeKind::Namespace
                    || v.is_static.get()
                    || v.is_extern.get()
                    || v.is_thread_local().get()
            });
            if attribute.kind == AttributeKind::Weak {
                if internal
                    || !static_storage
                    || (variable && home != ScopeKind::Namespace && home != ScopeKind::Class)
                {
                    return Err(Self::error(
                        self,
                        attribute.location,
                        super::super::analyzer_h::Message::new(
                            c"a weak declaration of an entity without external linkage",
                        ),
                    ));
                }
                let target = CSymbolAttributeTarget(entity, self.c_source_.get());
                self.graph_
                    .update_symbol_attributes(target.as_ptr().cast_const(), |own| {
                        own.weak = true;
                    })?;
                list = attribute.next.get();
                continue;
            }
            if !static_storage {
                return Err(Self::error(
                    self,
                    attribute.location,
                    super::super::analyzer_h::Message::new(
                        c"a section attribute on a variable without static storage duration",
                    ),
                ));
            }
            if object.is_some_and(|var| var.get().is_thread_local().get()) {
                return Err(Self::error(
                    self,
                    attribute.location,
                    super::super::analyzer_h::Message::new(
                        c"a section attribute on a thread-local variable is not supported",
                    ),
                ));
            }
            let mut name = ByteString::new();
            let spelling = attribute
                .expression
                .get()
                .must()
                .cast::<LiteralExpr>()
                .get()
                .spelling
                .bytes();
            if !crate::compat::cpp_try!(TokenSafeSection(spelling, &mut name)) {
                return Err(Self::error(
                    self,
                    attribute.location,
                    super::super::analyzer_h::Message::new(
                        c"a section name outside ASCII letters, digits, `_` and `.`",
                    ),
                ));
            }
            let existing = crate::compat::cpp_try!(
                self.graph_
                    .update_symbol_attributes(entity.as_ptr().cast_const(), |own| own.section,)
            );
            if let Some(section) = existing
                && name.as_bytes() != section.as_c_str().to_bytes()
            {
                return Err(Self::error(
                    self,
                    attribute.location,
                    super::super::analyzer_h::Message::new(
                        c"a section attribute conflicting with an earlier declaration's",
                    ),
                ));
            }
            if existing.is_none() {
                let copied = crate::compat::cpp_try!(self.copy_label_bytes(name.as_bytes()));
                crate::compat::cpp_try!(
                    self.graph_
                        .update_symbol_attributes(entity.as_ptr().cast_const(), |own| own
                            .section =
                            Some(copied),)
                );
            }
            list = attribute.next.get();
        }
        Ok(())
    }

    pub(in super::super) fn effect_attributes(
        &self,
        function: &FunctionEntity,
        leading: Option<RefNode<'a, Attribute>>,
        declarator: Option<RefNode<'a, Declarator>>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::function_records_h::FunctionEffect;
        let apply = |mut list: Option<RefNode<'a, Attribute>>| -> Result<(), AnalyzerFailure> {
            while let Some(attr_node) = list {
                let attribute = attr_node.get();
                if attribute.kind == AttributeKind::NoReturn
                    && attribute.standard
                    && (attribute.on_type.get() || attribute.on_class)
                {
                    return Err(Self::error(
                        self,
                        attribute.location,
                        super::super::analyzer_h::Message::new(
                            c"noreturn attribute applied to a type",
                        ),
                    ));
                }
                let effect = if attribute.kind == AttributeKind::Const {
                    FunctionEffect::ReadNone
                } else if attribute.kind == AttributeKind::Pure {
                    FunctionEffect::ReadOnly
                } else {
                    FunctionEffect::Default
                };
                if effect.0 > function.effects.get().0 {
                    function.effects.set(effect);
                }
                match attribute.kind {
                    AttributeKind::ExcludeFromExplicitInstantiation => {
                        function.excluded_instantiation().set(true)
                    }
                    AttributeKind::AlwaysInline => function.always_inline().set(true),
                    AttributeKind::NoInline => function.no_inline.set(true),
                    AttributeKind::Unavailable => function.unavailable().set(true),
                    AttributeKind::GnuInline => function.gnu_inline().set(true),
                    AttributeKind::Used => function.used().set(true),
                    AttributeKind::NoReturn => function.noreturn().set(true),
                    AttributeKind::ReturnsNonNull => function.returns_nonnull.set(true),
                    AttributeKind::Malloc => function.noalias_result.set(true),
                    AttributeKind::Cold => function.cold.set(true),
                    AttributeKind::Naked => {
                        function.naked().set(true);
                        function.no_inline.set(true);
                    }
                    _ => {}
                }
                list = attribute.next.get();
            }
            Ok(())
        };
        crate::compat::cpp_try!(apply(leading));
        let mut part = declarator;
        while let Some(d) = part {
            crate::compat::cpp_try!(apply(d.get().attributes.get()));
            part = d.get().nested.get();
        }
        Ok(())
    }
    pub(in super::super) fn overlapping_attribute(
        &self,
        variable: &VariableEntity,
        leading: Option<RefNode<'a, Attribute>>,
        declarator: Option<RefNode<'a, Declarator>>,
    ) {
        let Some(member) = variable.data_member.get() else {
            return;
        };
        let Some(ty) = variable.base.r#type.get() else {
            return;
        };
        if member.bit_field.get()
            || super::super::conversions_h::ClassOfRef(ty).is_none()
            || ty.kind == TypeKind::Array
        {
            return;
        }
        let marks = |mut list: Option<RefNode<'a, Attribute>>| {
            while let Some(attr) = list {
                if attr.kind == AttributeKind::NoUniqueAddress {
                    return true;
                }
                list = attr.get().next.get();
            }
            false
        };
        let mut overlapping = marks(leading);
        let mut part = declarator;
        while let Some(d) = part
            && !overlapping
        {
            overlapping = marks(d.get().attributes.get());
            part = d.get().nested.get();
        }
        member.overlapping.set(overlapping);
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn class_declaration(
        &self,
        decl: Node<'a, ClassDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl_ref = decl.get();
        let saved_class = self.declaration_class_.get();
        let saved_deferral = self.access_deferral_.get();
        let saved_owner_specifiers = self.owner_specifiers_.get();
        let saved_home = self.placeholder_home_.get();
        self.owner_specifiers_.set(
            self.template_owner_.get().is_some()
                && self
                    .template_scope_
                    .get()
                    .is_some_and(|ts| ptr::eq(ts.as_ref(), scope.as_ref())),
        );
        self.placeholder_home_.set(None);
        let saved_lone = self.lone_class_attributes_.get();
        self.lone_class_attributes_.set(None);
        let mut specifiers = Specifiers::zeroed();
        let mut run = || -> Result<(), AnalyzerFailure> {
            use super::super::ast_types_h::DeclSpecKind;
            let s = &decl_ref.specifier;
            specifiers.location = s.location;
            specifiers.quiet_c_extensions = self.c_source_.get() && s.quiet_c_extensions;
            specifiers.uses = self.names_.dependent_uses();
            let named = match s.kind {
                DeclSpecKind::Class => {
                    specifiers.type_specifier = Some(RefNode::from_ref(s));
                    specifiers.defines = true;
                    specifiers.declared = crate::compat::cpp_try!(self.class_specifier(
                        s.class_specifier().must(),
                        scope,
                        &mut specifiers,
                    ));
                    specifiers.declared.must().as_ref().r#type.get()
                }
                DeclSpecKind::Elaborated => {
                    specifiers.type_specifier = Some(RefNode::from_ref(s));
                    specifiers.elaborated = true;
                    let tag_only = !(self.c_ms_anonymous_structs_.get()
                        && scope.as_ref().kind == ScopeKind::Class);
                    specifiers.declared = crate::compat::cpp_try!(self.elaborated_class(
                        RefNode::from_ref(s),
                        scope,
                        tag_only,
                        false,
                        Some(&mut specifiers.declared_binding),
                    ));
                    specifiers.declared.and_then(|d| d.as_ref().r#type.get())
                }
                _ => None,
            };
            if self.failed() {
                specifiers.r#type = None;
                return Ok(());
            }
            if let Some(ty) = named {
                specifiers.r#type = Some(crate::compat::cpp_try!(self.types_.qualified(ty, 0)));
            }
            Ok(())
        };
        if self.c_source_.get() {
            self.repeated_type_bounds_.with_cleared(run)?;
        } else {
            run()?;
        }
        self.lone_class_attributes_.set(saved_lone);
        self.owner_specifiers_.set(saved_owner_specifiers);
        self.placeholder_home_.set(saved_home);
        self.declaration_class_.set(saved_class);
        if self.deferred_reserved_call() {
            self.access_deferral_.set(saved_deferral);
            return Ok(());
        }
        let location = decl_ref.base_.location;
        let record = if self.c_ms_anonymous_structs_.get()
            && scope.as_ref().kind == ScopeKind::Class
            && let Some(s_ty) = specifiers.r#type
        {
            super::super::conversions_h::ClassOfRef(s_ty)
        } else {
            None
        };
        let named_anonymous =
            record.is_some_and(|rec| !(specifiers.defines && rec.anonymous.get()));
        if specifiers.declared.is_none() && !named_anonymous {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"declaration does not declare anything"),
            ));
        }
        if named_anonymous {
            self.c_named_anonymous_member(specifiers.r#type.must(), scope, location, 0, None)?;
        } else if let Some(declared) = specifiers.declared
            && let Some(cls) = declared.downcast::<ClassEntity>()
            && specifiers.defines
            && cls.as_ref().anonymous.get()
        {
            crate::compat::cpp_try!(self.anonymous_union(
                cls,
                &specifiers,
                scope,
                location,
                0,
                None,
            ));
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn enum_declaration(
        &self,
        decl: Node<'a, EnumDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl_ref = decl.get();
        let saved_class = self.declaration_class_.get();
        let saved_deferral = self.access_deferral_.get();
        let saved_owner_specifiers = self.owner_specifiers_.get();
        let saved_home = self.placeholder_home_.get();
        self.owner_specifiers_.set(
            self.template_owner_.get().is_some()
                && self
                    .template_scope_
                    .get()
                    .is_some_and(|ts| ptr::eq(ts.as_ref(), scope.as_ref())),
        );
        self.placeholder_home_.set(None);
        let saved_lone = self.lone_class_attributes_.get();
        self.lone_class_attributes_.set(None);
        let mut specifiers = Specifiers::zeroed();
        let mut run = || -> Result<(), AnalyzerFailure> {
            let enum_spec = decl_ref.enum_specifier.get().must();
            specifiers.location = decl_ref.base_.location;
            specifiers.uses = self.names_.dependent_uses();
            specifiers.defines = enum_spec.has_body;
            specifiers.elaborated = !specifiers.defines;
            specifiers.declared = crate::compat::cpp_try!(self.enum_specifier(
                enum_spec,
                scope,
                true,
                Some(&mut specifiers.declared_binding),
            ));
            let named = specifiers.declared.and_then(|d| d.as_ref().r#type.get());
            if self.failed() {
                specifiers.r#type = None;
                return Ok(());
            }
            if let Some(ty) = named {
                specifiers.r#type = Some(crate::compat::cpp_try!(self.types_.qualified(ty, 0)));
            }
            Ok(())
        };
        if self.c_source_.get() {
            self.repeated_type_bounds_.with_cleared(run)?;
        } else {
            run()?;
        }
        self.lone_class_attributes_.set(saved_lone);
        self.owner_specifiers_.set(saved_owner_specifiers);
        self.placeholder_home_.set(saved_home);
        self.declaration_class_.set(saved_class);
        if self.deferred_reserved_call() {
            self.access_deferral_.set(saved_deferral);
            return Ok(());
        }
        let Some(declared) = specifiers.declared else {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(c"declaration does not declare anything"),
            ));
        };
        if declared.kind() == EntityKind::Enum
            && specifiers.defines
            && declared.as_ref().name.is_null()
        {
            crate::compat::cpp_try!(self.name_unnamed_type(&mut specifiers, None, scope));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn simple_declaration(
        &self,
        decl: Node<'a, SimpleDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl_ref = decl.get();
        let scope_ref = scope.as_ref();
        let lone = decl_ref.declarators.is_empty();
        let saved_class = self.declaration_class_.get();
        let saved_deferral = self.access_deferral_.get();
        if !lone && scope_ref.kind == ScopeKind::Namespace {
            let first_decl = decl_ref
                .declarators
                .get(0)
                .must()
                .declarator
                .get()
                .map(RefNode::get);
            self.declaration_class_
                .set(crate::compat::cpp_try!(Self::member_declaration_class(
                    self, first_decl, scope
                )));
        }
        let pending = if lone {
            self.pending_access_.len()
        } else {
            Self::begin_declaration_access(self, scope_ref)
        };
        let saved_owner_specifiers = self.owner_specifiers_.get();
        let saved_home = self.placeholder_home_.get();
        self.owner_specifiers_.set(
            self.template_owner_.get().is_some()
                && self
                    .template_scope_
                    .get()
                    .is_some_and(|ts| ptr::eq(ts.as_ref(), scope_ref)),
        );
        self.placeholder_home_.set(None);
        if !lone
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ref(), scope_ref))
        {
            let mut home: Option<ArenaNode<'a, Scope>> = None;
            crate::compat::cpp_try!(self.qualifying_template(
                decl.upcast(),
                scope,
                Some(&mut home),
            ));
            self.placeholder_home_.set(home);
        }
        let saved_lone = self.lone_class_attributes_.get();
        self.lone_class_attributes_.set(if lone {
            decl_ref.attributes.get()
        } else {
            None
        });
        let mut specifiers = Specifiers::zeroed();
        if self.c_source_.get() {
            self.c_declaration_specifiers(decl, scope, &mut specifiers)?;
        } else {
            crate::compat::cpp_try!(self.specifiers(
                decl_ref.specifiers.view(),
                scope,
                &mut specifiers,
                lone,
                self.cxx17_.get() && !lone,
            ));
        }
        self.lone_class_attributes_.set(saved_lone);
        self.owner_specifiers_.set(saved_owner_specifiers);
        self.placeholder_home_.set(saved_home);
        self.declaration_class_.set(saved_class);
        if self.deferred_reserved_call() {
            self.access_deferral_.set(saved_deferral);
            return Ok(());
        }
        let shared = self.pending_access_.len();
        if lone {
            return self.declaration_without_declarators(
                decl_ref,
                scope,
                scope_ref,
                &mut specifiers,
            );
        }
        if specifiers.r#type.is_none() {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(c"declaration without a type"),
            ));
        }
        if decl_ref.decomposition {
            let saved_auto = self.auto_deduced_.get();
            self.auto_deduced_.set(None);
            crate::compat::cpp_try!(self.structured_binding_declaration(decl, &specifiers, scope));
            self.auto_deduced_.set(saved_auto);
            crate::compat::cpp_try!(Self::settle_declaration_access(
                self, pending, pending, None,
            ));
            self.access_deferral_.set(saved_deferral);
            return Ok(());
        }
        if let Some(declared) = specifiers.declared
            && specifiers.defines
            && declared.as_ref().name.is_null()
        {
            let first_declarator = decl_ref.declarators.get(0).must().declarator.get();
            let id = DeclaratorId(first_declarator);
            let simple_ident = id.and_then(|name| {
                let n = name.get();
                if !n.qualified() && n.last_component().kind == NameComponentKind::Identifier {
                    n.last_component().identifier()
                } else {
                    None
                }
            });
            crate::compat::cpp_try!(self.name_unnamed_type(&mut specifiers, simple_ident, scope));
            if let Some(cls) = declared.downcast::<ClassEntity>() {
                crate::compat::cpp_try!(self.name_local_type(cls));
            }
        }
        let mut packed = false;
        let mut no_inline = false;
        let mut c_standard_alignment = 0;
        let decl_attributes = decl_ref.attributes.get();
        let alignment = if decl_attributes.is_some() && self.template_depth_.get() == 0 {
            let c_standard = if self.c_source_.get() {
                Some(&mut c_standard_alignment)
            } else {
                None
            };
            crate::compat::cpp_try!(self.attribute_alignment_with_standard(
                decl_attributes,
                Some(scope),
                Some(&mut packed),
                Some(&mut no_inline),
                false,
                c_standard,
            ))
        } else {
            0
        };
        let declaration_alignment = AlignmentSpecifier(decl_attributes);
        if self.c_source_.get()
            && specifiers.is_register
            && let Some(align_attr) = declaration_alignment
        {
            return Err(Self::error(
                self,
                align_attr.location,
                super::super::analyzer_h::Message::new(
                    c"an alignment specifier on a register object",
                ),
            ));
        }
        let saved_auto = self.auto_deduced_.get();
        self.auto_deduced_.set(None);
        crate::compat::cpp_try!(self.declare_simple_declarators(
            decl,
            scope,
            &specifiers,
            pending,
            shared,
            DeclarationAttributes {
                decl_attributes,
                declaration_alignment,
                alignment,
                c_standard_alignment,
                packed,
                no_inline
            }
        ));
        self.auto_deduced_.set(saved_auto);
        self.access_deferral_.set(saved_deferral);
        Ok(())
    }

    fn declare_simple_declarators(
        &self,
        decl: Node<'a, SimpleDecl>,
        scope: ArenaNode<'a, Scope>,
        specifiers: &Specifiers<'a>,
        pending: usize,
        shared: usize,
        attributes: DeclarationAttributes<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let decl_ref = decl.get();
        let scope_ref = scope.as_ref();
        let DeclarationAttributes {
            decl_attributes,
            declaration_alignment,
            alignment,
            c_standard_alignment,
            packed,
            no_inline,
        } = attributes;
        let bit_fields = decl.downcast::<BitFieldDecl>();
        let mut next_width = 0;
        let count = decl_ref.declarators.len();
        for i in 0..count {
            let init_ref = decl_ref.declarators.get(i).must();
            let init = RefNode::from_ref(init_ref);
            let width =
                bit_fields.and_then(|bf| BitFieldDecl::take_width_node(bf, i, &mut next_width));
            let mut entity_alignment = alignment;
            let mut entity_no_inline = no_inline;
            let mut entity_packed = packed;
            let mut has_attributes = decl_attributes.is_some();
            let mut specifier = declaration_alignment;
            let mut part = init_ref.declarator.get();
            while let Some(d) = part {
                let d_attrs = d.get().attributes.get();
                has_attributes = has_attributes || d_attrs.is_some();
                if d_attrs.is_some() && self.template_depth_.get() == 0 {
                    entity_alignment =
                        entity_alignment.max(crate::compat::cpp_try!(self.attribute_alignment(
                            d_attrs,
                            Some(scope),
                            Some(&mut entity_packed),
                            Some(&mut entity_no_inline),
                            false,
                        )));
                }
                if specifier.is_none() {
                    specifier = AlignmentSpecifier(d_attrs);
                }
                part = d.get().nested.get();
            }
            let retained = if i + 1 == count { pending } else { shared };
            if let Some(width_expr) = width {
                if let Some(align_attr) = specifier {
                    return Err(Self::error(
                        self,
                        align_attr.location,
                        super::super::analyzer_h::Message::new(
                            c"an alignment-specifier on a bit-field",
                        ),
                    ));
                }
                crate::compat::cpp_try!(self.bit_field_member(
                    specifiers,
                    init,
                    width_expr,
                    scope,
                    decl_ref.base_.location,
                    (entity_alignment, entity_packed),
                ));
                // A deferred reserved builtin call (see deferrable_statement).
                if self.deferred_reserved_call() {
                    break;
                }
                crate::compat::cpp_try!(Self::settle_declaration_access(
                    self,
                    pending,
                    retained,
                    init_ref.declared.get(),
                ));
                continue;
            }
            let request = AlignmentRequest {
                bytes: entity_alignment,
                specifier,
                standard: c_standard_alignment,
            };
            let c_alignment = if self.c_source_.get() && entity_alignment != 0 {
                Some(&request)
            } else {
                None
            };
            crate::compat::cpp_try!(self.declare_declarator_with_alignment(
                specifiers,
                init,
                scope,
                decl_ref.base_.location,
                c_alignment,
                decl_attributes,
            ));
            if self.deferred_reserved_call() {
                break;
            }
            let declared = init_ref.declared.get();
            crate::compat::cpp_try!(Self::settle_declaration_access(
                self, pending, retained, declared,
            ));
            let entity = declared.and_then(|b| b.entity.handle());
            let variable =
                !specifiers.is_typedef && entity.is_none_or(|e| e.kind() == EntityKind::Variable);
            if let Some(align_attr) = specifier
                && !variable
            {
                return Err(Self::error(
                    self,
                    align_attr.location,
                    super::super::analyzer_h::Message::new(
                        c"an alignment-specifier on a typedef or function declaration",
                    ),
                ));
            }
            if (!self.c_source_.get() || specifiers.is_typedef)
                && (specifiers.alias_alignment != 0
                    || (specifiers.is_typedef && entity_alignment != 0))
                && let Some(declared_binding) = declared
                && self.template_depth_.get() == 0
            {
                crate::compat::cpp_try!(self.record_alias_alignment(
                    specifiers,
                    declared_binding,
                    if specifiers.is_typedef {
                        entity_alignment
                    } else {
                        0
                    },
                ));
            }
            let init_declarator = init_ref.declarator.get();
            if let Some(var) = entity.and_then(|e| e.downcast::<VariableEntity>()) {
                if self.c_source_.get()
                    && self.semantic()
                    && let Some(cleanup) = DeclarationAttribute(
                        decl_attributes,
                        init_declarator,
                        AttributeKind::Cleanup,
                    )
                {
                    crate::compat::cpp_try!(self.c_scope_cleanup(var, cleanup, scope));
                }
                if !self.c_source_.get() {
                    crate::compat::cpp_try!(self.request_alignment(
                        var.get(),
                        entity_alignment,
                        specifier.map(RefNode::get),
                    ));
                }
                if has_attributes && scope_ref.kind == ScopeKind::Block {
                    var.get().uninitialized().set(
                        DeclarationAttribute(
                            decl_attributes,
                            init_declarator,
                            AttributeKind::Uninitialized,
                        )
                        .is_some(),
                    );
                }
                self.overlapping_attribute(var.get(), decl_attributes, init_declarator);
                if entity_packed && let Some(member) = var.get().data_member.get() {
                    member.packed.set(true);
                }
            }
            if self.template_depth_.get() != 0 {
                let mut attr = decl_attributes;
                while let Some(a) = attr {
                    entity_no_inline = entity_no_inline || a.kind == AttributeKind::NoInline;
                    attr = a.get().next.get();
                }
                part = init_declarator;
                while let Some(d) = part {
                    let mut attr = d.get().attributes.get();
                    while let Some(a) = attr {
                        entity_no_inline = entity_no_inline || a.kind == AttributeKind::NoInline;
                        attr = a.get().next.get();
                    }
                    part = d.get().nested.get();
                }
            }
            if let Some(func) = entity.and_then(|e| e.downcast::<FunctionEntity>())
                && entity_no_inline
            {
                func.get().no_inline.set(true);
            }
            if (specifiers.is_typedef || entity.is_some_and(|e| e.kind() == EntityKind::Variable))
                && (StandardNoReturn(decl_attributes)
                    || DeclaratorStandardNoReturn(init_declarator))
            {
                return Err(Self::error(
                    self,
                    decl_ref.base_.location,
                    super::super::analyzer_h::Message::new(
                        c"noreturn attribute requires a function",
                    ),
                ));
            }
            if specifiers.is_typedef
                && let Some(declared_binding) = declared
                && (Self::has_may_alias(decl_attributes)
                    || Self::declarator_has_may_alias(init_declarator))
            {
                crate::compat::cpp_try!(self.note_may_alias(declared_binding.r#type.get().must()));
            }
            if let Some(func) = entity.and_then(|e| e.downcast::<FunctionEntity>()) {
                crate::compat::cpp_try!(self.effect_attributes(
                    func.get(),
                    decl_attributes,
                    init_declarator,
                ));
            }
            if let Some(entity) = entity {
                crate::compat::cpp_try!(self.symbol_attributes(
                    entity,
                    decl_attributes,
                    init_declarator,
                    decl_ref.base_.pragma_visibility,
                ));
            }
        }

        Ok(())
    }

    fn declaration_without_declarators(
        &self,
        decl_ref: &'a SimpleDecl,
        scope: ArenaNode<'a, Scope>,
        scope_ref: &'a Scope,
        s: &mut Specifiers<'a>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::token_kind_h::TokenKind;
        let attributes = decl_ref.attributes.get();
        let location = decl_ref.base_.location;
        let storage =
            s.is_static || s.is_extern || s.is_thread_local || s.is_mutable || s.is_register;
        if storage {
            let cls = s
                .declared
                .and_then(|declared| declared.downcast::<ClassEntity>());
            if cls.is_none_or(|c| {
                !c.as_ref().anonymous.get() || c.as_ref().key.get() != TokenKind::KW_UNION
            }) || self.declaration_scope(scope_ref).kind == ScopeKind::Class
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"storage-class-specifier in a declaration without a declarator",
                    ),
                ));
            }
        }
        if s.declared.is_none()
            && s.is_friend
            && let Some(s_ty) = s.r#type
        {
            if self.declaration_scope(scope_ref).kind != ScopeKind::Class {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"friend declaration outside a class"),
                ));
            }
            if self
                .auto_placeholder_ref()
                .is_some_and(|p| ptr::eq(s_ty, p))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"auto in a friend declaration"),
                ));
            }
            if self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ref(), scope_ref))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a friend type template requires an elaborated type specifier",
                    ),
                ));
            }
            crate::compat::cpp_try!(self.check_type_packs(Some(s_ty), location));
            let ty = s_ty.unqualified_type();
            if ty.kind == TypeKind::Class
                && (self.template_depth_.get() == 0 || !self.dependent_type(ty))
            {
                let friend_class = s
                    .declared
                    .filter(|d| ptr::eq(d.as_ref() as *const Entity, ty.entity.ptr()))
                    .and_then(|d| d.downcast::<ClassEntity>())
                    .or_else(|| {
                        ty.entity
                            .handle()
                            .map(|e| self.arena_.own_graph(e.cast::<ClassEntity>()))
                    });
                crate::compat::cpp_try!(Self::befriend_class(self, friend_class, scope_ref));
            }
            return Ok(());
        }
        let record = if self.c_ms_anonymous_structs_.get()
            && scope_ref.kind == ScopeKind::Class
            && let Some(s_ty) = s.r#type
        {
            super::super::conversions_h::ClassOfRef(s_ty)
        } else {
            None
        };
        let named_anonymous = record.is_some_and(|rec| !(s.defines && rec.anonymous.get()));
        if s.declared.is_none() && !named_anonymous {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"declaration does not declare anything"),
            ));
        }
        if s.is_virtual {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"virtual in a declaration that declares no function",
                ),
            ));
        }
        if s.is_constexpr {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"constexpr in a declaration that declares no variable or function",
                ),
            ));
        }
        let alignment_specifier = if self.c_source_.get() {
            AlignmentSpecifier(attributes)
        } else {
            None
        };
        let mut alignment = 0;
        if alignment_specifier.is_some() {
            let mut packed = false;
            let mut no_inline = false;
            alignment = self.attribute_alignment(
                attributes,
                Some(scope),
                Some(&mut packed),
                Some(&mut no_inline),
                false,
            )?;
        }
        if named_anonymous {
            self.c_named_anonymous_member(
                s.r#type.must(),
                scope,
                location,
                alignment,
                alignment_specifier,
            )?;
        } else if let Some(declared) = s.declared
            && let Some(cls) = declared.downcast::<ClassEntity>()
            && s.defines
            && cls.as_ref().anonymous.get()
        {
            crate::compat::cpp_try!(self.anonymous_union(
                cls,
                s,
                scope,
                location,
                alignment,
                alignment_specifier,
            ));
        } else if let Some(declared) = s.declared
            && declared.kind() == EntityKind::Enum
            && s.defines
            && declared.as_ref().name.is_null()
        {
            crate::compat::cpp_try!(self.name_unnamed_type(s, None, scope));
        }
        Ok(())
    }

    pub(super) fn c_scope_cleanup(
        &self,
        variable: GraphRef<'a, VariableEntity>,
        attribute: RefNode<'a, Attribute>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::ast_expressions_h::ExprKind;
        use super::super::conversions_h::Operand;
        use super::super::expression_facts_h::{ConversionDraft, ValueCategory};

        let var_ref = variable.get();
        if var_ref.is_static.get()
            || var_ref.is_extern.get()
            || var_ref.is_thread_local().get()
            || var_ref.base.owner.get().must().kind != ScopeKind::Block
        {
            return Ok(());
        }
        let attr_ref = attribute.get();
        if var_ref.base.flags()[C_REGISTER_STORAGE].get() {
            return Err(Self::error(
                self,
                attr_ref.location,
                super::super::analyzer_h::Message::new(
                    c"a GNU cleanup attribute cannot take the address of a register variable",
                ),
            ));
        }
        let Some(name) = attr_ref.expression.get() else {
            return Err(Self::error(
                self,
                attr_ref.location,
                super::super::analyzer_h::Message::new(
                    c"a GNU cleanup attribute requires a function name",
                ),
            ));
        };
        if name.kind != ExprKind::Id
            || crate::compat::cpp_try!(self.typed(Some(name), scope)).is_none()
        {
            return Err(Self::error(
                self,
                attr_ref.location,
                super::super::analyzer_h::Message::new(
                    c"a GNU cleanup attribute requires a function name",
                ),
            ));
        }
        crate::compat::cpp_try!(self.resolve_lone_function(name));
        let Some(function) = Self::facts_of_ref(name.get())
            .and_then(|facts| facts.entity.get_as::<FunctionEntity>())
        else {
            return Err(Self::error(
                self,
                attr_ref.location,
                super::super::analyzer_h::Message::new(
                    c"a GNU cleanup attribute requires a function name",
                ),
            ));
        };
        let signature = function.base.r#type.get().must().canonical_type();
        let params = signature.param_list();
        let address = Operand {
            r#type: Some(crate::compat::cpp_try!(
                self.types_.pointer(var_ref.base.r#type.get().must())
            )),
            category: ValueCategory::PRValue,
            flags: 0,
        };
        let mut conversion = ConversionDraft::zeroed();
        if params.len() != 1
            || params[0].kind != TypeKind::Pointer
            || !crate::compat::cpp_try!(self.conversions().implicit(
                &address,
                params[0],
                false,
                &mut conversion,
            ))
        {
            return Err(Self::error(
                self,
                attr_ref.location,
                super::super::analyzer_h::Message::new(
                    c"a GNU cleanup function must accept a pointer to the variable",
                ),
            ));
        }
        var_ref.c_scope_cleanup().set(true);
        crate::compat::cpp_try!(
            self.graph_
                .set_scope_cleanup(variable.as_ptr().cast_const(), function)
        );
        self.odr_use_ref(function, true, None)
    }
    #[inline(never)]
    pub(in super::super) fn function_definition(
        &self,
        decl: Node<'a, FunctionDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl_ref = decl.get();
        let scope_ref = scope.as_ref();
        let decl_attributes = decl_ref.attributes.get();
        if self.c_source_.get()
            && let Some(alignment) = AlignmentSpecifier(decl_attributes)
        {
            return Err(Self::error(
                self,
                alignment.location,
                super::super::analyzer_h::Message::new(
                    c"an alignment specifier on a function definition",
                ),
            ));
        }
        let saved_class = self.declaration_class_.get();
        let saved_deferral = self.access_deferral_.get();
        let decl_declarator = decl_ref.declarator.get();
        if scope_ref.kind == ScopeKind::Namespace {
            self.declaration_class_
                .set(crate::compat::cpp_try!(Self::member_declaration_class(
                    self,
                    decl_declarator.map(RefNode::get),
                    scope,
                )));
        }
        let pending = Self::begin_declaration_access(self, scope_ref);
        let saved_owner_specifiers = self.owner_specifiers_.get();
        let saved_home = self.placeholder_home_.get();
        self.owner_specifiers_.set(
            self.template_owner_.get().is_some()
                && self
                    .template_scope_
                    .get()
                    .is_some_and(|ts| ptr::eq(ts.as_ref(), scope_ref)),
        );
        self.placeholder_home_.set(None);
        if self
            .template_scope_
            .get()
            .is_some_and(|ts| ptr::eq(ts.as_ref(), scope_ref))
        {
            let mut home: Option<ArenaNode<'a, Scope>> = None;
            crate::compat::cpp_try!(self.qualifying_template(
                decl.upcast(),
                scope,
                Some(&mut home),
            ));
            self.placeholder_home_.set(home);
        }
        let mut specifiers = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            decl_ref.specifiers.view(),
            scope,
            &mut specifiers,
            false,
            false,
        ));
        self.owner_specifiers_.set(saved_owner_specifiers);
        self.placeholder_home_.set(saved_home);
        self.declaration_class_.set(saved_class);
        let Some(s_ty) = specifiers.r#type else {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(
                    c"function definition without a return type",
                ),
            ));
        };
        let is_auto = self
            .auto_placeholder_ref()
            .is_some_and(|p| ptr::eq(s_ty, p));
        let is_decltype_auto = self
            .decltype_auto_placeholder_ref()
            .is_some_and(|p| ptr::eq(s_ty, p));
        let declared = if is_auto && specifiers.cv != 0 {
            Some(crate::compat::cpp_try!(self.types_.qualified(
                self.auto_placeholder_ref().must(),
                specifiers.cv,
            )))
        } else {
            Some(s_ty)
        };
        let saved_auto = self.auto_declarator_.get();
        let saved_suffix = self.placeholder_suffix_.get();
        self.auto_declarator_
            .set((is_auto || is_decltype_auto) && !specifiers.is_typedef);
        self.placeholder_suffix_.set(if !specifiers.is_typedef {
            super::super::generic_parameters_h::OwnFunctionSuffixSafe(decl_declarator)
                .map(RefNode::from_ref)
        } else {
            None
        });
        let saved_c_definition = self.c_definition_suffix_.get();
        if self.c_source_.get() {
            self.c_definition_suffix_
                .set(self.placeholder_suffix_.get());
        }
        let mut info = crate::compat::cpp_try!(self.declarator(
            decl_declarator.map(RefNode::get),
            declared,
            scope,
            decl_ref.base_.location,
            Some(&specifiers),
            super::super::analyzer_h::DeclaratorUse::Declaration,
        ));
        self.c_definition_suffix_.set(saved_c_definition);
        self.auto_declarator_.set(saved_auto);
        self.placeholder_suffix_.set(saved_suffix);
        if info.r#type.must().kind != TypeKind::Function || info.name.is_none() {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(c"function definition of a non-function"),
            ));
        }
        if self.c_source_.get() && info.parameters.is_some_and(|p| p.c_prototype_star) {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(
                    c"[*] is allowed only in C function prototype scope",
                ),
            ));
        }
        if self.c_language_.get() {
            info.overloadable = DeclarationAttribute(
                decl_attributes,
                decl_declarator,
                AttributeKind::Overloadable,
            )
            .is_some();
        }
        let (binding, function) = crate::compat::cpp_try!(self.declare_function(
            &specifiers,
            &info,
            scope,
            true,
            decl_ref.base_.location,
            false,
        ))
        .must();
        let binding_ref = binding.as_ref();
        crate::compat::cpp_try!(Self::settle_declaration_access(
            self,
            pending,
            pending,
            Some(binding_ref),
        ));
        self.access_deferral_.set(saved_deferral);
        let function_handle = function.as_graph_ref();
        let function_ref = function.as_ref();
        self.note_user_provided(function_ref, None);
        self.arena_
            .set_ast_link_graph(decl, |d| &d.declared, Some(binding.as_graph_ref()));
        let mut packed = false;
        let mut no_inline = false;
        crate::compat::cpp_try!(self.attribute_alignment(
            decl_attributes,
            Some(scope),
            Some(&mut packed),
            Some(&mut no_inline),
            false,
        ));
        function_ref
            .no_inline
            .set(function_ref.no_inline.get() || no_inline);
        crate::compat::cpp_try!(self.effect_attributes(
            function_ref,
            decl_attributes,
            decl_declarator,
        ));
        crate::compat::cpp_try!(self.symbol_attributes(
            function_handle.upcast(),
            decl_attributes,
            decl_declarator,
            decl_ref.base_.pragma_visibility,
        ));
        let home = if info.qualifier.is_some() {
            function.get_same_link(|f| &f.base.owner).must()
        } else {
            scope
        };
        let after = if let Some(qualifier) = info.qualifier
            && !ptr::eq(home.as_ref(), qualifier.as_ref())
        {
            Some(crate::compat::cpp_try!(
                self.qualified_lookup_scope(home, scope)
            ))
        } else {
            info.after
        };
        let ty = if binding_ref
            .r#type
            .get()
            .is_some_and(|t| t.kind == TypeKind::Function)
        {
            binding_ref.r#type.get()
        } else {
            info.r#type
        };
        function_ref
            .definition_location
            .set(decl_ref.base_.location.wrapping_add(1));
        self.define_function(
            function,
            ty,
            info.parameters,
            Some(RefNode::from_ref(&decl_ref.body)),
            Some(home),
            after,
        )
    }
    #[inline(never)]
    pub(in super::super) fn special_member(
        &self,
        decl: Node<'a, SpecialMemberDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::fundamental_type_h::FundamentalType;
        let decl_ref = decl.get();
        let scope_ref = scope.as_ref();
        let mut s = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            decl_ref.specifiers.view(),
            scope,
            &mut s,
            false,
            false,
        ));
        if s.r#type.is_some() {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(
                    c"constructor, destructor or conversion function with a type",
                ),
            ));
        }
        let name = decl_ref.name.get().must().get();
        let owner = if name.qualified() {
            crate::compat::cpp_try!(self.name_prefix_of(name, scope, true))
                .scope
                .filter(|o| o.kind == ScopeKind::Class)
                .map(|o| self.arena_.own_graph(o))
        } else {
            let decl_scope = self.declaration_scope_node(scope);
            (decl_scope.kind == ScopeKind::Class).then_some(decl_scope)
        };
        let Some(owner) = owner else {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(
                    c"constructor, destructor or conversion function outside its class",
                ),
            ));
        };
        let owner_ref = owner.as_ref();
        let last = name.last_component();
        if !self.cxx20_.get() && s.is_constexpr && last.kind == NameComponentKind::Destructor {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(c"a constexpr destructor requires C++20"),
            ));
        }
        let mut result: Option<&'a Type> = self.types_.fundamental_ref(FundamentalType::Void);
        let after = if name.qualified() {
            crate::compat::cpp_try!(self.qualified_lookup_scope(owner, scope))
        } else {
            scope
        };
        let owner_entity = owner_ref.entity.get().must();
        if last.kind == NameComponentKind::Conversion {
            result = crate::compat::cpp_try!(self.type_id(last.conversion().must().get(), after,));
        } else if last.kind == NameComponentKind::Identifier
            && last.identifier_ptr() != owner_entity.name.get()
        {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(
                    c"constructor name does not match its class",
                ),
            ));
        } else if last.kind == NameComponentKind::Destructor
            && (last.destructor_decltype || last.identifier_ptr() != owner_entity.name.get())
        {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(c"destructor name does not match its class"),
            ));
        }
        let decl_declarator = decl_ref.declarator.get();
        self.placeholder_suffix_.set(
            super::super::generic_parameters_h::OwnFunctionSuffixSafe(decl_declarator)
                .map(RefNode::from_ref),
        );
        let info = crate::compat::cpp_try!(self.declarator(
            decl_declarator.map(RefNode::get),
            result,
            scope,
            decl_ref.base_.location,
            None,
            super::super::analyzer_h::DeclaratorUse::Declaration,
        ));
        self.placeholder_suffix_.set(None);
        if last.kind == NameComponentKind::Conversion
            && (info.r#type.must().canonical_type().param_count() != 0
                || info.r#type.must().canonical_type().variadic)
        {
            return Err(Self::error(
                self,
                decl_ref.base_.location,
                super::super::analyzer_h::Message::new(c"a conversion function with parameters"),
            ));
        }
        let decl_initializer = decl_ref.initializer.get();
        let deleted = decl_initializer.is_some_and(|init| init.kind == InitializerKind::Delete);
        let (binding, function) = crate::compat::cpp_try!(self.declare_function(
            &s,
            &info,
            scope,
            decl_ref.definition,
            decl_ref.base_.location,
            deleted,
        ))
        .must();
        let binding_ref = binding.as_ref();
        let function_handle = function.as_graph_ref();
        let function_ref = function.as_ref();
        if self.semantic() && self.template_depth_.get() == 0 {
            crate::compat::cpp_try!(self.pure_specifier(
                function,
                decl_initializer,
                self.declaration_scope(scope_ref).kind == ScopeKind::Class
                    && !s.is_friend
                    && !name.qualified(),
                decl_ref.base_.location,
            ));
        }
        self.note_user_provided(function_ref, decl_initializer);
        let decl_attributes = decl_ref.attributes.get();
        let mut packed = false;
        let mut no_inline = false;
        crate::compat::cpp_try!(self.attribute_alignment(
            decl_attributes,
            Some(scope),
            Some(&mut packed),
            Some(&mut no_inline),
            false,
        ));
        function_ref
            .no_inline
            .set(function_ref.no_inline.get() || no_inline);
        crate::compat::cpp_try!(self.effect_attributes(
            function_ref,
            decl_attributes,
            decl_declarator,
        ));
        crate::compat::cpp_try!(self.symbol_attributes(
            function_handle.upcast(),
            decl_attributes,
            decl_declarator,
            decl_ref.base_.pragma_visibility,
        ));
        if decl_initializer.is_some_and(|init| init.kind == InitializerKind::Default) {
            crate::compat::cpp_try!(self.default_definition(
                function,
                !name.qualified(),
                decl_ref.base_.location,
            ));
        }
        self.arena_
            .set_ast_link_graph(decl, |d| &d.declared, Some(binding.as_graph_ref()));
        if function_ref.constructor.get() {
            let ty = function_ref.base.r#type.get().must().canonical_type();
            let params = ty.param_list();
            let mut copies_by_value = !params.is_empty()
                && owner_entity
                    .r#type
                    .get()
                    .is_some_and(|ct| ptr::eq(params[0].unqualified_type(), ct));
            let mut i = 1usize;
            while copies_by_value && i < params.len() {
                copies_by_value = function_ref
                    .default_arguments_slice()
                    .is_some_and(|defaults| !defaults[i].is_null());
                i += 1;
            }
            if copies_by_value {
                return Err(Self::error(
                    self,
                    decl_ref.base_.location,
                    super::super::analyzer_h::Message::new(
                        c"a constructor taking its own class by value",
                    ),
                ));
            }
            let cls = owner_ref.entity.get_as::<ClassEntity>().must();
            if !cls.user_declared_constructor.get()
                && let Some(cls_name) = cls.base.name.borrow()
            {
                let entry = self.names_.find(owner_ref, cls_name);
                if entry.and_then(|entry| entry.value).is_some_and(|value| {
                    value.kind == BindingKind::Variable
                        && value
                            .entity
                            .get_as::<VariableEntity>()
                            .is_some_and(|v| v.member.get())
                }) {
                    return Err(Self::error(
                        self,
                        decl_ref.base_.location,
                        super::super::analyzer_h::Message::new(
                            c"a data member with its class's name in a class with a user-declared constructor",
                        ),
                    ));
                }
            }
            cls.user_declared_constructor.set(true);
        }
        if decl_ref.definition {
            function_ref
                .definition_location
                .set(decl_ref.base_.location.wrapping_add(1));
            let ty = if binding_ref
                .r#type
                .get()
                .is_some_and(|t| t.kind == TypeKind::Function)
            {
                binding_ref.r#type.get()
            } else {
                info.r#type
            };
            crate::compat::cpp_try!(self.define_function(
                function,
                ty,
                info.parameters,
                Some(RefNode::from_ref(&decl_ref.body)),
                Some(if name.qualified() { owner } else { scope }),
                info.after,
            ));
        }
        Ok(())
    }
    pub(in super::super) fn bit_field_member(
        &self,
        specifiers: &Specifiers<'a>,
        field: RefNode<'a, InitDeclarator>,
        width_expr: Node<'a, super::super::ast_expressions_h::Expr>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        (alignment, packed): (u64, bool),
    ) -> Result<(), AnalyzerFailure> {
        use super::super::integral_arithmetic_h::{IsScopedEnumeration, IsSignedConstant};
        use super::super::semantic_types_h::{Constant, kAtomic};
        let scope_ref = scope.as_ref();
        if scope_ref.kind != ScopeKind::Class {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"bit-field outside a class"),
            ));
        }
        let mut ty = specifiers.r#type;
        if ty.is_some_and(|t| {
            self.auto_placeholder_ref().is_some_and(|p| ptr::eq(t, p))
                || self
                    .decltype_auto_placeholder_ref()
                    .is_some_and(|p| ptr::eq(t, p))
        }) || specifiers.deduction.is_some()
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"bit-field without a type"),
            ));
        }
        if specifiers.is_static
            || specifiers.is_extern
            || specifiers.is_thread_local
            || specifiers.is_typedef
            || specifiers.c_auto_storage
            || specifiers.is_friend
            || specifiers.is_constexpr
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a bit-field must be a non-static data member",
                ),
            ));
        }
        let field_ref = field.get();
        let mut info = DeclaratorInfo::zeroed();
        if !field_ref.declarator.is_null() || !specifiers.mode_specifiers.is_empty() {
            info = crate::compat::cpp_try!(self.declarator(
                field_ref.declarator.get().map(RefNode::get),
                ty,
                scope,
                location,
                Some(specifiers),
                super::super::analyzer_h::DeclaratorUse::Declaration,
            ));
            ty = info.r#type;
        }
        let declared_type = ty.must();
        if !IsIntegralType(declared_type)
            && declared_type.unqualified_type().kind != TypeKind::Enum
            && !(self.template_depth_.get() != 0 && self.dependent_type(declared_type))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"bit-field of non-integral type"),
            ));
        }
        if declared_type.cv & kAtomic != 0 {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"bit-field of an atomic type"),
            ));
        }
        let mut width = 0;
        if self.template_depth_.get() == 0 {
            let mut value = Constant::zero();
            if self.semantic() {
                crate::compat::cpp_try!(self.integral_constant_operand(width_expr, scope, None));
            }
            // A deferred reserved builtin call (see deferrable_statement), or a
            // soft failure, leaves no width.
            if self.deferred_reserved_call()
                || !self.integer_constant_expression(
                    width_expr,
                    Some(scope),
                    &mut value,
                    true,
                    None,
                    false,
                )?
            {
                return Ok(());
            }
            if IsScopedEnumeration(value.r#type.must())
                || (IsSignedConstant(&value) && (value.bits as i64) < 0)
            {
                return Err(Self::error(
                    self,
                    width_expr.location,
                    super::super::analyzer_h::Message::new(c"invalid bit-field width"),
                ));
            }
            width = value.bits;
            if self.c_source_.get() {
                let base = declared_type.unqualified_type();
                let boolean = base.kind == TypeKind::Fundamental
                    && base.fundamental == super::super::fundamental_type_h::FundamentalType::Bool;
                let mut size = 0;
                let mut natural = 0;
                let limit = if boolean {
                    1
                } else if base.kind == TypeKind::BitInt {
                    base.bound
                } else if self.type_size(base, &mut size, &mut natural, 0)? {
                    size.wrapping_mul(8)
                } else {
                    0
                };
                if width > limit {
                    return Err(Self::error(
                        self,
                        width_expr.location,
                        super::super::analyzer_h::Message::new(
                            c"bit-field width exceeds the width of its type",
                        ),
                    ));
                }
            }
        }
        let owner = scope
            .get_same_link(|s| &s.entity)
            .must()
            .cast::<ClassEntity>();
        let owner_ref = owner.as_ref();
        let variable: &'a VariableEntity = if info.name.is_none() {
            let variable = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                None,
                Some(scope),
                Some(declared_type),
            ));
            crate::compat::cpp_try!(self.add_data_member(
                owner,
                variable.upcast(),
                width,
                true,
                location,
                false,
            ));
            variable.as_ref()
        } else {
            if width == 0 && self.template_depth_.get() == 0 {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"named bit-field of width zero"),
                ));
            }
            let binding = crate::compat::cpp_try!(self.declare_variable(
                specifiers,
                &info,
                field_ref.initializer.get(),
                scope,
                location,
                false,
            ));
            self.arena_.set_ast_ref_link_graph(
                field,
                |f| &f.declared,
                binding.map(|b| b.as_graph_ref()),
            );
            let Some(member) = owner_ref.last_member.get() else {
                return Ok(());
            };
            let Some(binding) = binding else {
                return Ok(());
            };
            let Some(bound_entity) = binding.as_ref().entity.get() else {
                return Ok(());
            };
            if !member
                .variable
                .get()
                .is_some_and(|v| ptr::eq(v, bound_entity))
            {
                return Ok(());
            }
            binding.as_ref().entity.get_as::<VariableEntity>().must()
        };
        let member = owner_ref.last_member.get().must();
        member.width.set(width);
        member.bit_field.set(true);
        member.packed.set(packed);
        variable.bit_field.set(true);
        self.request_alignment(variable, alignment, None)
    }
}
pub fn LiteralOperatorSuffix(function: &FunctionEntity) -> *const std::ffi::c_char {
    function
        .base
        .name
        .borrow()
        .must()
        .spelling_suffix_cstr(super::super::function_records_h::kLiteralOperatorPrefix.len() - 1)
        .as_ptr()
}
