use super::*;
impl<'a> Analyzer<'a> {
    pub(super) fn scope_of_type(
        &self,
        ty: &'a Type,
        location: u32,
    ) -> Result<NamePrefix<'a>, AnalyzerFailure> {
        let empty = NamePrefix::empty();
        match ty.kind {
            TypeKind::Class => {
                let entity = ty.entity.handle().must().cast::<ClassEntity>();
                let entity_ref = entity.get();
                if entity_ref.scope.get().is_none() && self.dependent_type(ty) {
                    return Ok(NamePrefix {
                        scope: None,
                        entity: None,
                        dependent: Some(ty),
                    });
                }
                if entity_ref.scope.get().is_none()
                    && !crate::compat::cpp_try!(self.require_complete(Some(entity_ref)))
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(c"incomplete class in a nested-name-specifier"),
                        true,
                    ));
                    return Ok(empty);
                }
                Ok(NamePrefix {
                    scope: entity_ref.scope.handle(),
                    entity: Some(entity.upcast()),
                    dependent: None,
                })
            }
            TypeKind::Enum => {
                let entity = ty.entity.handle().must().cast::<EnumEntity>();
                let entity_ref = entity.get();
                Ok(NamePrefix {
                    scope: if entity_ref.scoped.get() {
                        entity_ref.scope.handle()
                    } else {
                        None
                    },
                    entity: Some(entity.upcast()),
                    dependent: None,
                })
            }
            TypeKind::TemplateParameter | TypeKind::TemplateTemplateParameter => {
                if !self.dependent_type(ty) {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"name before :: is not a class, namespace or enumeration"),
                    ));
                }
                Ok(NamePrefix {
                    scope: None,
                    entity: None,
                    dependent: Some(ty),
                })
            }
            TypeKind::BoundPack => Ok(NamePrefix {
                scope: None,
                entity: None,
                dependent: Some(ty),
            }),
            _ => {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"name before :: is not a class, namespace or enumeration"),
                    false,
                ));
                Ok(empty)
            }
        }
    }
    #[inline(never)]
    pub(in super::super) fn lookup_in(
        &self,
        prefix: &NamePrefix<'a>,
        name: &'a Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        if prefix.entity.is_none() && prefix.dependent.is_none() && prefix.scope.is_none() {
            return Ok(LookupResult::default());
        }
        if let Some(dep) = prefix.dependent {
            if filter == LookupFilter::Namespace {
                return Ok(LookupResult::default());
            }
            return Ok(LookupResult {
                binding: Some(crate::compat::cpp_try!(
                    self.dependent_member_binding(dep, name)
                )),
                ..LookupResult::default()
            });
        }
        if let Some(prefix_scope) = prefix.scope {
            let prefix_scope_ref = prefix_scope.get();
            crate::compat::cpp_try!(self.implicit_members_for(prefix_scope_ref, Some(name)));
            let mut result =
                crate::compat::cpp_try!(self.names_.qualified(prefix_scope_ref, name, filter));
            if !result.found()
                && filter != LookupFilter::Namespace
                && Self::has_dependent_bases(Some(prefix_scope_ref))
            {
                let ty = prefix.entity.must().get().r#type.get().must();
                result = LookupResult {
                    binding: Some(crate::compat::cpp_try!(
                        self.dependent_member_binding(ty, name)
                    )),
                    ..LookupResult::default()
                };
            }
            if !result.found()
                && prefix_scope.kind == ScopeKind::Class
                && !prefix_scope
                    .entity
                    .get_as::<ClassEntity>()
                    .must()
                    .complete
                    .get()
            {
                self.incomplete_classes_seen_
                    .set(self.incomplete_classes_seen_.get().wrapping_add(1));
            }
            return Ok(result);
        }
        let mut result = LookupResult::default();
        let enumeration = prefix.entity.must().cast::<EnumEntity>().get();
        if filter != LookupFilter::Ordinary {
            return Ok(result);
        }
        if let Some(owner) = enumeration.base.owner.get()
            && let Some(entry) = self.names_.find(owner, name)
            && let Some(value) = entry.value
            && value.kind == BindingKind::Enumerator
            && value.entity.get_as::<EnumeratorEntity>().is_some_and(|e| {
                e.enumeration
                    .get()
                    .is_some_and(|en| ptr::eq(en, enumeration))
            })
        {
            result.binding = Some(value);
        }
        Ok(result)
    }
    #[inline(never)]
    pub(in super::super) fn specifiers_type(
        &self,
        list: &'a ListLink<DeclSpecifier>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut out = Specifiers::zeroed();
        self.specifiers(list.view(), scope, &mut out, false, false)?;
        Ok(out.r#type)
    }
    #[inline(always)]
    pub(super) fn is_bare_complex(&self, name: &Name) -> bool {
        let components = name.components.as_slice();
        if name.global || components.len() != 1 {
            return false;
        }
        let last = &components[0];
        if last.kind != NameComponentKind::Identifier || last.has_arguments {
            return false;
        }
        let Some(id) = last.identifier() else {
            return false;
        };
        let id = ptr::from_ref(id);
        let [k0, k1, k2] = self.complex_keys_.get();
        let p0 = k0.map_or(ptr::null(), ptr::from_ref);
        let p1 = k1.map_or(ptr::null(), ptr::from_ref);
        let p2 = k2.map_or(ptr::null(), ptr::from_ref);
        (id == p0) | (id == p1) | (id == p2)
    }
    #[cold]
    #[inline(never)]
    pub(super) fn unsigned_specifier(
        &self,
        list_slice: &[DeclSpecifier],
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut is_unsigned = false;
        let mut has_sign = false;
        for specifier in list_slice {
            if specifier.kind != DeclSpecKind::Keyword || !IsTypeKeyword(specifier.keyword) {
                continue;
            }
            if has_sign
                || !matches!(
                    specifier.keyword,
                    TokenKind::KW_SIGNED | TokenKind::KW_UNSIGNED
                )
            {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"invalid combination of type specifiers"),
                ));
            }
            has_sign = true;
            is_unsigned = specifier.keyword == TokenKind::KW_UNSIGNED;
        }
        Ok(is_unsigned)
    }
    #[cold]
    #[inline(never)]
    pub(super) fn specifier_c_decltype(
        &self,
        list_slice: &[DeclSpecifier],
        s: &'a DeclSpecifier,
        (operand, builtin): (Node<'a, Expr>, Option<Node<'a, BuiltinTraitExpr>>),
        bit_int: bool,
        scope: ArenaNode<'a, Scope>,
        out: &mut Specifiers<'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if bit_int {
            let is_unsigned = self.unsigned_specifier(list_slice, s.location)?;
            let width_expr = builtin.must().get().operand.get().must();
            self.typed_value(Some(width_expr), scope)?;
            let mut width = Constant::zero();
            if self.integer_constant_expression(
                width_expr,
                Some(scope),
                &mut width,
                true,
                None,
                false,
            )? {
                let width = width.bits;
                if width < if is_unsigned { 1 } else { 2 }
                    || width > u64::from(super::super::target_model_h::bit_int_max_width)
                {
                    return Err(Self::error(
                        self,
                        width_expr.location,
                        Message::new(c"a _BitInt width is outside the supported range"),
                    ));
                }
                return Ok(Some(self.types_.bit_int(width as u32, is_unsigned)?));
            }
            return Ok(None);
        }
        let facts = self.typed_value(Some(operand), scope)?;
        let named = facts.and_then(|f| f.r#type.get());
        if named.is_some_and(|n| n.layout_flags.c_variably_modified()) {
            out.type_specifier = Some(RefNode::from_ref(s));
        }
        Ok(named)
    }
    #[inline(never)]
    pub(in super::super) fn specifiers(
        &self,
        list: ArenaSlice<'a, DeclSpecifier>,
        scope: ArenaNode<'a, Scope>,
        out: &mut Specifiers<'a>,
        lone_declaration: bool,
        deducing_class: bool,
    ) -> Result<(), AnalyzerFailure> {
        debug_assert!(
            out.r#type.is_none()
                && out.cv == 0
                && !out.is_typedef
                && !out.is_extern
                && !out.is_static
        );
        let scope_ref = scope.as_ref();
        let list_slice = list.as_slice();
        if let Some(first) = list_slice.first() {
            out.location = first.location;
            if self.c_source_.get() {
                out.quiet_c_extensions = first.quiet_c_extensions;
            }
        }
        out.uses = self.names_.dependent_uses();
        let named_with_alignment = |out: &mut Specifiers<'a>,
                                    name: &'a Name|
         -> Result<Option<&'a Type>, AnalyzerFailure> {
            let named = crate::compat::cpp_try!(self.named_type(name, scope, NameTypeUse::Type));
            // A name that failed (in a substitution, 14.8.2p8) found no binding.
            // named_type stores the binding before it returns a type, so a found
            // type always has one; a failed name leaves the previous one.
            if named.is_some()
                && let Some(binding) = self.named_binding_.get()
                && Binding::aligned_alias(binding)
            {
                out.alias_alignment =
                    self.declared_alignment(ptr::from_ref(binding).cast(), 0) as u32;
            }
            Ok(named)
        };
        if let [only] = list_slice {
            if only.kind == DeclSpecKind::Keyword && IsTypeKeyword(only.keyword) {
                out.r#type = Some(self.keyword_type(list_slice, out.location)?);
                return Ok(());
            }
            if only.kind == DeclSpecKind::Name
                && !deducing_class
                && let Some(name) = only.name()
                && !self.is_bare_complex(name.get())
            {
                let named = named_with_alignment(out, name.get())?;
                out.r#type = if self.failed() { None } else { named };
                return Ok(());
            }
        }
        let (cv, mut keywords, has_other) =
            crate::compat::cpp_try!(self.read_declaration_keywords(list_slice, out));
        if out.is_consteval && out.is_typedef {
            return Err(Self::error(
                self,
                out.location,
                Message::new(c"consteval in a typedef declaration"),
            ));
        }
        if self.c_source_.get()
            && out.is_constexpr
            && (lone_declaration
                || out.is_typedef
                || out.is_extern
                || out.is_thread_local
                || out.is_inline)
        {
            return Err(Self::error(
                self,
                out.location,
                Message::new(c"constexpr requires an object definition in C"),
            ));
        }
        if out.is_constinit
            && (lone_declaration || out.is_constexpr || out.is_typedef || out.is_friend)
        {
            return Err(Self::error(
                self,
                out.location,
                Message::new(
                    c"__constinit requires a variable declaration without constexpr, typedef or friend",
                ),
            ));
        }
        let mut ty: Option<&'a Type> = None;
        let mut int128 = false;
        let mut complex = false;
        let mut has_vector = false;
        if has_other {
            for (i, s) in list_slice.iter().enumerate() {
                let mut named: Option<&'a Type> = None;
                match s.kind {
                    DeclSpecKind::Mode => {
                        out.mode_specifiers = list;
                        continue;
                    }
                    DeclSpecKind::Vector => {
                        has_vector = true;
                        continue;
                    }
                    DeclSpecKind::Keyword
                    | DeclSpecKind::Constinit
                    | DeclSpecKind::AtomicQualifier => {
                        continue;
                    }
                    DeclSpecKind::Name => {
                        let name = s.name().must().get();
                        if self.is_bare_complex(name) {
                            if complex {
                                return Err(Self::error(
                                    self,
                                    s.location,
                                    Message::new(c"_Complex repeated in a decl-specifier-seq"),
                                ));
                            }
                            complex = true;
                            continue;
                        }
                        if deducing_class && !out.is_typedef && !out.is_friend {
                            out.deduction =
                                self.deduction_template(std::slice::from_ref(s), scope)?;
                        }
                        if let Some(deduction) = out.deduction {
                            named = Some(deduction);
                            out.type_specifier = Some(RefNode::from_ref(s));
                        } else {
                            named = named_with_alignment(out, name)?;
                            if keywords
                                && !int128
                                && named.is_some_and(|n| {
                                    ptr::eq(n, self.types_.fundamental(FundamentalType::Int128))
                                })
                                && IsBareName(name, &[self.int128_key_.get()])
                            {
                                int128 = true;
                                continue;
                            }
                        }
                    }
                    DeclSpecKind::ConstrainedAuto => {
                        named = if s.keyword == TokenKind::KW_AUTO {
                            self.auto_placeholder_ref()
                        } else {
                            self.decltype_auto_placeholder_ref()
                        };
                        out.type_specifier = Some(RefNode::from_ref(s));
                    }
                    DeclSpecKind::CAutoType => {
                        named = self.auto_placeholder_ref();
                        out.type_specifier = Some(RefNode::from_ref(s));
                    }
                    DeclSpecKind::Decltype => {
                        let operand = s.operand().must();
                        let builtin = operand.downcast::<BuiltinTraitExpr>();
                        let bit_int = builtin.is_some_and(|b| b.r#trait == GnuTrait::BitInt);
                        if self.c_source_.get()
                            && (bit_int
                                || builtin.is_some_and(|b| {
                                    IsTypeofOperand(b.r#trait) || b.r#trait == GnuTrait::AddAtomic
                                }))
                        {
                            named = self.specifier_c_decltype(
                                list_slice,
                                s,
                                (operand, builtin),
                                bit_int,
                                scope,
                                out,
                            )?;
                        } else {
                            named = self.decltype_type(Some(operand), Some(scope))?;
                        }
                        if bit_int {
                            keywords = false;
                        }
                    }
                    DeclSpecKind::DecltypeAuto => {
                        if !self.cxx14_.get() {
                            return Err(Self::error(
                                self,
                                s.location,
                                Message::new(c"decltype(auto) requires C++14"),
                            ));
                        }
                        named = self.decltype_auto_placeholder_ref();
                    }
                    DeclSpecKind::Class => {
                        if out.is_friend {
                            return Err(Self::error(
                                self,
                                s.location,
                                Message::new(c"a class defined in a friend declaration"),
                            ));
                        }
                        out.type_specifier = Some(RefNode::from_ref(s));
                        out.defines = true;
                        out.declared = crate::compat::cpp_try!(self.class_specifier(
                            s.class_specifier().must(),
                            scope,
                            out,
                        ));
                        named = out.declared.must().as_ref().r#type.get();
                    }
                    DeclSpecKind::Elaborated => {
                        out.type_specifier = Some(RefNode::from_ref(s));
                        out.elaborated = true;
                        let tag_only = lone_declaration
                            && !(self.c_ms_anonymous_structs_.get()
                                && scope_ref.kind == ScopeKind::Class);
                        out.declared = crate::compat::cpp_try!(self.elaborated_class(
                            RefNode::from_ref(s),
                            scope,
                            tag_only,
                            out.is_friend,
                            Some(&mut out.declared_binding),
                        ));
                        named = out.declared.and_then(|d| d.as_ref().r#type.get());
                    }
                    DeclSpecKind::Enum => {
                        out.type_specifier = Some(RefNode::from_ref(s));
                        let enum_spec = s.enum_specifier().must();
                        out.defines = enum_spec.has_body;
                        out.elaborated = !out.defines;
                        if self.c23_.get()
                            && out.elaborated
                            && !enum_spec.underlying.is_null()
                            && (!lone_declaration || list_slice.len() != 1)
                        {
                            return Err(Self::error(
                                self,
                                s.location,
                                Message::new(
                                    c"a fixed enumeration declaration without a body must stand alone",
                                ),
                            ));
                        }
                        out.declared = crate::compat::cpp_try!(self.enum_specifier(
                            enum_spec,
                            scope,
                            lone_declaration,
                            Some(&mut out.declared_binding),
                        ));
                        named = out.declared.and_then(|d| d.as_ref().r#type.get());
                    }
                    _ => {}
                }
                if self.failed() {
                    out.r#type = None;
                    return Ok(());
                }
                if ty.is_some() {
                    return Err(Self::error(
                        self,
                        s.location,
                        Message::new(c"more than one type in a declaration"),
                    ));
                }
                ty = named;
                if out.type_specifier.is_some_and(|ts| ptr::eq(ts.as_ptr(), s)) {
                    out.leading_specifiers = i != 0;
                }
            }
        }
        if keywords {
            if ty.is_some() {
                return Err(Self::error(
                    self,
                    out.location,
                    Message::new(c"more than one type in a declaration"),
                ));
            }
            ty = Some(if int128 {
                self.types_
                    .fundamental_ref(if self.unsigned_specifier(list_slice, out.location)? {
                        FundamentalType::UnsignedInt128
                    } else {
                        FundamentalType::Int128
                    })
                    .must()
            } else {
                crate::compat::cpp_try!(self.keyword_type(list_slice, out.location))
            });
        }
        self.qualify_declared_type(ty, out, list_slice, scope, cv, (complex, has_vector))
    }

    fn qualify_declared_type(
        &self,
        mut ty: Option<&'a Type>,
        out: &mut Specifiers<'a>,
        list_slice: &'a [DeclSpecifier],
        scope: ArenaNode<'a, Scope>,
        cv: u8,
        (complex, has_vector): (bool, bool),
    ) -> Result<(), AnalyzerFailure> {
        if complex {
            let base =
                ty.unwrap_or_else(|| self.types_.fundamental_ref(FundamentalType::Double).must());
            if base.kind != TypeKind::Fundamental
                || IsVoid(base)
                || base.fundamental == FundamentalType::Bool
                || base.fundamental == FundamentalType::NullptrT
            {
                return Err(Self::error(
                    self,
                    out.location,
                    Message::new(c"_Complex of a type that is no arithmetic type"),
                ));
            }
            ty = Some(crate::compat::cpp_try!(self.types_.complex(base)));
        }
        if out.auto_type {
            if ty.is_some() {
                return Err(Self::error(
                    self,
                    out.location,
                    Message::new(c"auto with another type specifier"),
                ));
            }
            ty = self.auto_placeholder_ref();
        }
        let Some(ty) = ty else {
            out.r#type = None;
            if cv != 0 {
                return Err(Self::error(
                    self,
                    out.location,
                    Message::new(c"cv-qualifier without a type"),
                ));
            }
            return Ok(());
        };
        if cv != 0 {
            let is_auto = self
                .auto_placeholder_ref()
                .map_or(ptr::null(), ptr::from_ref)
                == ptr::from_ref(ty);
            let is_decltype_auto = self
                .decltype_auto_placeholder_ref()
                .map_or(ptr::null(), ptr::from_ref)
                == ptr::from_ref(ty);
            if is_auto
                && out
                    .type_specifier
                    .is_some_and(|ts| ts.kind == DeclSpecKind::CAutoType)
            {
                out.r#type = Some(ty);
                out.cv = cv;
                return Ok(());
            }
            if is_decltype_auto {
                return Err(Self::error(
                    self,
                    out.location,
                    Message::new(c"decltype(auto) cannot be cv-qualified"),
                ));
            }
            if self.c_before_c99_.get() && !out.quiet_c_extensions {
                let mut element = ty;
                while let Some(next) = element.array_element() {
                    element = next;
                }
                if element.cv & cv != 0 {
                    Self::require_c_extension(
                        self,
                        out.location,
                        CEdition::C99,
                        c"repeating a typedef's type qualifier requires C99",
                    )?;
                }
            }
            if cv & kAtomic != 0
                && (ty.kind == TypeKind::Array || ty.kind == TypeKind::Function || IsVoid(ty))
            {
                return Err(Self::error(
                    self,
                    out.location,
                    Message::new(c"_Atomic qualifier requires an object type other than an array"),
                ));
            }
            if cv & kRestrict != 0 {
                if !SupportsCRestrict(ty) {
                    return Err(Self::error(
                        self,
                        out.location,
                        Message::new(c"restrict requires a pointer to an object type"),
                    ));
                }
                if ty.kind == TypeKind::Array {
                    Self::require_c_extension(
                        self,
                        out.location,
                        CEdition::C23,
                        c"restrict on an array of pointers is a C23 extension",
                    )?;
                }
            }
            out.r#type = if is_auto {
                Some(ty)
            } else {
                Some(crate::compat::cpp_try!(self.types_.qualified(ty, cv)))
            };
            out.cv = cv;
        } else {
            out.r#type = Some(ty);
        }
        if has_vector
            && !(out
                .type_specifier
                .is_some_and(|ts| ts.kind == DeclSpecKind::CAutoType)
                && self
                    .auto_placeholder_ref()
                    .map_or(ptr::null(), ptr::from_ref)
                    == ptr::from_ref(ty))
        {
            for s in list_slice {
                if s.kind == DeclSpecKind::Vector {
                    out.r#type = crate::compat::cpp_try!(self.vector_type(
                        out.r#type,
                        s.operand().must(),
                        s.keyword == TokenKind::KW_SIZEOF,
                        scope,
                        s.location,
                    ));
                }
            }
        }
        Ok(())
    }

    fn read_declaration_keywords(
        &self,
        list_slice: &'a [DeclSpecifier],
        out: &mut Specifiers<'a>,
    ) -> Result<(u8, bool, bool), AnalyzerFailure> {
        let mut cv = 0u8;
        let mut keywords = false;
        let mut has_other = false;
        for s in list_slice {
            if s.kind != DeclSpecKind::Keyword {
                if s.kind == DeclSpecKind::AtomicQualifier {
                    cv |= kAtomic;
                } else if s.kind == DeclSpecKind::Constinit {
                    if out.is_constinit {
                        return Err(Self::error(
                            self,
                            s.location,
                            Message::new(c"__constinit repeated in a decl-specifier-seq"),
                        ));
                    }
                    out.is_constinit = true;
                } else {
                    has_other = true;
                }
                continue;
            }
            match s.keyword {
                TokenKind::KW_TYPEDEF => out.is_typedef = true,
                TokenKind::KW_FRIEND => out.is_friend = true,
                TokenKind::KW_EXTERN => out.is_extern = true,
                TokenKind::KW_STATIC => out.is_static = true,
                TokenKind::KW_REGISTER => {
                    if self.c_source_.get() && out.is_register {
                        return Err(Self::error(
                            self,
                            s.location,
                            Message::new(c"repeated register storage-class specifier"),
                        ));
                    }
                    out.is_register = true;
                }
                TokenKind::KW_CONSTEXPR => {
                    if out.is_consteval {
                        return Err(Self::error(
                            self,
                            s.location,
                            Message::new(c"constexpr and consteval in one declaration"),
                        ));
                    }
                    if self.c_source_.get() && out.is_constexpr {
                        return Err(Self::error(
                            self,
                            s.location,
                            Message::new(c"repeated constexpr storage-class specifier"),
                        ));
                    }
                    out.is_constexpr = true;
                }
                TokenKind::KW_CONSTEVAL => {
                    if out.is_constexpr {
                        return Err(Self::error(
                            self,
                            s.location,
                            Message::new(c"constexpr or consteval repeated with consteval"),
                        ));
                    }
                    out.is_consteval = true;
                    out.is_constexpr = true;
                }
                TokenKind::KW_INLINE => out.is_inline = true,
                TokenKind::KW_VIRTUAL => out.is_virtual = true,
                TokenKind::KW_THREAD_LOCAL => out.is_thread_local = true,
                TokenKind::KW_MUTABLE => out.is_mutable = true,
                TokenKind::KW_EXPLICIT => {
                    if out.is_explicit
                        && (out.explicit_condition.is_some() || s.operand().is_some())
                    {
                        return Err(Self::error(
                            self,
                            s.location,
                            Message::new(c"an explicit-specifier repeated in a decl-specifier-seq"),
                        ));
                    }
                    out.is_explicit = true;
                    out.explicit_condition = s.operand();
                }
                TokenKind::KW_AUTO => {
                    if self.c_source_.get() {
                        out.c_auto_storage = true;
                    } else {
                        out.auto_type = true;
                    }
                }
                TokenKind::KW_CONST | TokenKind::KW_VOLATILE | TokenKind::KW_RESTRICT => {
                    let bit = CvBit(s.keyword);
                    if cv & bit != 0 {
                        if !self.c_source_.get() {
                            return Err(Self::error(
                                self,
                                s.location,
                                Message::new(
                                    c"a cv-qualifier repeated in a decl-specifier-seq (7.1.6p2)",
                                ),
                            ));
                        }
                        if self.c_before_c99_.get() && !s.quiet_c_extensions {
                            Self::require_c_extension(
                                self,
                                s.location,
                                CEdition::C99,
                                c"a repeated type qualifier requires C99",
                            )?;
                        }
                    }
                    cv |= bit;
                }
                _ => keywords = keywords || IsTypeKeyword(s.keyword),
            }
        }

        Ok((cv, keywords, has_other))
    }

    pub(in super::super) fn vector_type(
        &self,
        ty: Option<&'a Type>,
        size: Node<'a, Expr>,
        bytes: bool,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let Some(ty) = ty else {
            return Ok(None);
        };
        let lane = ty.unqualified_type();
        let mut value = Constant::zero();
        if self.template_depth_.get() != 0
            && (self.dependent_type(lane)
                || !crate::compat::cpp_try!(self.constant_value(
                    Some(size),
                    Some(scope),
                    &mut value,
                    false,
                )))
        {
            let owner = crate::compat::cpp_try!(self.dependent_decltype(size, scope));
            let v = crate::compat::cpp_try!(
                self.types_.vector_with_kind(lane, 0, owner, bytes, !bytes)
            );
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.qualified(v, ty.cv)
            )));
        }
        if !crate::compat::cpp_try!(self.integral_constant(size, Some(scope), &mut value)) {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a vector size that is no positive integral constant"),
            ));
        }
        let v = crate::compat::cpp_try!(self.checked_vector(lane, value.bits, bytes, location));
        match v {
            Some(v) => Ok(Some(crate::compat::cpp_try!(
                self.types_.qualified(v, ty.cv)
            ))),
            None => Ok(None),
        }
    }
    #[inline(never)]
    pub(in super::super) fn vector_reinterpretation(
        &self,
        from: &'a Type,
        to: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let from = from.unqualified_type();
        let to = to.unqualified_type();
        let fv = from.kind == TypeKind::Vector;
        let tv = to.kind == TypeKind::Vector;
        if (!fv && !tv)
            || (fv && !from.owner.is_null())
            || (tv && !to.owner.is_null())
            || (!fv && (!IsIntegralType(from) || from.fundamental == FundamentalType::Bool))
            || (!tv && !IsIntegralType(to))
        {
            return Ok(false);
        }
        let mut fs = 0;
        let mut ts = 0;
        let mut align = 0;
        Ok(
            crate::compat::cpp_try!(self.object_layout(from, &mut fs, &mut align))
                && crate::compat::cpp_try!(self.object_layout(to, &mut ts, &mut align))
                && fs == ts,
        )
    }
    #[inline(never)]
    pub(in super::super) fn named_type(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
        usage: NameTypeUse,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        if name.typename_keyword.get() && !name.qualified() {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"typename applied to an unqualified name"),
            ));
        }
        let result = crate::compat::cpp_try!(self.lookup_name(name, scope, LookupFilter::Ordinary));
        if self.failed() {
            return Ok(None);
        }
        let binding = result.binding.map(ArenaNode::as_ref);
        let last = name.last_component();
        if usage == NameTypeUse::TemplateArgument {
            let dependent = name.qualified() && self.last_prefix_.get().dependent.is_some();
            let templ = if dependent
                && last.template_keyword
                && let Some(dep) = self.last_prefix_.get().dependent
            {
                Some(crate::compat::cpp_try!(
                    self.dependent_template_name(dep, last.identifier().must(),)
                ))
            } else if let Some(binding_node) = result.binding {
                crate::compat::cpp_try!(
                    self.template_name_type(binding_node, result.injected_template)
                )
            } else {
                None
            };
            if let Some(templ) = templ {
                if !dependent && self.semantic() && self.template_depth_.get() == 0 {
                    if name.qualified()
                        && let Some(ps) = self.last_prefix_.get().scope
                        && ps.kind == ScopeKind::Class
                    {
                        crate::compat::cpp_try!(Self::check_access(
                            self,
                            binding,
                            ps.get().entity.get_as::<ClassEntity>(),
                            None,
                            Some(scope_ref),
                            name.location,
                        ));
                    } else if !name.qualified()
                        && let Some(binding_ref) = binding
                    {
                        crate::compat::cpp_try!(Self::check_unqualified_access(
                            self,
                            binding_ref,
                            Some(scope_ref),
                            name.location,
                        ));
                    }
                }
                self.named_binding_.set(binding);
                return Ok(Some(templ));
            }
        }
        let binding_ref = binding.must();
        if name.qualified() && !name.typename_keyword.get() {
            if self.last_prefix_.get().dependent.is_some() || IsDependentMember(binding_ref) {
                return Err(Self::error(
                    self,
                    name.location,
                    Message::new(c"a dependent qualified name needs typename to name a type"),
                ));
            }
            if self.owner_specifiers_.get()
                && let Some(ps) = self.last_prefix_.get().scope
                && Self::templated_class(Some(ps.get()))
            {
                return Err(Self::error(
                    self,
                    name.location,
                    Message::new(
                        c"a dependent qualified name before the declarator-id needs typename",
                    ),
                ));
            }
            if let Some(ps) = self.last_prefix_.get().scope
                && ptr::eq(binding_ref.declared_in.ptr(), ps.get())
                && binding_ref.kind == BindingKind::Type
                && binding_ref.entity.ptr() == ps.entity.ptr()
                && !last.has_arguments
            {
                self.named_binding_.set(Some(binding_ref));
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    name.location,
                    Message::new(
                        c"a class's qualified injected-class-name names its constructor, not a type",
                    ),
                    false,
                ));
                return Ok(None);
            }
        }
        if !last.has_arguments
            && !crate::compat::cpp_try!(self.check_template_name_type(binding_ref, name.location))
        {
            return Ok(None);
        }
        self.named_binding_.set(Some(binding_ref));
        let ty = crate::compat::cpp_try!(self.binding_type(binding_ref, name.location)).must();
        if ty.kind == TypeKind::Template || ty.kind == TypeKind::TemplateTemplateParameter {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"a template-name without a template argument list"),
            ));
        }
        Ok(Some(ty))
    }
    #[cold]
    #[inline(never)]
    pub(super) fn lookup_dependent_template_id(
        &self,
        dep: &'a Type,
        ident: &'a Identifier,
        last: &'a NameComponent,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        if !last.template_keyword {
            return Err(Self::error(
                self,
                last.location,
                Message::new(c"a dependent member template-id needs template"),
            ));
        }
        let prefix = self.last_prefix_.get();
        let mut arguments = TypeList::new();
        if !crate::compat::cpp_try!(self.template_arguments(
            last,
            scope,
            &mut arguments,
            None,
            None,
        )) {
            return Ok(LookupResult::default());
        }
        let templ = crate::compat::cpp_try!(self.dependent_template_name(dep, ident));
        let specialized =
            crate::compat::cpp_try!(
                self.specialize_template(templ, &mut arguments, last.location,)
            );
        let binding = match specialized {
            Some(specialized) => {
                let templ_entity = self.types_.entity_node(templ).must();
                Some(crate::compat::cpp_try!(
                    self.specialization_binding(specialized, templ_entity)
                ))
            }
            None => None,
        };
        self.last_prefix_.set(prefix);
        Ok(LookupResult {
            binding,
            ..LookupResult::default()
        })
    }
    #[inline(always)]
    pub(super) fn lookup_template_id_binding(
        &self,
        binding: ArenaNode<'a, Binding>,
        last: &'a NameComponent,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let prefix = self.last_prefix_.get();
        let mut specialization =
            crate::compat::cpp_try!(self.template_id_binding(binding, last, scope));
        if self.failed() {
            return Ok(LookupResult::default());
        }
        if specialization.is_none() {
            specialization =
                crate::compat::cpp_try!(self.variable_template_binding(binding, last, scope));
        }
        let Some(specialization) = specialization else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a template-id that names no class or variable template"),
            ));
        };
        self.last_prefix_.set(prefix);
        Ok(LookupResult {
            binding: Some(specialization),
            ..LookupResult::default()
        })
    }
    pub(in super::super) fn lookup_bare_name(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
        filter: LookupFilter,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        self.lookup_name_slice(name, name.components.as_slice(), true, scope, filter)
    }
    pub(in super::super) fn lookup_name_prefix(
        &self,
        name: &'a Name,
        prefix_len: usize,
        scope: ArenaNode<'a, Scope>,
        filter: LookupFilter,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        self.lookup_name_slice(
            name,
            &name.components.as_slice()[..prefix_len],
            false,
            scope,
            filter,
        )
    }
    pub(super) fn lookup_name_slice(
        &self,
        name: &'a Name,
        components: &'a [NameComponent],
        bare_last: bool,
        scope: ArenaNode<'a, Scope>,
        filter: LookupFilter,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let location = name.location;
        let scope_ref = scope.as_ref();
        let last = components.last().must();
        if last.kind != NameComponentKind::Identifier {
            return Err(Self::error(
                self,
                location,
                Message::new(c"operator and special member names are not supported here"),
            ));
        }
        let qualified = name.global || components.len() > 1;
        let ident = last.identifier().must();
        let last_has_arguments = !bare_last && last.has_arguments;
        self.last_prefix_.set(NamePrefix::empty());
        let result = if !qualified {
            crate::compat::cpp_try!(self.unqualified(scope, ident, filter))
        } else {
            self.last_prefix_
                .set(crate::compat::cpp_try!(self.name_prefix(
                    name.global,
                    components,
                    scope,
                    false
                )));
            if self.failed() {
                return Ok(LookupResult::default());
            }
            let prefix = self.last_prefix_.get();
            let mut qualified = crate::compat::cpp_try!(self.lookup_in(&prefix, ident, filter));
            if !qualified.found()
                && name.global
                && components.len() == 1
                && filter == LookupFilter::Ordinary
            {
                qualified = crate::compat::cpp_try!(self.builtin_lookup(ident, qualified));
            }
            if !qualified.found() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"undeclared name"),
                    false,
                ));
                return Ok(qualified);
            }
            qualified
        };
        let Some(binding) = result.binding else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"undeclared name"),
            ));
        };
        if result.ambiguous && !(result.injected_template && last_has_arguments) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"ambiguous name"),
                false,
            ));
            return Ok(LookupResult::default());
        }
        if self.template_depth_.get() != 0
            && self.body_field(|body| &body.pattern).unwrap_or(false)
            && let Some(declared_in) = binding.declared_in.get()
            && declared_in.kind == ScopeKind::Class
            && (binding.access.get() != Access::Public
                || self.last_prefix_.get().scope.is_some_and(|ps| {
                    ps.kind == ScopeKind::Class && !ptr::eq(ps.get(), declared_in)
                }))
        {
            self.names_.note_dependent_use();
        }
        if self.semantic()
            && let Some(ps) = self.last_prefix_.get().scope
            && ps.kind == ScopeKind::Class
            && binding.kind != BindingKind::Function
            && (self.template_depth_.get() == 0 || Self::InstanceMemberTemplate(Some(scope_ref)))
        {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(binding.as_ref()),
                ps.get().entity.get_as::<ClassEntity>(),
                None,
                Some(scope_ref),
                location,
            ));
        } else if self.semantic()
            && self.template_depth_.get() == 0
            && !qualified
            && binding.kind != BindingKind::Function
        {
            crate::compat::cpp_try!(Self::check_unqualified_access(
                self,
                binding.as_ref(),
                Some(scope_ref),
                location,
            ));
        }
        if last_has_arguments {
            if let Some(dep) = self.last_prefix_.get().dependent
                && name.typename_keyword.get()
            {
                return self.lookup_dependent_template_id(dep, ident, last, scope);
            }
            if self.last_prefix_.get().dependent.is_none()
                && binding.kind != BindingKind::Function
                && binding.kind != BindingKind::Concept
            {
                return self.lookup_template_id_binding(binding, last, scope, location);
            }
        }
        Ok(result)
    }
    #[inline(never)]
    pub(in super::super) fn lookup_name(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
        filter: LookupFilter,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let last = name.last_component();
        if last.kind != NameComponentKind::Identifier {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"operator and special member names are not supported here"),
            ));
        }
        let scope_ref = scope.as_ref();
        let ident = last.identifier().must();
        self.last_prefix_.set(NamePrefix::empty());
        let result = if !name.qualified() {
            crate::compat::cpp_try!(self.unqualified(scope, ident, filter))
        } else {
            self.last_prefix_.set(crate::compat::cpp_try!(
                self.name_prefix_of(name, scope, false)
            ));
            if self.failed() {
                return Ok(LookupResult::default());
            }
            let prefix = self.last_prefix_.get();
            let mut qualified = crate::compat::cpp_try!(self.lookup_in(&prefix, ident, filter));
            if !qualified.found()
                && name.global
                && name.components.len() == 1
                && filter == LookupFilter::Ordinary
            {
                qualified = crate::compat::cpp_try!(self.builtin_lookup(ident, qualified));
            }
            if !qualified.found() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    name.location,
                    Message::new(c"undeclared name"),
                    false,
                ));
                return Ok(qualified);
            }
            qualified
        };
        let Some(binding) = result.binding else {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"undeclared name"),
            ));
        };
        if result.ambiguous && !(result.injected_template && last.has_arguments) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                name.location,
                Message::new(c"ambiguous name"),
                false,
            ));
            return Ok(LookupResult::default());
        }
        if self.template_depth_.get() != 0
            && self.body_field(|body| &body.pattern).unwrap_or(false)
            && let Some(declared_in) = binding.declared_in.get()
            && declared_in.kind == ScopeKind::Class
            && (binding.access.get() != Access::Public
                || self.last_prefix_.get().scope.is_some_and(|ps| {
                    ps.kind == ScopeKind::Class && !ptr::eq(ps.get(), declared_in)
                }))
        {
            self.names_.note_dependent_use();
        }
        if self.semantic()
            && let Some(ps) = self.last_prefix_.get().scope
            && ps.kind == ScopeKind::Class
            && binding.kind != BindingKind::Function
            && (self.template_depth_.get() == 0 || Self::InstanceMemberTemplate(Some(scope_ref)))
        {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(binding.as_ref()),
                ps.get().entity.get_as::<ClassEntity>(),
                None,
                Some(scope_ref),
                name.location,
            ));
        } else if self.semantic()
            && self.template_depth_.get() == 0
            && !name.qualified()
            && binding.kind != BindingKind::Function
        {
            crate::compat::cpp_try!(Self::check_unqualified_access(
                self,
                binding.as_ref(),
                Some(scope_ref),
                name.location,
            ));
        }
        if last.has_arguments {
            if let Some(dep) = self.last_prefix_.get().dependent
                && name.typename_keyword.get()
            {
                return self.lookup_dependent_template_id(dep, ident, last, scope);
            }
            if self.last_prefix_.get().dependent.is_none()
                && binding.kind != BindingKind::Function
                && binding.kind != BindingKind::Concept
            {
                return self.lookup_template_id_binding(binding, last, scope, name.location);
            }
        }
        Ok(result)
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn declarator_without_pack(
        &self,
        decl: Option<&'a Declarator>,
        ty: Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        specs: Option<&Specifiers<'a>>,
        use_: DeclaratorUse,
    ) -> Result<DeclaratorInfo<'a>, AnalyzerFailure> {
        self.declarator_flags_.set(DECLARATOR_SKIP_PACK);
        self.declarator(decl, ty, scope, location, specs, use_)
    }
    #[cold]
    #[inline(never)]
    pub(super) fn apply_c_nested_type_attributes(
        &self,
        decl: &'a Declarator,
        mut ty: Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut nested = decl.nested.get();
        while let Some(nested_node) = nested {
            let mut attr = nested_node.get().attributes.get();
            while let Some(current_attr) = attr {
                let attr_ref = current_attr.get();
                if attr_ref.c_declarator_prefix.get() && ty.is_some() {
                    ty = if attr_ref.kind == AttributeKind::Mode {
                        crate::compat::cpp_try!(self.mode_type(
                            ty,
                            attr_ref.mode(),
                            attr_ref.location,
                        ))
                    } else {
                        crate::compat::cpp_try!(self.vector_type(
                            ty,
                            attr_ref.expression.get().must(),
                            attr_ref.kind == AttributeKind::VectorSize,
                            scope,
                            attr_ref.location,
                        ))
                    };
                }
                attr = attr_ref.next.get();
            }
            nested = nested_node.get().nested.get();
        }
        Ok(ty)
    }
}
