use super::*;

struct DeclaratorShape<'a> {
    ty: Option<&'a Type>,
    function: Option<&'a DeclaratorSuffix>,
    array: Option<&'a DeclaratorSuffix>,
    c_parameter_array: Option<&'a DeclaratorSuffix>,
    last: Option<&'a DeclaratorSuffix>,
    defaults: Option<&'a ParameterClause>,
}
impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    pub(super) fn apply_c_parameter_array(
        &self,
        ty: Option<&'a Type>,
        array: Option<&'a DeclaratorSuffix>,
        c_param_array: &'a DeclaratorSuffix,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let cur_ty = ty.must();
        if cur_ty.kind != TypeKind::Array || array.is_none_or(|a| !ptr::eq(a, c_param_array)) {
            return Err(Self::error(
                self,
                location,
                Message::new(c"C array qualifiers require the outermost parameter array"),
            ));
        }
        const {
            assert!(
                kConst == DeclaratorSuffix::kArrayConst
                    && kVolatile == DeclaratorSuffix::kArrayVolatile
                    && kAtomic == DeclaratorSuffix::kArrayAtomic
                    && kRestrict == DeclaratorSuffix::kArrayRestrict,
                "array qualifier bits must agree with the parsed declarator"
            );
        }
        let pointer = crate::compat::cpp_try!(self.types_.pointer(cur_ty.element_type().must()));
        Ok(Some(crate::compat::cpp_try!(
            self.types_.qualified(pointer, c_param_array.array_cv)
        )))
    }
    #[cold]
    #[inline(never)]
    pub(super) fn attach_pending_prototype(
        &self,
        info_name: RefNode<'a, Name>,
        after: ArenaNode<'a, Scope>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let prototype = self.pending_prototype_.get().scope.must();
        let specialization = info_name.last_component().has_arguments;
        let label = if specialization {
            crate::compat::cpp_try!(self.specialization_key(info_name.get()))
                .map(|id| BorrowedCStr::new(id.spelling_cstr()))
        } else {
            crate::compat::cpp_try!(
                self.declared_name(info_name.get(), self.declaration_scope(after.as_ref()))
            )
            .label
        };
        let label = label.or_else(|| {
            info_name
                .get()
                .last_component()
                .identifier()
                .map(|id| BorrowedCStr::new(id.spelling_cstr()))
        });
        prototype.set_cstr_link(|s| &s.label, label);
        Self::attach_scope_node(prototype, scope);
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn declarator(
        &self,
        decl: Option<&'a Declarator>,
        mut ty: Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        specs: Option<&Specifiers<'a>>,
        use_: DeclaratorUse,
    ) -> Result<DeclaratorInfo<'a>, AnalyzerFailure> {
        let flags = self.declarator_flags_.get();
        if flags != 0 {
            self.declarator_flags_.set(0);
        }
        let mut info = DeclaratorInfo::zeroed();
        let Some(decl) = decl else {
            info.location = location;
            // An invalid vector in a substitution (14.8.2p8) is its failure.
            if ty.is_none() && self.failed() {
                return Ok(info);
            }
            info.after = Some(scope);
            if specs.is_some_and(|s| !s.mode_specifiers.is_empty()) {
                ty = crate::compat::cpp_try!(self.declaration_mode_type(ty, specs, None));
                if self.failed() {
                    return Ok(info);
                }
            }
            info.r#type = ty;
            self.pending_prototype_.set(PendingPrototype::empty());
            return Ok(info);
        };
        let expand_pack = flags & DECLARATOR_SKIP_PACK == 0;
        info.location = decl.location;
        info.name = DeclaratorId(Some(RefNode::from_ref(decl)));
        let attributes = decl.attributes.get();
        if let Some(first_attr) = attributes {
            let mut attr = Some(first_attr);
            while let Some(current_attr) = attr
                && ty.is_some()
            {
                let attr_ref = current_attr.get();
                if attr_ref.kind == AttributeKind::VectorSize
                    || attr_ref.kind == AttributeKind::ExtVectorType
                {
                    ty = crate::compat::cpp_try!(self.vector_type(
                        ty,
                        attr_ref.expression.get().must(),
                        attr_ref.kind == AttributeKind::VectorSize,
                        scope,
                        attr_ref.location,
                    ));
                }
                attr = attr_ref.next.get();
            }
        }
        if self.c_source_.get() && decl.c_nested_type_attributes {
            ty = crate::compat::cpp_try!(self.apply_c_nested_type_attributes(decl, ty, scope));
        }
        // An invalid vector in a substitution (14.8.2p8) is its failure.
        if ty.is_none() && self.failed() {
            return Ok(info);
        }
        let mut after = scope;
        let mut friend_namespace: Option<ArenaNode<'a, Scope>> = None;
        if let Some(info_name) = info.name
            && info_name.qualified()
        {
            let prefix = crate::compat::cpp_try!(self.name_prefix_of(info_name.get(), scope, true));
            let Some(prefix_scope) = prefix.scope.filter(|s| s.kind != ScopeKind::Enum) else {
                return Err(Self::error(
                    self,
                    info_name.location,
                    Message::new(c"qualified declarator-id must name a namespace or class member"),
                ));
            };
            let prefix_scope_node = self.arena_.own_graph(prefix_scope);
            info.qualifier = Some(prefix_scope_node);
            if specs.is_some_and(|s| s.is_friend) && prefix_scope.kind == ScopeKind::Namespace {
                friend_namespace = Some(prefix_scope_node);
            } else {
                after =
                    crate::compat::cpp_try!(self.qualified_lookup_scope(prefix_scope_node, scope));
            }
        }
        info.after = Some(after);
        let Some(DeclaratorShape {
            mut ty,
            function,
            array,
            c_parameter_array,
            last,
            defaults,
        }) = crate::compat::cpp_try!(self.derive_declarator_type(
            decl,
            ty,
            &mut info,
            (specs, use_, flags),
            (scope, after),
            friend_namespace
        ))
        else {
            return Ok(info);
        };
        if specs.is_some_and(|s| !s.mode_specifiers.is_empty()) || attributes.is_some() {
            ty = crate::compat::cpp_try!(self.declaration_mode_type(ty, specs, attributes));
            if self.failed() {
                return Ok(info);
            }
        }
        if expand_pack && decl.pack.get() != PackPosition::None {
            ty = crate::compat::cpp_try!(self.pack_expansion_type(ty, decl.location));
        }
        if let Some(c_param_array) = c_parameter_array {
            ty = crate::compat::cpp_try!(self.apply_c_parameter_array(
                ty,
                array,
                c_param_array,
                location,
            ));
        }
        info.r#type = ty;
        if let Some(first_attr) = attributes {
            let mut attr = Some(first_attr);
            while let Some(current_attr) = attr {
                let attr_ref = current_attr.get();
                if attr_ref.kind == AttributeKind::AsmLabel {
                    let literal = attr_ref.expression.get().must().cast::<LiteralExpr>();
                    info.asm_label = Some(crate::compat::cpp_try!(
                        self.asm_label(literal.get().spelling.bytes())
                    ));
                }
                attr = attr_ref.next.get();
            }
        }
        if let Some(func) = function
            && ty.is_some_and(|t| t.kind == TypeKind::Function)
        {
            info.function_suffix = Some(RefNode::from_ref(func));
        } else if let Some(arr) = array
            && ty.is_some_and(|t| t.kind == TypeKind::Array)
        {
            info.bound = arr.bound.get();
        }
        if let Some(last_suffix) = last
            && HasVirtSpecifier(last_suffix)
        {
            info.virt_suffix = Some(RefNode::from_ref(last_suffix));
            if !ty.is_some_and(|t| t.kind == TypeKind::Function) {
                return Err(Self::error(
                    self,
                    info.location,
                    Message::new(c"a virt-specifier in a declaration of no function"),
                ));
            }
        }
        info.parameters = info.function_suffix.and_then(|s| s.get().parameters.get());
        if let Some(defaults) = defaults
            && (use_ != DeclaratorUse::Declaration
                || specs.is_some_and(|s| s.is_typedef)
                || info
                    .parameters
                    .is_none_or(|p| !ptr::eq(p.as_ptr(), defaults)))
        {
            return Err(Self::error(
                self,
                defaults.location,
                Message::new(c"default argument in a nested function type"),
            ));
        }
        if let Some(info_params) = info.parameters
            && self
                .pending_prototype_
                .get()
                .clause
                .is_some_and(|c| ptr::eq(c.as_ptr(), info_params.as_ptr()))
            && let Some(info_name) = info.name
        {
            crate::compat::cpp_try!(self.attach_pending_prototype(info_name, after, scope));
        }
        self.pending_prototype_.set(PendingPrototype::empty());
        Ok(info)
    }

    fn derive_declarator_type(
        &self,
        decl: &'a Declarator,
        mut ty: Option<&'a Type>,
        info: &mut DeclaratorInfo<'a>,
        (specs, use_, flags): (Option<&Specifiers<'a>>, DeclaratorUse, u8),
        (scope, after): (ArenaNode<'a, Scope>, ArenaNode<'a, Scope>),
        friend_namespace: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<DeclaratorShape<'a>>, AnalyzerFailure> {
        let mut skip_outer_array = flags & DECLARATOR_SKIP_OUTER_ARRAY != 0;
        let mut last_bound: Option<ArenaNode<'a, RuntimeTypeEvaluation>> = None;

        let mut member: Option<&'a ClassEntity> = None;
        let mut member_suffix: Option<&'a DeclaratorSuffix> = None;
        if let Some(specs) = specs
            && specs.auto_type
            && !specs.is_friend
            && !specs.is_static
            && !specs.is_typedef
            && info.name.is_some()
        {
            let mut innermost = decl;
            while innermost.name.is_null() {
                innermost = innermost.nested.get().must().get();
            }
            let owner = if let Some(qualifier) = info.qualifier {
                qualifier.as_ref()
            } else {
                self.declaration_scope(scope.as_ref())
            };
            if owner.kind == ScopeKind::Class
                && let Some(first_suffix) = innermost.suffixes.as_slice().first()
                && first_suffix.kind == DeclaratorSuffixKind::Function
            {
                member = owner.entity.get_as::<ClassEntity>();
                member_suffix = Some(first_suffix);
            }
        }
        let mut function: Option<&'a DeclaratorSuffix> = None;
        let mut array: Option<&'a DeclaratorSuffix> = None;
        let mut c_parameter_array: Option<&'a DeclaratorSuffix> = None;
        let last = {
            let slice = decl.suffixes.as_slice();
            if skip_outer_array
                && matches!(slice, [only] if only.kind == DeclaratorSuffixKind::Array)
            {
                None
            } else {
                slice.last()
            }
        };
        let mut specified = false;
        let mut derivations = 0u32;
        let mut defaults: Option<&'a ParameterClause> = None;
        let mut direct_reference = false;
        let mut current = Some(decl);
        while let Some(cur) = current {
            crate::compat::cpp_try!(Self::check_stack(self, cur.location));
            let pointers = cur.pointers.as_slice();
            if let Some(first_pointer) = pointers.first() {
                // The type is null here only when the declaration supplied
                // none (a failed substitution's null type returned above). The
                // C++ runs the first ptr-operator on it and returns at the
                // failure test below.
                let Some(mut cur_ty) = ty else {
                    crate::compat::cpp_try!(self.null_ptr_operator(
                        first_pointer,
                        direct_reference,
                        scope,
                        cur.location,
                    ));
                    return Ok(None);
                };
                for pointer in pointers {
                    if direct_reference
                        && (pointer.kind == TokenKind::OP_AMP || pointer.kind == TokenKind::OP_LAND)
                    {
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            cur.location,
                            Message::new(c"reference to a reference in a declarator"),
                            false,
                        ));
                        return Ok(None);
                    }
                    cur_ty = crate::compat::cpp_try!(self.ptr_operator(
                        pointer,
                        cur_ty,
                        scope,
                        cur.location
                    ));
                    if self.failed() {
                        return Ok(None);
                    }
                    direct_reference = cur_ty.is_reference();
                    function = None;
                    array = None;
                    if specified {
                        derivations = derivations.wrapping_add(1);
                        if derivations > 1 {
                            return Err(Self::error(
                                self,
                                cur.location,
                                Message::new(
                                    c"an exception-specification on a function type nested in a declarator",
                                ),
                            ));
                        }
                    }
                }
                ty = Some(cur_ty);
            }
            let mut suffixes = cur.suffixes.as_slice();
            if skip_outer_array {
                skip_outer_array = false;
                if let Some((first, rest)) = suffixes.split_first()
                    && first.kind == DeclaratorSuffixKind::Array
                {
                    suffixes = rest;
                }
            }
            for suffix in suffixes.iter().rev() {
                if suffix.array_cv != 0 || suffix.array_static {
                    if use_ != DeclaratorUse::Parameter || c_parameter_array.is_some() {
                        return Err(Self::error(
                            self,
                            cur.location,
                            Message::new(
                                c"C array qualifiers require the outermost parameter array",
                            ),
                        ));
                    }
                    c_parameter_array = Some(suffix);
                }
                if last.is_none_or(|l| !ptr::eq(suffix, l)) && HasVirtSpecifier(suffix) {
                    return Err(Self::error(
                        self,
                        cur.location,
                        Message::new(c"a virt-specifier inside a declarator"),
                    ));
                }
                let saved_home = self.placeholder_home_.get();
                if friend_namespace.is_some() {
                    self.placeholder_home_.set(friend_namespace);
                }
                ty = crate::compat::cpp_try!(self.apply_suffix(
                    suffix,
                    ty,
                    after,
                    cur.location,
                    if member_suffix.is_some_and(|ms| ptr::eq(suffix, ms)) {
                        member
                    } else {
                        None
                    },
                    use_,
                ));
                if friend_namespace.is_some() {
                    self.placeholder_home_.set(saved_home);
                }
                if self.failed() {
                    return Ok(None);
                }
                if self.c_source_.get()
                    && suffix.kind == DeclaratorSuffixKind::Array
                    && let Some(bound_expr) = suffix.bound.get()
                    && let Some(cur_ty) = ty
                    && cur_ty
                        .runtime_bound_node()
                        .is_some_and(|rb| ptr::eq(rb.as_ptr(), bound_expr.as_ptr()))
                {
                    let step = RuntimeTypeEvaluation::alloc_array_bound(self.arena_, cur_ty, None)?;
                    if let Some(prev) = last_bound {
                        prev.set_same_link(|e| &e.next, Some(step));
                    } else {
                        info.runtime_bounds = Some(step);
                    }
                    last_bound = Some(step);
                }
                if !self.cxx17_.get()
                    && use_ == DeclaratorUse::Parameter
                    && suffix.kind == DeclaratorSuffixKind::Function
                    && Self::HasExceptionSpecification(Some(suffix))
                {
                    let cur_ty = ty.must();
                    crate::compat::cpp_try!(self.function_exception_type(
                        suffix,
                        after,
                        cur_ty.param_list(),
                    ));
                }
                direct_reference = false;
                function = if suffix.kind == DeclaratorSuffixKind::Function {
                    Some(suffix)
                } else {
                    None
                };
                if let Some(func_suffix) = function
                    && let Some(clause) = func_suffix.parameters.get().map(RefNode::get)
                    && clause.has_defaults
                {
                    if defaults.is_some_and(|d| !ptr::eq(d, clause)) {
                        return Err(Self::error(
                            self,
                            clause.location,
                            Message::new(c"default arguments in more than one function clause"),
                        ));
                    }
                    defaults = Some(clause);
                }
                array = if suffix.kind == DeclaratorSuffixKind::Array {
                    Some(suffix)
                } else {
                    None
                };
                if specified && function.is_none() {
                    return Err(Self::error(
                        self,
                        cur.location,
                        Message::new(
                            c"an exception-specification on a function type nested in a declarator",
                        ),
                    ));
                }
                specified = function.is_some() && Self::HasExceptionSpecification(function);
                derivations = 0;
            }
            current = cur.nested.get().map(RefNode::get);
        }

        Ok(Some(DeclaratorShape {
            ty,
            function,
            array,
            c_parameter_array,
            last,
            defaults,
        }))
    }

    #[inline(always)]
    pub(in super::super) fn ptr_operator(
        &self,
        pointer: &'a PtrOperator,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<&'a Type, AnalyzerFailure> {
        if self
            .decltype_auto_placeholder_ref()
            .map_or(ptr::null(), ptr::from_ref)
            == ptr::from_ref(ty)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"decltype(auto) must be the entire declared type"),
            ));
        }
        if self
            .auto_placeholder_ref()
            .map_or(ptr::null(), ptr::from_ref)
            == ptr::from_ref(ty)
            && !self.auto_declarator_.get()
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"auto with a declarator operator is not supported here"),
            ));
        }
        let cv = CvBits(pointer.cv.as_slice()) | if pointer.atomic { kAtomic } else { 0 };
        if cv & kRestrict != 0
            && (pointer.kind != TokenKind::OP_STAR || ty.kind == TypeKind::Function)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"restrict requires a pointer to an object type"),
            ));
        }
        match pointer.kind {
            TokenKind::OP_STAR => {
                let p = crate::compat::cpp_try!(self.checked_pointer(ty, location));
                return match p {
                    Some(p) => Ok(crate::compat::cpp_try!(self.types_.qualified(p, cv))),
                    None => Ok(ty),
                };
            }
            TokenKind::OP_XOR => {
                if ty.kind != TypeKind::Function
                    || self.template_depth_.get() != 0
                    || self.dependent_type(ty)
                {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(
                            c"a block pointer to no function type or in a template is not supported",
                        ),
                    ));
                }
                let p = crate::compat::cpp_try!(self.types_.block_pointer(ty));
                return Ok(crate::compat::cpp_try!(self.types_.qualified(p, cv)));
            }
            TokenKind::OP_AMP | TokenKind::OP_LAND => {
                if cv != 0 {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"cv-qualified reference"),
                    ));
                }
                if IsVoid(ty) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(c"reference to void"),
                        false,
                    ));
                    return Ok(ty);
                }
                return Ok(crate::compat::cpp_try!(
                    self.types_
                        .reference(ty, pointer.kind == TokenKind::OP_LAND)
                ));
            }
            _ => {}
        }
        self.member_ptr_operator(pointer, ty, scope, location, cv)
    }
    /// A declarator's first ptr-operator when its type is null: what the C++
    /// loop in `declarator` and `ptr_operator` do with a null `type`, which
    /// they read only at the places marked. Every return leaves the analysis
    /// failed, where the C++ `declarator` returns.
    #[cold]
    #[inline(never)]
    pub(super) fn null_ptr_operator(
        &self,
        pointer: &'a PtrOperator,
        direct_reference: bool,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let ty: Option<&'a Type> = None;
        if direct_reference
            && (pointer.kind == TokenKind::OP_AMP || pointer.kind == TokenKind::OP_LAND)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"reference to a reference in a declarator"),
                false,
            ));
            return Ok(());
        }
        if self.decltype_auto_placeholder_ref().is_none() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"decltype(auto) must be the entire declared type"),
            ));
        }
        if self.auto_placeholder_ref().is_none() && !self.auto_declarator_.get() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"auto with a declarator operator is not supported here"),
            ));
        }
        let cv = CvBits(pointer.cv.as_slice()) | if pointer.atomic { kAtomic } else { 0 };
        if cv & kRestrict != 0
            && (pointer.kind != TokenKind::OP_STAR || ty.must().kind == TypeKind::Function)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"restrict requires a pointer to an object type"),
            ));
        }
        match pointer.kind {
            // `checked_pointer` and the block pointer test read the type.
            TokenKind::OP_STAR | TokenKind::OP_XOR => {
                ty.must();
            }
            TokenKind::OP_AMP | TokenKind::OP_LAND => {
                if cv != 0 {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"cv-qualified reference"),
                    ));
                }
                // The void test reads the type.
                ty.must();
            }
            _ => {}
        }
        let owner = crate::compat::cpp_try!(self.lookup_name(
            pointer.class_name.get().must().get(),
            scope,
            LookupFilter::Prefix,
        ));
        if self.failed() {
            return Ok(());
        }
        let mut owner_type: Option<&'a Type> = None;
        if let Some(owner_binding) = owner.binding
            && (owner_binding.kind == BindingKind::Type
                || owner_binding.kind == BindingKind::TypeAlias)
        {
            owner_type = Some(
                crate::compat::cpp_try!(self.binding_type(owner_binding.as_ref(), location))
                    .must()
                    .unqualified_type(),
            );
        }
        let dependent = owner_type.is_some_and(|ot| ot.kind == TypeKind::TemplateParameter);
        if owner_type.is_none_or(|ot| ot.kind != TypeKind::Class && !dependent) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"pointer to member of a non-class"),
                false,
            ));
            return Ok(());
        }
        // The reference test of a class's member reads the type.
        ty.must();
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn member_ptr_operator(
        &self,
        pointer: &'a PtrOperator,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        cv: u8,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let owner = crate::compat::cpp_try!(self.lookup_name(
            pointer.class_name.get().must().get(),
            scope,
            LookupFilter::Prefix,
        ));
        if self.failed() {
            return Ok(ty);
        }
        let mut owner_type: Option<&'a Type> = None;
        if let Some(owner_binding) = owner.binding
            && (owner_binding.kind == BindingKind::Type
                || owner_binding.kind == BindingKind::TypeAlias)
        {
            owner_type = Some(
                crate::compat::cpp_try!(self.binding_type(owner_binding.as_ref(), location))
                    .must()
                    .unqualified_type(),
            );
        }
        let dependent = owner_type.is_some_and(|ot| ot.kind == TypeKind::TemplateParameter);
        let failure = if owner_type.is_none_or(|ot| ot.kind != TypeKind::Class && !dependent) {
            Some(c"pointer to member of a non-class")
        } else if ty.is_reference() {
            Some(c"pointer to member of reference type")
        } else if IsVoid(ty) {
            Some(c"pointer to member of type void")
        } else {
            None
        };
        if let Some(failure) = failure {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(failure),
                false,
            ));
            return Ok(ty);
        }
        let p = crate::compat::cpp_try!(self.types_.member_pointer(owner_type.must(), ty));
        Ok(crate::compat::cpp_try!(self.types_.qualified(p, cv)))
    }
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_trailing_return(
        &self,
        clause: &'a ParameterClause,
        trailing: &'a TypeId,
        ty: &mut Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        member: Option<&'a ClassEntity>,
        base: usize,
        count: u32,
        cv: u8,
    ) -> Result<bool, AnalyzerFailure> {
        if !ty.is_some_and(|t| {
            self.auto_placeholder_ref()
                .is_some_and(|auto_ty| ptr::eq(t, auto_ty))
        }) {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a trailing return type needs auto"),
            ));
        }
        let prototype_node = crate::compat::cpp_try!(self.prototype_scope(clause, &[], scope));
        for i in 0..count {
            let param_ty = self.parameter_scratch_.at(base + i as usize);
            crate::compat::cpp_try!(self.declare_parameter(prototype_node, clause, i, param_ty,));
        }
        let resolved = if let Some(member) = member
            && self.semantic()
        {
            let mut context = BodyContext::zeroed();
            let qualified = crate::compat::cpp_try!(
                self.types_.qualified(member.base.r#type.get().must(), cv,)
            );
            context.this_type = Some(crate::compat::cpp_try!(self.types_.pointer(qualified)));
            self.with_body_context(context, || {
                self.type_id_with_placeholder(trailing, prototype_node, true)
            })?
        } else {
            crate::compat::cpp_try!(self.type_id_with_placeholder(trailing, prototype_node, true,))
        };
        let Some(resolved) = resolved else {
            self.parameter_scratch_.truncate(base);
            return Ok(false);
        };
        *ty = Some(resolved);
        self.pending_prototype_.set(PendingPrototype {
            clause: Some(RefNode::from_ref(clause)),
            scope: Some(prototype_node),
        });
        Ok(true)
    }
    #[cold]
    #[inline(never)]
    pub(super) fn apply_suffix_exception_type(
        &self,
        suffix: &'a DeclaratorSuffix,
        scope: ArenaNode<'a, Scope>,
        base: usize,
        count: usize,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut exc_params = SmallList::<&'a Type, 8>::new();
        for i in base..base + count {
            crate::compat::cpp_try!(exc_params.push(self.parameter_scratch_.at(i)));
        }
        self.function_exception_type(suffix, scope, exc_params.as_slice())
    }
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_suffix_bound_packs(
        &self,
        return_ty: &'a Type,
        clause: &'a ParameterClause,
        base: usize,
        count: usize,
        cv: u8,
        reference: RefQualifier,
        exception: Option<&'a Type>,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let mut scratch = Vec::new();
        self.parameter_scratch_.swap(&mut scratch);
        let mut expanded = TypeList::new();
        let flat = Self::flattened_arguments(
            refs_as_opt_refs(&scratch[base..base + count]),
            &mut expanded,
        );
        self.parameter_scratch_.swap(&mut scratch);
        crate::compat::cpp_try!(flat);
        let params = all_some_refs(expanded.as_slice()).must();
        Ok(crate::compat::cpp_try!(
            self.types_.function_with_exception(
                return_ty,
                params,
                clause.ellipsis,
                cv,
                reference,
                exception,
            )
        ))
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn apply_trailing_function_suffix(
        &self,
        clause: Option<RefNode<'a, ParameterClause>>,
        trailing: RefNode<'a, TypeId>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let clause = clause.must().get();
        let mut ty = self.auto_placeholder_ref();
        let base = self.parameter_scratch_.len();
        let clause_params = clause.parameters.as_slice();
        let void_list = clause_params.len() == 1 && !clause.ellipsis && {
            let first = clause_params[0].get().must().get();
            first.default_argument.is_null() && DeclaratorId(first.declarator.get()).is_none()
        };
        let mut earlier: Option<ArenaNode<'a, Scope>> = None;
        let mut defaults: Option<ArenaNode<'a, Scope>> = None;
        let mut default_root: Option<ArenaNode<'a, Scope>> = None;
        let mut default_prefix = 0u32;
        let mut placed = false;
        for param_ref in clause_params {
            let parameter = param_ref.get().must().get();
            let index = (self.parameter_scratch_.len() - base) as u32;
            if earlier.is_none()
                && (index != 0 || self.c_source_.get())
                && NeedsParameterScope(parameter, self.c_source_.get())
            {
                let scope_node = crate::compat::cpp_try!(self.prototype_scope(clause, &[], scope));
                let scope_ref = scope_node.as_ref();
                Scope::set_dumped(scope_ref, false);
                Scope::set_guarded(scope_ref, true);
                Scope::set_c_definition_parameters(scope_ref, false);
                Scope::set_c_prototype_parameters(scope_ref, self.c_source_.get());
                for i in 0..index {
                    let t = self.parameter_scratch_.at(base + i as usize);
                    let object = crate::compat::cpp_try!(self.parameter_object_type(t));
                    crate::compat::cpp_try!(self.declare_parameter(scope_node, clause, i, object,));
                }
                earlier = Some(scope_node);
            } else if let Some(mut earlier_node) = earlier {
                if placed {
                    earlier_node = crate::compat::cpp_try!(self.new_scope_node(
                        ScopeKind::Function,
                        Some(earlier_node),
                        None,
                        None,
                        None,
                    ));
                    Scope::set_dumped(earlier_node.as_ref(), false);
                    Scope::set_guarded(earlier_node.as_ref(), true);
                    earlier = Some(earlier_node);
                }
                let t = self.parameter_scratch_.at(base + index as usize - 1);
                let object = crate::compat::cpp_try!(self.parameter_object_type(t));
                crate::compat::cpp_try!(self.declare_parameter(
                    earlier_node,
                    clause,
                    index - 1,
                    object,
                ));
            }
            let made = self.placeholders_made_.get();
            let id = if self.template_depth_.get() != 0 {
                DeclaratorId(parameter.declarator.get())
            } else {
                None
            };
            if let Some(id) = id {
                let last = id.get().last_component();
                if last.kind == NameComponentKind::Identifier {
                    crate::compat::cpp_try!(self.check_template_parameter_name(
                        Some(scope.as_ref()),
                        last.identifier(),
                        parameter.location,
                    ));
                }
            }
            let pt =
                self.parameter_type_with_runtime_bounds(parameter, earlier.unwrap_or(scope), None)?;
            if self.failed() {
                self.parameter_scratch_.truncate(base);
                return Ok(ty);
            }
            placed = self.placeholders_made_.get() != made;
            crate::compat::cpp_try!(self.parameter_scratch_.push(pt.must()));
            if let Some(initializer) = parameter.default_argument.get()
                && let Some(expr) = initializer.get().expression.get()
                && !matches!(expr.kind, ExprKind::Literal | ExprKind::KeywordLiteral)
            {
                let next_defaults = crate::compat::cpp_try!(self.new_scope_node(
                    ScopeKind::Function,
                    Some(defaults.unwrap_or(scope)),
                    None,
                    None,
                    None,
                ));
                let defaults_ref = next_defaults.as_ref();
                Scope::set_dumped(defaults_ref, false);
                Scope::set_guarded(defaults_ref, true);
                Scope::set_default_parameters(defaults_ref, true);
                defaults = Some(next_defaults);
                let root = *default_root.get_or_insert(next_defaults);
                while default_prefix <= index {
                    let param_ty = self.parameter_scratch_.at(base + default_prefix as usize);
                    let object = crate::compat::cpp_try!(self.parameter_object_type(param_ty));
                    crate::compat::cpp_try!(self.declare_parameter(
                        next_defaults,
                        clause,
                        default_prefix,
                        object,
                    ));
                    default_prefix += 1;
                }
                crate::compat::cpp_try!(self.names_.index_default_parameters(next_defaults, root));
                crate::compat::cpp_try!(self.default_argument_scope_index_.set(
                    expr.as_ptr().cast(),
                    self.default_argument_scopes_.len() as u32,
                ));
                crate::compat::cpp_try!(self.default_argument_scopes_.push(next_defaults));
            }
        }
        let mut count = (self.parameter_scratch_.len() - base) as u32;
        if void_list
            && self.template_depth_.get() != 0
            && self.dependent_type(self.parameter_scratch_.at(base))
        {
            clause.dependent_sole.set(true);
        }
        let void_ty = self.types_.fundamental(FundamentalType::Void);
        if void_list
            && !clause.dependent_sole.get()
            && ptr::eq(self.parameter_scratch_.at(base), void_ty)
        {
            count = 0;
        } else {
            for i in base..self.parameter_scratch_.len() {
                if ptr::eq(self.parameter_scratch_.at(i).unqualified_type(), void_ty) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(c"parameter of type void"),
                        false,
                    ));
                    self.parameter_scratch_.truncate(base);
                    return Ok(ty);
                }
            }
        }
        if !self.apply_trailing_return(
            clause,
            trailing.get(),
            &mut ty,
            scope,
            location,
            None,
            base,
            count,
            0,
        )? {
            return Ok(self.auto_placeholder_ref());
        }
        if !self.auto_declarator_.get()
            && self.holds_auto(ty)
            && !ty.is_some_and(|t| {
                self.decltype_auto_placeholder_ref()
                    .is_some_and(|p| ptr::eq(t, p))
            })
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"auto return type without a trailing return type"),
            ));
        }
        let return_ty = ty.must();
        if return_ty.kind == TypeKind::Function || return_ty.kind == TypeKind::Array {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"function returning a function or an array"),
                false,
            ));
            self.parameter_scratch_.truncate(base);
            return Ok(Some(return_ty));
        }
        let storage_half = self.types_.fundamental(FundamentalType::StorageHalf);
        if ptr::eq(return_ty.unqualified_type(), storage_half) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"function return type cannot be __fp16; use a pointer or reference"),
                false,
            ));
        }
        let mut bound_packs = false;
        for i in base..self.parameter_scratch_.len() {
            let param = self.parameter_scratch_.at(i);
            bound_packs = bound_packs || param.kind == TypeKind::Pack;
            if ptr::eq(param.unqualified_type(), storage_half) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(
                        c"function parameter cannot be __fp16; use a pointer or reference",
                    ),
                    false,
                ));
            }
        }
        let result = if bound_packs {
            crate::compat::cpp_try!(self.apply_suffix_bound_packs(
                return_ty,
                clause,
                base,
                count as usize,
                0,
                RefQualifier::None,
                None,
            ))
        } else {
            let mut scratch = Vec::new();
            self.parameter_scratch_.swap(&mut scratch);
            let res = self.types_.function_with_exception(
                return_ty,
                &scratch[base..base + count as usize],
                clause.ellipsis,
                0,
                RefQualifier::None,
                None,
            );
            self.parameter_scratch_.swap(&mut scratch);
            crate::compat::cpp_try!(res)
        };
        self.parameter_scratch_.truncate(base);
        Ok(Some(result))
    }
    #[cold]
    #[inline(never)]
    pub(super) fn apply_runtime_array_suffix(
        &self,
        suffix: &'a DeclaratorSuffix,
        elem: &'a Type,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        use_: DeclaratorUse,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if self.c_before_c99_.get() && !suffix.quiet_c_extensions {
            Self::require_c_extension(
                self,
                location,
                CEdition::C99,
                c"variable-length arrays require C99",
            )?;
        }
        if matches!(use_, DeclaratorUse::Declaration | DeclaratorUse::Parameter)
            && !matches!(scope.kind, ScopeKind::Block | ScopeKind::Function)
        {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"a variably modified type requires block or function prototype scope",
                ),
            ));
        }
        crate::compat::cpp_try!(self.checked_array(elem, 1, location, false));
        if Scope::c_prototype_parameters(scope.as_ref()) || use_ == DeclaratorUse::TypeQuery {
            return Ok(Some(self.types_.c_array_star(elem)?));
        }
        Ok(Some(crate::compat::cpp_try!(
            self.types_
                .array_with_runtime_bound(elem, 0, None, suffix.bound.get())
        )))
    }
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_suffix_parameter_scope(
        &self,
        clause: &'a ParameterClause,
        scope: ArenaNode<'a, Scope>,
        base: usize,
        index: u32,
        c_definition: bool,
        placed: bool,
        earlier: &mut Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        if let Some(mut earlier_node) = *earlier {
            if placed {
                earlier_node = crate::compat::cpp_try!(self.new_scope_node(
                    ScopeKind::Function,
                    Some(earlier_node),
                    None,
                    None,
                    None,
                ));
                Scope::set_dumped(earlier_node.as_ref(), false);
                Scope::set_guarded(earlier_node.as_ref(), true);
                *earlier = Some(earlier_node);
            }
            let t = self.parameter_scratch_.at(base + index as usize - 1);
            let object = crate::compat::cpp_try!(self.parameter_object_type(t));
            crate::compat::cpp_try!(self.declare_parameter(
                earlier_node,
                clause,
                index - 1,
                object,
            ));
        } else {
            let scope_node = crate::compat::cpp_try!(self.prototype_scope(clause, &[], scope));
            let scope_ref = scope_node.as_ref();
            Scope::set_dumped(scope_ref, false);
            Scope::set_guarded(scope_ref, true);
            Scope::set_c_definition_parameters(scope_ref, c_definition);
            Scope::set_c_prototype_parameters(scope_ref, self.c_source_.get() && !c_definition);
            for i in 0..index {
                let t = self.parameter_scratch_.at(base + i as usize);
                let object = crate::compat::cpp_try!(self.parameter_object_type(t));
                crate::compat::cpp_try!(self.declare_parameter(scope_node, clause, i, object,));
            }
            *earlier = Some(scope_node);
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_suffix_default_scope(
        &self,
        clause: &'a ParameterClause,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        base: usize,
        index: u32,
        defaults: &mut Option<ArenaNode<'a, Scope>>,
        default_root: &mut Option<ArenaNode<'a, Scope>>,
        default_prefix: &mut u32,
    ) -> Result<(), AnalyzerFailure> {
        let next_defaults = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Function,
            Some(defaults.unwrap_or(scope)),
            None,
            None,
            None,
        ));
        let defaults_ref = next_defaults.as_ref();
        Scope::set_dumped(defaults_ref, false);
        Scope::set_guarded(defaults_ref, true);
        Scope::set_default_parameters(defaults_ref, true);
        *defaults = Some(next_defaults);
        let root = *default_root.get_or_insert(next_defaults);
        while *default_prefix <= index {
            let param_ty = self.parameter_scratch_.at(base + *default_prefix as usize);
            let object = crate::compat::cpp_try!(self.parameter_object_type(param_ty));
            crate::compat::cpp_try!(self.declare_parameter(
                next_defaults,
                clause,
                *default_prefix,
                object,
            ));
            *default_prefix += 1;
        }
        crate::compat::cpp_try!(self.names_.index_default_parameters(next_defaults, root));
        crate::compat::cpp_try!(self.default_argument_scope_index_.set(
            expr.as_ptr().cast(),
            self.default_argument_scopes_.len() as u32,
        ));
        crate::compat::cpp_try!(self.default_argument_scopes_.push(next_defaults));
        Ok(())
    }
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_suffix_slow_finish(
        &self,
        suffix: &'a DeclaratorSuffix,
        clause: &'a ParameterClause,
        return_ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        base: usize,
        count: u32,
        cv: u8,
        reference: RefQualifier,
        is_placeholder_suffix: bool,
        has_cxx17_exc: bool,
        bound_packs: bool,
        fp16_count: usize,
        storage_half: *const Type,
        clause_params_empty: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        for _ in 0..fp16_count {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"function parameter cannot be __fp16; use a pointer or reference"),
                false,
            ));
        }
        let exception = if has_cxx17_exc {
            if is_placeholder_suffix {
                if Self::NonThrowingSpecification(Some(suffix)) {
                    let boolean = self.types_.fundamental_ref(FundamentalType::Bool).must();
                    Some(crate::compat::cpp_try!(self.types_.value(boolean, 1)))
                } else {
                    None
                }
            } else {
                crate::compat::cpp_try!(self.apply_suffix_exception_type(
                    suffix,
                    scope,
                    base,
                    count as usize,
                ))
            }
        } else {
            None
        };
        if clause.c_identifier_list {
            if clause.ellipsis {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"C identifier-list definition cannot be variadic"),
                ));
            }
            let declared = crate::compat::cpp_try!(self.parameter_scratch_.copy_range_to_arena(
                base,
                base + count as usize,
                self.arena_,
            ));
            crate::compat::cpp_try!(self.graph_.set_c_parameter_objects(clause, declared));
            let float_ty = self.types_.fundamental(FundamentalType::Float);
            let double_ty = self.types_.fundamental_ref(FundamentalType::Double).must();
            for i in base..base + count as usize {
                let declared = self.parameter_scratch_.at(i);
                let parameter = crate::compat::cpp_try!(self.types_.adjusted_parameter(declared));
                let promoted = if ptr::eq(parameter, float_ty) || ptr::eq(parameter, storage_half) {
                    double_ty
                } else {
                    self.promoted(parameter)
                };
                self.parameter_scratch_.set_at(i, promoted);
            }
        }
        let mut result = if bound_packs {
            crate::compat::cpp_try!(self.apply_suffix_bound_packs(
                return_ty,
                clause,
                base,
                count as usize,
                cv,
                reference,
                exception,
            ))
        } else {
            let mut scratch = Vec::new();
            self.parameter_scratch_.swap(&mut scratch);
            let params = scratch.get(base..base + count as usize).unwrap_or(&[]);
            let res = self.types_.function_with_exception(
                return_ty,
                params,
                clause.ellipsis,
                cv,
                reference,
                exception,
            );
            self.parameter_scratch_.swap(&mut scratch);
            crate::compat::cpp_try!(res)
        };
        if self.c_source_.get()
            && ((clause_params_empty && !clause.ellipsis) || clause.c_identifier_list)
        {
            result = crate::compat::cpp_try!(self.types_.c_unprototyped(result));
        }
        self.parameter_scratch_.truncate(base);
        Ok(Some(result))
    }
    #[inline(never)]
    pub(in super::super) fn apply_suffix(
        &self,
        suffix: &'a DeclaratorSuffix,
        mut ty: Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        member: Option<&'a ClassEntity>,
        use_: DeclaratorUse,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if suffix.kind == DeclaratorSuffixKind::Array {
            if suffix.array_star {
                let elem = ty.must();
                self.checked_array(elem, 1, location, false)?;
                return Ok(Some(self.types_.c_array_star(elem)?));
            }
            let mut runtime = false;
            let mut zero_length = false;
            let bound = if let Some(bound_expr) = suffix.bound.get() {
                crate::compat::cpp_try!(self.array_bound(
                    bound_expr,
                    scope,
                    Some(&mut runtime),
                    Some(&mut zero_length),
                ))
            } else {
                0
            };
            // The element type is read after the bound, as the C++ does: it
            // is null after a failed soft substitution, and the bound's own
            // error comes first.
            let elem = ty.must();
            if runtime {
                return self.apply_runtime_array_suffix(suffix, elem, scope, location, use_);
            }
            let array =
                crate::compat::cpp_try!(self.checked_array(elem, bound, location, zero_length));
            let Some(array) = array else {
                return Ok(Some(elem));
            };
            if bound == 0
                && !zero_length
                && let Some(bound_expr) = suffix.bound.get()
                && self.template_depth_.get() != 0
            {
                let owner = crate::compat::cpp_try!(self.dependent_decltype(bound_expr, scope));
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.array(elem, 0, owner)
                )));
            }
            return Ok(Some(array));
        }
        let clause = suffix.parameters.get().must().get();
        let c_definition = self.c_source_.get()
            && self
                .c_definition_suffix_
                .get()
                .is_some_and(|def| ptr::eq(def.as_ptr(), suffix));
        let is_placeholder_suffix = self
            .placeholder_suffix_
            .get()
            .is_some_and(|ph| ptr::eq(ph.as_ptr(), suffix));
        let base = self.parameter_scratch_.len();
        let clause_params = clause.parameters.as_slice();
        let void_list = !clause.ellipsis
            && matches!(
                clause_params,
                [only] if only.get().is_some_and(|first| {
                    let first = first.get();
                    first.default_argument.is_null()
                        && DeclaratorId(first.declarator.get()).is_none()
                })
            );
        let Some(count) = crate::compat::cpp_try!(self.collect_suffix_parameters(
            clause,
            clause_params,
            scope,
            location,
            base,
            (c_definition, void_list)
        )) else {
            return Ok(ty);
        };
        let mut cv = 0u8;
        let mut reference = RefQualifier::None;
        for q in suffix.qualifiers.as_slice() {
            match q.kind {
                FunctionQualifierKind::Cv => {
                    cv |= if q.token == TokenKind::KW_CONST {
                        kConst
                    } else {
                        kVolatile
                    };
                }
                FunctionQualifierKind::Ref => {
                    reference = if q.token == TokenKind::OP_AMP {
                        RefQualifier::LValue
                    } else {
                        RefQualifier::RValue
                    };
                }
                FunctionQualifierKind::TrailingReturn => {
                    let trailing = q.trailing.get().must().get();
                    if !self.apply_trailing_return(
                        clause, trailing, &mut ty, scope, location, member, base, count, cv,
                    )? {
                        return Ok(self.auto_placeholder_ref());
                    }
                }
                _ => {}
            }
        }
        if self.auto_declarator_.get() {
            if self.strict_cxx11_.get() && is_placeholder_suffix && self.holds_auto(ty) {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"a deduced function return type requires C++14"),
                ));
            }
        } else if self.holds_auto(ty)
            && !is_placeholder_suffix
            && !ty.is_some_and(|t| {
                self.decltype_auto_placeholder_ref()
                    .map_or(ptr::null(), ptr::from_ref)
                    == ptr::from_ref(t)
            })
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"auto return type without a trailing return type"),
            ));
        }
        let return_ty = ty.must();
        if return_ty.kind == TypeKind::Function || return_ty.kind == TypeKind::Array {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"function returning a function or an array"),
                false,
            ));
            self.parameter_scratch_.truncate(base);
            return Ok(Some(return_ty));
        }
        let storage_half = self.types_.fundamental(FundamentalType::StorageHalf);
        if ptr::eq(return_ty.unqualified_type(), storage_half) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"function return type cannot be __fp16; use a pointer or reference"),
                false,
            ));
        }
        let has_cxx17_exc = self.cxx17_.get() && Self::HasExceptionSpecification(Some(suffix));
        if count == 0 {
            if !has_cxx17_exc && !clause.c_identifier_list {
                let mut result = crate::compat::cpp_try!(self.types_.function_with_exception(
                    return_ty,
                    &[],
                    clause.ellipsis,
                    cv,
                    reference,
                    None,
                ));
                if self.c_source_.get() && clause_params.is_empty() && !clause.ellipsis {
                    result = crate::compat::cpp_try!(self.types_.c_unprototyped(result));
                }
                if void_list {
                    self.parameter_scratch_.truncate(base);
                }
                return Ok(Some(result));
            }
            return self.apply_suffix_slow_finish(
                suffix,
                clause,
                return_ty,
                scope,
                location,
                base,
                0,
                cv,
                reference,
                is_placeholder_suffix,
                has_cxx17_exc,
                false,
                0,
                storage_half,
                clause_params.is_empty(),
            );
        }
        let mut bound_packs = false;
        let mut fp16_count = 0usize;
        let mut scratch = Vec::new();
        self.parameter_scratch_.swap(&mut scratch);
        let params = scratch.get(base..base + count as usize).unwrap_or(&[]);
        for &param in params {
            bound_packs |= param.kind == TypeKind::Pack;
            if ptr::eq(param.unqualified_type(), storage_half) {
                fp16_count += 1;
            }
        }
        if !bound_packs && fp16_count == 0 && !has_cxx17_exc && !clause.c_identifier_list {
            let res = self.types_.function_with_exception(
                return_ty,
                params,
                clause.ellipsis,
                cv,
                reference,
                None,
            );
            if res.is_ok() {
                scratch.truncate(base);
            }
            self.parameter_scratch_.swap(&mut scratch);
            return Ok(Some(crate::compat::cpp_try!(res)));
        }
        self.parameter_scratch_.swap(&mut scratch);
        self.apply_suffix_slow_finish(
            suffix,
            clause,
            return_ty,
            scope,
            location,
            base,
            count,
            cv,
            reference,
            is_placeholder_suffix,
            has_cxx17_exc,
            bound_packs,
            fp16_count,
            storage_half,
            clause_params.is_empty(),
        )
    }

    fn collect_suffix_parameters(
        &self,
        clause: &'a ParameterClause,
        clause_params: &'a [crate::compat::node::OptRef<ParameterDeclaration>],
        scope: ArenaNode<'a, Scope>,
        location: u32,
        base: usize,
        (c_definition, void_list): (bool, bool),
    ) -> Result<Option<u32>, AnalyzerFailure> {
        let mut parameter_bounds: Option<ArenaNode<'a, RuntimeTypeEvaluation>> = None;
        let mut last_parameter_bound: Option<ArenaNode<'a, RuntimeTypeEvaluation>> = None;

        let mut earlier: Option<ArenaNode<'a, Scope>> = None;
        let mut defaults: Option<ArenaNode<'a, Scope>> = None;
        let mut default_root: Option<ArenaNode<'a, Scope>> = None;
        let mut default_prefix = 0u32;
        let mut placed = false;
        for param_ref in clause_params {
            let parameter = param_ref.get().must().get();
            let index = (self.parameter_scratch_.len() - base) as u32;
            if earlier.is_some()
                || ((index != 0 || self.c_source_.get())
                    && NeedsParameterScope(parameter, self.c_source_.get()))
            {
                crate::compat::cpp_try!(self.apply_suffix_parameter_scope(
                    clause,
                    scope,
                    base,
                    index,
                    c_definition,
                    placed,
                    &mut earlier,
                ));
            }
            let made = self.placeholders_made_.get();
            let id = if self.template_depth_.get() != 0 {
                DeclaratorId(parameter.declarator.get())
            } else {
                None
            };
            if let Some(id) = id {
                let last = id.get().last_component();
                if last.kind == NameComponentKind::Identifier {
                    crate::compat::cpp_try!(self.check_template_parameter_name(
                        Some(scope.as_ref()),
                        last.identifier(),
                        parameter.location,
                    ));
                }
            }
            let mut step_bounds: Option<ArenaNode<'a, RuntimeTypeEvaluation>> = None;
            let pt = self.parameter_type_with_runtime_bounds(
                parameter,
                earlier.unwrap_or(scope),
                if c_definition {
                    Some(&mut step_bounds)
                } else {
                    None
                },
            )?;
            if self.failed() {
                self.parameter_scratch_.truncate(base);
                return Ok(None);
            }
            placed = self.placeholders_made_.get() != made;
            crate::compat::cpp_try!(self.parameter_scratch_.push(pt.must()));
            if let Some(mut tail) = step_bounds {
                if let Some(prev) = last_parameter_bound {
                    prev.set_same_link(|e| &e.next, Some(tail));
                } else {
                    parameter_bounds = Some(tail);
                }
                while let Some(next) = tail.get_same_link(|e| &e.next) {
                    tail = next;
                }
                last_parameter_bound = Some(tail);
            }
            if let Some(initializer) = parameter.default_argument.get()
                && let Some(expr) = initializer.get().expression.get()
                && !matches!(expr.kind, ExprKind::Literal | ExprKind::KeywordLiteral)
            {
                crate::compat::cpp_try!(self.apply_suffix_default_scope(
                    clause,
                    expr,
                    scope,
                    base,
                    index,
                    &mut defaults,
                    &mut default_root,
                    &mut default_prefix,
                ));
            }
        }
        let mut count = (self.parameter_scratch_.len() - base) as u32;
        if count != 0 {
            let void_ty = self.types_.fundamental(FundamentalType::Void);
            let mut scratch = Vec::new();
            self.parameter_scratch_.swap(&mut scratch);
            if void_list {
                let first = scratch.get(base).copied().must();
                self.parameter_scratch_.swap(&mut scratch);
                if self.template_depth_.get() != 0 && self.dependent_type(first) {
                    clause.dependent_sole.set(true);
                }
                if !clause.dependent_sole.get() && ptr::eq(first, void_ty) {
                    count = 0;
                } else if ptr::eq(first.unqualified_type(), void_ty) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(c"parameter of type void"),
                        false,
                    ));
                    self.parameter_scratch_.truncate(base);
                    return Ok(None);
                }
            } else {
                let has_void = scratch.get(base..).is_some_and(|params| {
                    params
                        .iter()
                        .any(|&p| ptr::eq(p.unqualified_type(), void_ty))
                });
                self.parameter_scratch_.swap(&mut scratch);
                if has_void {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(c"parameter of type void"),
                        false,
                    ));
                    self.parameter_scratch_.truncate(base);
                    return Ok(None);
                }
            }
        }
        if c_definition && let Some(earlier) = earlier {
            if count != 0 {
                let last_ty = self.parameter_scratch_.at(base + count as usize - 1);
                let object = self.parameter_object_type(last_ty)?;
                self.declare_parameter(earlier, clause, count - 1, object)?;
            }
            self.graph_.set_c_parameter_scope(clause, earlier)?;
            if let Some(parameter_bounds) = parameter_bounds {
                self.graph_.set_runtime_bounds(
                    ptr::from_ref(earlier.as_ref()).cast(),
                    parameter_bounds.as_ref(),
                )?;
            }
        }

        Ok(Some(count))
    }

    pub(in super::super) fn parameter_type(
        &self,
        parameter: &'a ParameterDeclaration,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.parameter_type_with_runtime_bounds(parameter, scope, None)
    }
    pub(super) fn parameter_type_with_runtime_bounds(
        &self,
        parameter: &'a ParameterDeclaration,
        scope: ArenaNode<'a, Scope>,
        runtime_bounds: Option<&mut Option<ArenaNode<'a, RuntimeTypeEvaluation>>>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut specs = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            parameter.specifiers.view(),
            scope,
            &mut specs,
            false,
            false,
        ));
        if self.c_source_.get() {
            parameter.c_register_storage.set(specs.is_register);
        }
        if self.c_source_.get() && parameter.specifiers.empty() {
            specs.r#type = self.types_.fundamental_ref(FundamentalType::Int);
        }
        if self.c_source_.get()
            && (specs.is_static
                || specs.is_extern
                || specs.is_typedef
                || specs.is_thread_local
                || specs.is_inline
                || specs.c_auto_storage)
        {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"invalid storage or function specifier in a C parameter"),
            ));
        }
        if specs.is_constinit {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"__constinit in a parameter declaration"),
            ));
        }
        if specs.r#type.is_none() {
            Self::substitution_error(
                self,
                parameter.location,
                Message::new(c"parameter without a type"),
                false,
            )?;
            return Ok(None);
        }
        if specs.is_virtual {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"virtual in a parameter declaration"),
            ));
        }
        if specs.is_constexpr {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"constexpr in a parameter declaration"),
            ));
        }
        let info = crate::compat::cpp_try!(self.declarator(
            parameter.declarator.get().map(RefNode::get),
            specs.r#type,
            scope,
            parameter.location,
            if specs.mode_specifiers.is_empty() {
                None
            } else {
                Some(&specs)
            },
            DeclaratorUse::Parameter,
        ));
        if let Some(bounds) = runtime_bounds {
            *bounds = self.runtime_type_with_specifier(&specs, info.runtime_bounds)?;
        }
        if specs.r#type.is_some_and(|t| {
            self.auto_placeholder_ref().is_some_and(|p| ptr::eq(t, p))
                || self
                    .decltype_auto_placeholder_ref()
                    .is_some_and(|p| ptr::eq(t, p))
        }) && self.holds_auto(info.r#type)
        {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"parameter without a type"),
            ));
        }
        if let Some(name) = info.name
            && (name.qualified()
                || name.last_component().kind != NameComponentKind::Identifier
                || name.last_component().has_arguments)
        {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"a parameter declarator-id must be an unqualified identifier"),
            ));
        }
        if info.virt_suffix.is_some() {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"a virt-specifier in a parameter declaration"),
            ));
        }
        Ok(info.r#type)
    }
    pub(in super::super) fn type_id(
        &self,
        written: &'a TypeId,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.type_id_for_use(written, scope, false, None, DeclaratorUse::TypeId)
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn type_id_without_outer_array(
        &self,
        raw: &'a TypeId,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.declarator_flags_.set(TYPE_ID_SKIP_OUTER_ARRAY);
        self.type_id_for_use(raw, scope, false, None, DeclaratorUse::TypeId)
    }
    pub(in super::super) fn type_id_with_placeholder(
        &self,
        written: &'a TypeId,
        scope: ArenaNode<'a, Scope>,
        allow_placeholder: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.type_id_for_use(
            written,
            scope,
            allow_placeholder,
            None,
            DeclaratorUse::TypeId,
        )
    }
}
