use super::analyzer_h::{
    Analyzer, AnalyzerFailure, CAlignmentDeclaration, CFunctionConstraint, CVariableLinkage,
    TentativeDefinition,
};
use super::ast_types_h::Attribute;
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{C_REGISTER_STORAGE, VariableEntity};
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
impl<'a> Analyzer<'a> {
    pub(super) fn declarator_target(
        &self,
        _name: Option<&'a super::ast_names_h::Name>,
        qualifier: Option<ArenaNode<'a, super::semantic_graph_h::Scope>>,
        scope: ArenaNode<'a, super::semantic_graph_h::Scope>,
        location: u32,
    ) -> Result<ArenaNode<'a, super::semantic_graph_h::Scope>, AnalyzerFailure> {
        let where_node = self.declaration_scope_node(scope);
        let where_ = where_node.as_ref();
        if where_.kind != super::semantic_graph_h::ScopeKind::Namespace {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"qualified name in a declaration outside namespace scope",
                ),
            ));
        }
        if !Self::encloses(Some(where_), qualifier.map(ArenaNode::as_ref)) {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"qualified definition in a scope that does not enclose the member",
                ),
            ));
        }
        Ok(qualifier.must())
    }

    #[inline(never)]
    pub(super) fn request_alignment(
        &self,
        variable: &'a VariableEntity,
        alignment: u64,
        specifier: Option<&'a Attribute>,
    ) -> Result<(), AnalyzerFailure> {
        if let Some(specifier) = specifier
            && alignment != 0
            && self.template_depth_.get() == 0
            && let Some(var_ty) = variable.base.r#type.get()
            && !var_ty.is_reference()
        {
            let mut size = 0;
            let mut natural = 0;
            let ty = if self.c_source_.get() {
                Self::alignment_element_ref(var_ty, false).must()
            } else {
                var_ty
            };
            if crate::compat::cpp_try!(self.object_layout(ty, &mut size, &mut natural)) {
                if self.c_source_.get() {
                    let alias = self.aligned_variables_.find(ptr::from_ref(variable).cast());
                    if alias != PointerMap::kMissing {
                        natural = u64::from(alias);
                    }
                }
                if alignment < natural {
                    return Err(Self::error(
                        self,
                        specifier.location,
                        super::analyzer_h::Message::new(
                            c"an alignment-specifier weaker than the alignment of the entity's type",
                        ),
                    ));
                }
            }
        }
        if alignment > u64::from(variable.alignment_request.get()) {
            variable.alignment_request.set(alignment as u32);
        }
        Ok(())
    }

    fn check_c_alignment(
        &self,
        variable: &'a VariableEntity,
        ty: &'a Type,
        alignment: Option<&AlignmentRequest<'a>>,
        explicit_definition: bool,
        alias_alignment: u32,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let standard = alignment.map_or(0, |request| request.standard);
        if standard == 0 && !explicit_definition {
            return Ok(());
        }
        let key = ptr::from_ref(variable).cast();
        let mut index = self.c_alignment_index_.find(key);
        if index == PointerMap::kMissing {
            if standard == 0 && alignment.is_none() && alias_alignment == 0 {
                return Ok(());
            }
            index = self.c_alignment_declarations_.len() as u32;
            self.c_alignment_index_.set(key, index)?;
            self.c_alignment_declarations_
                .push(CAlignmentDeclaration::default())?;
        }
        let is_defined = variable.defined.get() && !variable.c_tentative().get();
        let conflicting = self
            .c_alignment_declarations_
            .update_at(index as usize, |previous| {
                let mut conflicting = 0;
                if explicit_definition {
                    previous.definition = if standard != 0 {
                        u64::from(standard)
                    } else {
                        u64::from(alias_alignment).max(alignment.map_or(0, |request| request.bytes))
                    };
                    conflicting = if u64::from(previous.strongest) == previous.definition {
                        previous.second
                    } else {
                        previous.strongest
                    };
                } else if is_defined {
                    if u64::from(standard) != previous.definition {
                        conflicting = standard;
                    }
                } else if standard > previous.strongest {
                    previous.second = previous.strongest;
                    previous.strongest = standard;
                } else if standard < previous.strongest {
                    previous.second = previous.second.max(standard);
                }
                conflicting
            });
        if conflicting == 0 {
            return Ok(());
        }
        let mut size = 0;
        let mut natural = 0;
        if !self.object_layout(
            Self::alignment_element_ref(ty, false).must(),
            &mut size,
            &mut natural,
        )? || u64::from(conflicting) <= natural
        {
            return Ok(());
        }
        let message = c"an alignment specifier disagrees with the object's explicit definition";
        if let Some(positions) = self.positions_.get()
            && positions.allow_gnu_c_extension(location, message)?
        {
            return Ok(());
        }
        Err(Self::error(
            self,
            location,
            super::analyzer_h::Message::new(message),
        ))
    }
}

struct AlignmentRequest<'a> {
    bytes: u64,
    specifier: Option<RefNode<'a, Attribute>>,
    standard: u32,
}

impl<'a> Analyzer<'a> {
    pub(super) fn holds_auto(&self, ty: Option<&'a super::semantic_types_h::Type>) -> bool {
        let Some(mut ty) = ty else {
            return false;
        };
        while ty.is_reference()
            || ty.unqualified_type().kind == super::semantic_types_h::TypeKind::Pointer
            || ty.unqualified_type().kind == super::semantic_types_h::TypeKind::MemberPointer
            || ty.kind == super::semantic_types_h::TypeKind::Function
            || ty.kind == super::semantic_types_h::TypeKind::Array
        {
            ty = ty.unqualified_type().element_type().must();
        }
        ty.unqualified.ptr() == self.auto_placeholder()
            || ty.unqualified.ptr() == self.decltype_auto_placeholder()
    }

    #[inline(never)]
    pub(super) fn declared_name(
        &self,
        name: &'a super::ast_names_h::Name,
        target: &'a super::semantic_graph_h::Scope,
    ) -> Result<super::declaration_records_h::DeclaredName<'a>, AnalyzerFailure> {
        use super::ast_names_h::NameComponentKind;
        use super::semantic_graph_h::ScopeKind;
        use crate::compat::byte_string::{BorrowedCStr, ByteString};
        let last = name.last_component();
        let mut result = super::declaration_records_h::DeclaredName {
            key: None,
            label: None,
            kind: last.kind,
        };
        if last.has_arguments {
            if last.kind != NameComponentKind::Destructor || target.kind != ScopeKind::Class {
                return Err(Self::error(
                    self,
                    name.location,
                    super::analyzer_h::Message::new(c"template-ids are not supported here"),
                ));
            }
            let identifier = last.identifier();
            let target_entity = target.entity.get().must();
            if identifier.map_or(ptr::null(), ptr::from_ref) != target_entity.name.get() {
                return Err(Self::error(
                    self,
                    last.location,
                    super::analyzer_h::Message::new(
                        c"destructor must use the enclosing class name",
                    ),
                ));
            }
            let identifier = identifier.must();
            let found = crate::compat::cpp_try!(self.names_.qualified(
                target,
                identifier,
                LookupFilter::Elaborated,
            ));
            let named = if let Some(binding) = found.binding {
                let target_class = target.entity.get_as::<ClassEntity>().must();
                let target_node = self.arena_.own_graph(target_class.scope.handle().must());
                debug_assert!(ptr::eq(target_node.as_ref(), target));
                crate::compat::cpp_try!(self.template_id_binding(binding, last, target_node))
            } else {
                None
            };
            if named.is_none()
                || crate::compat::cpp_try!(self.binding_type(named.must().as_ref(), last.location,))
                    .must()
                    .unqualified
                    .ptr()
                    != target_entity.r#type.get().must().unqualified.ptr()
            {
                return Err(Self::error(
                    self,
                    last.location,
                    super::analyzer_h::Message::new(
                        c"destructor template-id does not name the enclosing class",
                    ),
                ));
            }
        }
        match last.kind {
            NameComponentKind::Identifier => {
                let ident = last.identifier();
                result.key = ident;
                if target.kind == ScopeKind::Class
                    && target.entity.get().must().name.get()
                        == ident.map_or(ptr::null(), ptr::from_ref)
                {
                    result.key = self.constructor_key_.get();
                    result.label = Some(BorrowedCStr::new(ident.must().spelling_cstr()));
                }
                return Ok(result);
            }
            NameComponentKind::Decltype => {
                return Err(Self::error(
                    self,
                    name.location,
                    super::analyzer_h::Message::new(
                        c"a decltype-specifier does not name a declaration",
                    ),
                ));
            }
            _ => {}
        }
        let mut label = crate::compat::cpp_try!(super::ast_render_cpp::RenderNameParts(
            false,
            false,
            false,
            std::slice::from_ref(last),
        ));
        if last.kind == NameComponentKind::Conversion {
            let mut end = 0;
            let chars = label.as_mut_bytes();
            for i in 0..chars.len() {
                if chars[i] != b' ' {
                    chars[end] = chars[i];
                    end += 1;
                }
            }
            label.erase_suffix(end);
        }
        result.label = Some(crate::compat::cpp_try!(
            self.copy_label_bytes(label.as_bytes())
        ));
        match last.kind {
            NameComponentKind::Destructor => result.key = self.destructor_key_.get(),
            NameComponentKind::Conversion => result.key = self.conversion_key_.get(),
            NameComponentKind::Operator => {
                let mut key = crate::compat::cpp_try!(ByteString::from_bytes(b"operator"));
                crate::compat::cpp_try!(
                    key.append(super::token_kind_cpp::TokenKindSpelling(last.op).to_bytes())
                );
                crate::compat::cpp_try!(key.append(if last.array_form { b"[]" } else { b"" }));
                result.key = Some(crate::compat::cpp_try!(
                    self.special_key_ref(key.as_c_str())
                ));
            }
            _ => {
                let mut key = crate::compat::cpp_try!(ByteString::from_bytes(
                    &super::function_records_h::kLiteralOperatorPrefix[..11],
                ));
                crate::compat::cpp_try!(
                    key.append(last.identifier().must().spelling_cstr().to_bytes(),)
                );
                result.key = Some(crate::compat::cpp_try!(
                    self.special_key_ref(key.as_c_str())
                ));
            }
        }
        Ok(result)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn reserved_wrapper(
        &self,
        body: &'a super::ast_declarations_h::FunctionBody,
        parent: ArenaNode<'a, super::semantic_graph_h::Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(reserved_call) = body.reserved_call.get() else {
            return Ok(false);
        };
        Ok(self.semantic()
            && !crate::compat::cpp_try!(self.unqualified(
                parent,
                reserved_call,
                super::lookup_h::LookupFilter::Ordinary,
            ))
            .found())
    }
    pub(super) fn wrapper_body(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        ty: Option<&'a Type>,
        (parameters, body): (
            Option<RefNode<'a, super::ast_types_h::ParameterClause>>,
            RefNode<'a, super::ast_declarations_h::FunctionBody>,
        ),
        print: Option<ArenaNode<'a, Scope>>,
        parent: Option<ArenaNode<'a, Scope>>,
        reserved: bool,
    ) -> Result<(), AnalyzerFailure> {
        let saved = self.deferring_reserved_.get();
        self.deferring_reserved_.set(if reserved { 1 } else { 0 });
        crate::compat::cpp_try!(self.function_body(
            function,
            ty.must(),
            parameters,
            body,
            print,
            parent,
        ));
        self.deferring_reserved_.set(saved);
        if self.deferred_reserved_call() {
            return Err(AnalyzerFailure::Internal(crate::compat::cpp_try!(
                super::internal_error_h::InternalError::from_cstr(
                    c"a deferred reserved builtin call outside every full-expression",
                    self.failure_.get().location,
                )
            )));
        }
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn signature_of(
        &self,
        function: &'a super::semantic_types_h::Type,
    ) -> Result<&'a super::semantic_types_h::Type, AnalyzerFailure> {
        let canonical = crate::compat::cpp_try!(self.declared_type(function));
        let void = self
            .types_
            .fundamental_ref(super::fundamental_type_h::FundamentalType::Void)
            .must();
        Ok(crate::compat::cpp_try!(self.types_.function(
            void,
            canonical.param_list(),
            canonical.variadic,
            canonical.function_cv,
            canonical.r#ref,
        )))
    }
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn check_type_name_conflict(
        &self,
        target: &'a super::semantic_graph_h::Scope,
        name: &'a super::identifier_table_h::Identifier,
        entity: Option<GraphRef<'a, super::entity_records_h::Entity>>,
        location: u32,
    ) -> Result<(), super::analyzer_h::AnalyzerFailure> {
        if self.c_source_.get() {
            return Ok(());
        }
        let entry = self.names_.find(target, name);
        let Some(ty) = entry
            .and_then(|entry| entry.r#type)
            .filter(|ty| !crate::semantic_graph_h::Binding::invisible(ty))
        else {
            return Ok(());
        };
        let entity_ptr = entity.map_or(ptr::null(), |e| e.as_ptr().cast_const());
        if ty.entity.ptr().cast_const() == entity_ptr {
            return Ok(());
        }
        if ty.kind == super::semantic_graph_h::BindingKind::TypeAlias
            && let Some(entity) = entity
            && ty.r#type.get().must().unqualified.ptr() == entity.r#type.ptr()
        {
            return Ok(());
        }
        Err(Self::error(
            self,
            location,
            super::analyzer_h::Message::new(c"type name conflicts with an earlier declaration"),
        ))
    }
    #[inline(never)]
    pub(super) fn complete_array_from_initializer(
        &self,
        ty: &'a super::semantic_types_h::Type,
        initializer: Option<&super::ast_types_h::Initializer>,
        typed: bool,
    ) -> Result<&'a super::semantic_types_h::Type, super::analyzer_h::AnalyzerFailure> {
        use super::ast_expressions_h::{BracedInitList, ExprKind, LiteralExpr, ParenExpr};
        use super::ast_types_h::InitializerKind;
        use super::semantic_types_h::TypeKind;
        use super::string_literals_h::AnalyzeLiteralExprString;
        let Some(initializer) = initializer else {
            return Ok(ty);
        };
        if ty.kind != TypeKind::Array
            || ty.has_array_bound()
            || !ty.owner.is_null()
            || ty.runtime_array()
        {
            return Ok(ty);
        }
        let mut expr = if initializer.kind == InitializerKind::Parenthesized {
            if initializer.arguments.len() != 1 {
                return Ok(ty);
            }
            initializer
                .arguments
                .get(0)
                .and_then(|arg| arg.get())
                .must()
        } else if initializer.kind == InitializerKind::Assign
            || initializer.kind == InitializerKind::Braced
        {
            initializer.expression.get().must()
        } else {
            return Ok(ty);
        };
        while let Some(paren) = expr.downcast::<ParenExpr>() {
            expr = paren.get().inner.get();
        }
        if initializer.kind == InitializerKind::Parenthesized && expr.kind != ExprKind::Literal {
            return Ok(ty);
        }
        let mut bound = 0u64;
        if let Some(list) = expr.downcast::<BracedInitList>() {
            if self.c_source_.get() && self.hosted_.get() && list.elements.is_empty() {
                let message =
                    c"deducing a zero-length array from an empty initializer is a GNU C extension";
                let location = list.base_.location;
                if !self.c_explicit_extension_.get()
                    && let Some(positions) = self.positions_.get()
                    && !positions.allow_gnu_c_extension(location, message)?
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(message),
                    ));
                }
                return Ok(self.types_.array_with_bound(
                    ty.element_type().must(),
                    0,
                    None,
                    None,
                    true,
                )?);
            }
            bound = if typed { 0 } else { list.elements.len() as u64 };
            let mut single = if list.elements.len() == 1 {
                list.get().elements.get(0).and_then(|elem| elem.get())
            } else {
                None
            };
            while let Some(paren) = single.and_then(|s| s.downcast::<ParenExpr>()) {
                single = Some(paren.get().inner.get());
            }
            if let Some(literal) = single.and_then(|s| s.downcast::<LiteralExpr>())
                && super::integral_arithmetic_h::IsIntegralType(ty.element_type().must())
                && ty.element_type().must().unqualified_type().fundamental
                    != super::fundamental_type_h::FundamentalType::Bool
                && let Some(string) =
                    crate::compat::cpp_try!(AnalyzeLiteralExprString(literal, self.cxx20_.get()))
                && string.suffix.is_empty()
            {
                bound = string.units;
            }
        } else if let Some(literal) = expr.downcast::<LiteralExpr>()
            && let Some(string) =
                crate::compat::cpp_try!(AnalyzeLiteralExprString(literal, self.cxx20_.get()))
            && string.suffix.is_empty()
        {
            bound = string.units;
        }
        if bound == 0 {
            return Ok(ty);
        }
        Ok(crate::compat::cpp_try!(self.types_.array(
            ty.element_type().must(),
            bound,
            None,
        )))
    }
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn function_node(
        &self,
        function: &'a FunctionEntity,
    ) -> ArenaNode<'a, FunctionEntity> {
        if let Some(primary) = function.primary.get()
            && let Some(templ) = function.templ.get()
        {
            let key = super::analyzer_keys_h::SpecializationKey {
                primary: ptr::from_ref(&primary.base),
                arguments: crate::compat::arena_h::KeySlice::from_ref_slice(templ.argument_list()),
            };
            if let Some(found) = self.specializations_.find_by(&key) {
                return found.cast::<FunctionEntity>();
            }
        }
        if let Some(owner) = function.base.owner.get() {
            if let Some(name) = function.base.name.borrow() {
                if let Some(entry) = self.names_.find(owner, name) {
                    let mut list = entry.functions;
                    while let Some(node) = list {
                        if let Some(binding) = node.get_same_link(|n| &n.binding)
                            && let Some(entity) = binding.get_same_link(|b| &b.entity)
                            && ptr::eq(entity.as_ref(), &function.base)
                        {
                            return entity.cast::<FunctionEntity>();
                        }
                        list = node.get_same_link(|n| &n.next);
                    }
                }
                let shape = if function.templated.get() {
                    function
                        .templ
                        .get()
                        .and_then(|t| t.head.get())
                        .map_or(ptr::null(), |h| h.shape.ptr())
                } else {
                    ptr::null()
                };
                if let Some(node) =
                    self.names_
                        .overload(owner, name, function.signature.ptr(), shape)
                    && let Some(binding) = node.get_same_link(|n| &n.binding)
                    && let Some(entity) = binding.get_same_link(|b| &b.entity)
                    && ptr::eq(entity.as_ref(), &function.base)
                {
                    return entity.cast::<FunctionEntity>();
                }
            }
            if let Some(scope) = function.scope.get()
                && let Some(entity) = scope.entity.handle()
                && ptr::eq(entity.get(), &function.base)
            {
                return self.arena_.own_graph(entity.cast::<FunctionEntity>());
            }
            let mut binding = owner.bindings.get();
            while let Some(b) = binding {
                if let Some(entity) = b.entity.handle()
                    && ptr::eq(entity.get(), &function.base)
                {
                    return self.arena_.own_graph(entity.cast::<FunctionEntity>());
                }
                binding = b.next.get();
            }
        }
        if let Some(name) = function.base.name.borrow() {
            let mut bef = function.befriending.get();
            while let Some(edge) = bef {
                if let Some(cls) = edge.entity.get()
                    && let Some(cls_scope) = cls.scope.get()
                {
                    let mut list = self.names_.friends(cls_scope, name);
                    while let Some(node) = list {
                        if let Some(binding) = node.get_same_link(|n| &n.binding)
                            && let Some(entity) = binding.get_same_link(|b| &b.entity)
                            && ptr::eq(entity.as_ref(), &function.base)
                        {
                            return entity.cast::<FunctionEntity>();
                        }
                        list = node.get_same_link(|n| &n.next);
                    }
                }
                bef = edge.next.get();
            }
        }
        if let Some(demand) = function.demand_node.get()
            && demand.function.get().is_some_and(|f| ptr::eq(f, function))
        {
            // The demand edge links `function` by reference; re-derive the
            // handle from the arena slab that holds it.
            return self.arena_.own_graph(self.arena_.graph_of(function));
        }
        unreachable!("declared function entity must be reachable as an arena node")
    }

    #[inline(never)]
    pub(super) fn default_definition(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        first: bool,
        location: u32,
    ) -> Result<(), super::analyzer_h::AnalyzerFailure> {
        use super::function_records_h::CopyKind;
        let function_ref = function.as_ref();
        if self.cxx20_.get()
            && function_ref.is_operator.get()
            && super::token_kind_h::IsComparisonOperatorToken(function_ref.operator_token.get())
        {
            crate::compat::cpp_try!(self.default_comparison(function, first, location));
            return Ok(());
        }
        let entity = if function_ref.member.get()
            && let Some(owner) = function_ref.base.owner.get()
            && owner.kind == ScopeKind::Class
        {
            owner.entity.get_as::<ClassEntity>()
        } else {
            None
        };
        let ty = function_ref.base.r#type.get().must().canonical_type();
        let mut special = false;
        if let Some(cls) = entity {
            if function_ref.constructor.get() {
                special = true;
                let mut i = 0;
                while special && i < ty.param_count() {
                    special = function_ref
                        .default_arguments_slice()
                        .is_some_and(|defaults| !defaults[i as usize].is_null());
                    i += 1;
                }
                special = special || self.copy_kind(function_ref, cls) != CopyKind::None;
            } else if function_ref.destructor.get() {
                special = true;
            } else if function_ref.base.name.get()
                == self.assign_key_.get().map_or(ptr::null(), ptr::from_ref)
            {
                let kind = self.copy_kind(function_ref, cls);
                special = kind != CopyKind::None
                    && ty.param_list()[0].is_reference()
                    && ty.element_type().must().kind == TypeKind::LValueReference
                    && ty.element_type().must().element.ptr() == cls.base.r#type.ptr();
            }
        }
        if !special || ty.variadic {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(c"only special member functions can be defaulted"),
            ));
        }
        let mut i = 0;
        if let Some(defaults) = function_ref.default_arguments_slice() {
            while i < ty.param_count() {
                if !defaults[i as usize].is_null() {
                    return Err(Self::error(
                        self,
                        location,
                        super::analyzer_h::Message::new(
                            c"an explicitly defaulted function has a default argument",
                        ),
                    ));
                }
                i += 1;
            }
        }
        function_ref.defined.set(true);
        function_ref.synthesized.set(true);
        function_ref
            .defaulted
            .set(function_ref.defaulted.get() || first);
        if first {
            function_ref.is_inline.set(true);
            function_ref.inline_member.set(true);
        }
        if first
            && function_ref.is_constexpr.get()
            && entity.is_some()
            && self.semantic()
            && self.template_depth_.get() == 0
            && !Self::instance_class(function_ref.base.owner.get())
        {
            crate::compat::cpp_try!(self.defaulted_constexprs_.push(
                super::analyzer_h::DefaultedConstexpr {
                    function: function_ref,
                    location,
                },
            ));
        }
        if first || !self.semantic() || self.template_depth_.get() != 0 {
            return Ok(());
        }
        if function_ref.copy_kind.get() != CopyKind::None {
            crate::compat::cpp_try!(self.defaulted_copy_facts(
                function,
                entity.must(),
                function_ref.copy_kind.get(),
            ));
        } else if function_ref.constructor.get() && function_ref.inits.is_null() {
            crate::compat::cpp_try!(
                self.implicit_default_facts(entity.must(), function.as_in_arena())
            );
        } else if function_ref.destructor.get() {
            function_ref.deleted.set(
                function_ref.deleted.get()
                    || crate::compat::cpp_try!(self.destructor_deleted(entity.must())),
            );
        }
        if function_ref.deleted.get() {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"an explicitly defaulted function is defined as deleted",
                ),
            ));
        }
        function_ref.trivial.set(false);
        crate::compat::cpp_try!(self.check_defaulted_constexpr(function_ref, location));
        crate::compat::cpp_try!(self.virtual_definition(function_ref, location));
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn define_function(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        ty: Option<&'a Type>,
        parameters: Option<RefNode<'a, super::ast_types_h::ParameterClause>>,
        body: Option<RefNode<'a, super::ast_declarations_h::FunctionBody>>,
        print: Option<ArenaNode<'a, Scope>>,
        parent: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        let function_ref = function.as_ref();
        let body_node = body.must();
        if function_ref.naked().get() {
            self.check_naked_definition(function_ref, body_node.get())?;
        }
        function.set_identity_link(|f| &f.body, body.map(RefNode::get));
        function_ref.definition_ordinal.set(self.definition_point());
        if function_ref.is_constexpr.get() {
            function_ref.inline_member.set(true);
        }
        let member_scope = self.member_scope_.get();
        if self.class_depth_.get() != 0
            && !(function_ref.defaulted.get()
                && function_ref.is_operator.get()
                && super::token_kind_h::IsComparisonOperatorToken(
                    function_ref.operator_token.get(),
                ))
            && !function_ref.templated.get()
            && (Self::instance_class(member_scope)
                || (!self.class_instantiations_.is_empty()
                    && Self::SpecializedWithinInstance(member_scope)))
        {
            function_ref.inline_member.set(true);
            function_ref.is_inline.set(true);
            function_ref.instantiated.set(true);
            return Ok(());
        }
        if self.class_depth_.get() != 0 {
            function_ref.inline_member.set(true);
            function_ref.is_inline.set(true);
            if self.unnamed_class_depth_.get() != 0 {
                self.graph_.unnamed_member_definitions.set(true);
            }
            if function_ref.is_constexpr.get() {
                crate::compat::cpp_try!(
                    self.deferred_constexpr_
                        .set(function.as_ptr().cast(), self.deferred_.len() as u32)
                );
            }
            crate::compat::cpp_try!(self.deferred_.push(
                super::declaration_records_h::DeferredBody {
                    function: Some(function),
                    r#type: ty,
                    parameters,
                    body,
                    print,
                    parent,
                    member: None,
                    constant: None,
                },
            ));
            return Ok(());
        }
        if function_ref.is_inline.get()
            && !function_ref.templated.get()
            && self.template_depth_.get() == 0
            && crate::compat::cpp_try!(self.reserved_wrapper(body_node.get(), parent.must()))
        {
            function_ref.unanalyzed_body().set(true);
            crate::compat::cpp_try!(self.wrapper_body(
                function,
                ty,
                (parameters, body_node),
                print,
                parent,
                true,
            ));
            return Ok(());
        }
        crate::compat::cpp_try!(self.function_body(
            function,
            ty.must(),
            parameters,
            body_node,
            print,
            parent,
        ));
        Ok(())
    }
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn add_data_member(
        &self,
        entity: ArenaNode<'a, super::entity_records_h::ClassEntity>,
        variable: ArenaNode<'a, super::entity_records_h::Entity>,
        width: u64,
        bit_field: bool,
        location: u32,
        quiet_c_extensions: bool,
    ) -> Result<(), super::analyzer_h::AnalyzerFailure> {
        use super::entity_records_h::{DataMember, EntityKind, VariableEntity};
        use super::semantic_types_h::Access;
        use super::token_kind_h::TokenKind;
        use crate::compat::arena_link::Link;
        use std::cell::Cell;
        if self.c_source_.get() {
            crate::compat::cpp_try!(self.check_c_record_member(
                entity,
                variable.as_graph_ref(),
                location,
                quiet_c_extensions,
            ));
        }
        let access = if self.current_access_.get() == TokenKind::KW_PRIVATE {
            Access::Private
        } else if self.current_access_.get() == TokenKind::KW_PROTECTED {
            Access::Protected
        } else {
            Access::Public
        };
        let entity_ref = entity.as_ref();
        let ordinal = entity_ref.member_count.get();
        let member = crate::compat::cpp_try!(self.arena_.alloc_node(DataMember {
            variable: Link::null(),
            width: Cell::new(width),
            bit_field: Cell::new(bit_field),
            access: Cell::new(access),
            overlapping: Cell::new(false),
            packed: Cell::new(false),
            offset: Cell::new(0),
            ordinal: Cell::new(ordinal),
            c_alignment: Cell::new(0),
            next: Link::null(),
            unit_offset: Cell::new(0),
            unit_bytes: Cell::new(0),
            unit_split: Cell::new(0),
            unit_shared: Cell::new(false),
        }));
        member.set_link_graph(|m| &m.variable, Some(variable.as_graph_ref()));
        entity_ref.member_count.set(ordinal.wrapping_add(1));
        if variable.kind() == EntityKind::Variable {
            variable
                .cast::<VariableEntity>()
                .set_link(|v| &v.data_member, Some(member));
        }
        if let Some(last) = entity.get_same_link(|e| &e.last_member) {
            last.set_link(|m| &m.next, Some(member));
        } else {
            entity.set_link(|e| &e.members, Some(member));
        }
        entity.set_same_link(|e| &e.last_member, Some(member));
        Ok(())
    }
}

use super::ast_names_h::{Name, NameComponentKind};
use super::ast_types_h::{Initializer, InitializerKind};
use super::declaration_records_h::{DeclaratorInfo, DeclaredName, Specifiers};
use super::entity_records_h::{ClassEntity, ConstantState, Entity, EntityKind, NamespaceEntity};
use super::integral_arithmetic_h::IsIntegralType;
use super::lookup_h::LookupFilter;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::template_records_h::IsClassTemplate;
use crate::compat::byte_string::BorrowedCStr;
use std::ptr;

// C linkage borrows the original analyzer's published graph. The private
// invariant brand prevents even two live analyzers' links from being mixed.
type CLinkageBrand<'id> = std::marker::PhantomData<fn(&'id ()) -> &'id ()>;

pub(super) struct CLinkageNode<'id, 'a, T>(ArenaNode<'a, T>, CLinkageBrand<'id>);

impl<T> Copy for CLinkageNode<'_, '_, T> {}
impl<T> Clone for CLinkageNode<'_, '_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'id, 'a, T: 'a> CLinkageNode<'id, 'a, T> {
    pub(super) fn get(self) -> &'a T {
        self.0.as_ref()
    }

    pub(super) fn identity(self) -> *mut T {
        self.0.as_ptr()
    }

    fn same_link<U: 'a>(
        self,
        field: impl FnOnce(&T) -> &crate::compat::arena_link::SameArenaLink<U>,
    ) -> Option<CLinkageNode<'id, 'a, U>> {
        self.0
            .get_same_link(field)
            .map(|record| CLinkageNode(record, self.1))
    }
}

pub(super) struct CLinkageType<'id, 'a>(&'a Type, CLinkageBrand<'id>);

impl Copy for CLinkageType<'_, '_> {}
impl Clone for CLinkageType<'_, '_> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'id, 'a> CLinkageType<'id, 'a> {
    pub(super) fn get(self) -> &'a Type {
        self.0
    }
}

use super::semantic_graph_h::FunctionList;

pub(super) struct CBlockDeclaration<'id, 'call, 'a> {
    pub(super) function: CLinkageNode<'id, 'a, FunctionEntity>,
    pub(super) location: u32,
    specifiers: &'call Specifiers<'a>,
    info: &'call DeclaratorInfo<'a>,
    name: &'call DeclaredName<'a>,
    scope: ArenaNode<'a, Scope>,
    block: ArenaNode<'a, Scope>,
}

pub(super) enum CFileName<'decl, 'id, 'call, 'a> {
    Block(&'decl CBlockDeclaration<'id, 'call, 'a>),
    Function(CLinkageNode<'id, 'a, FunctionEntity>),
}

pub(super) struct CDeclaredLinkage<'id, 'a> {
    pub(super) function: CLinkageNode<'id, 'a, FunctionEntity>,
    ty: &'a Type,
}

pub(super) struct CLinkageViews<'id, 'g, 'a> {
    analyzer: &'g Analyzer<'a>,
    brand: CLinkageBrand<'id>,
}

type CVisible<'id, 'a> = (
    Option<CLinkageNode<'id, 'a, Binding>>,
    Option<CLinkageNode<'id, 'a, FunctionList>>,
);

pub(super) struct CCompatibleFunctions<'hold, 'id, 'g, 'a> {
    rules: super::conversions_h::BoundConversions<'hold, 'a, Analyzer<'a>, AnalyzerFailure>,
    prior: CLinkageType<'id, 'a>,
    declared: CLinkageType<'id, 'a>,
    visible_edge: Option<(CLinkageNode<'id, 'a, Binding>, &'hold DeclaratorInfo<'a>)>,
    _query: std::marker::PhantomData<&'hold mut CLinkageViews<'id, 'g, 'a>>,
}

impl<'id, 'a> CCompatibleFunctions<'_, 'id, '_, 'a> {
    pub(super) fn composite(self) -> Result<CLinkageType<'id, 'a>, AnalyzerFailure> {
        let (prior, declared) = if let Some((binding, info)) = self.visible_edge {
            // The compatibility demand reads the type graphs and may
            // populate its cache. It does not republish the two source
            // type links. Read them again at the composite demand.
            let prior = binding.get().r#type.get().must();
            let declared = info.r#type.must();
            debug_assert!(ptr::eq(prior, self.prior.get()));
            debug_assert!(ptr::eq(declared, self.declared.get()));
            (prior, declared)
        } else {
            (self.prior.get(), self.declared.get())
        };
        let out = self.rules.c_composite_type(prior, declared)?;
        Ok(CLinkageType(out, self.prior.1))
    }
}

impl<'a> Analyzer<'a> {
    fn with_c_linkage<'g, R>(
        &'g self,
        run: impl for<'id> FnOnce(CLinkageViews<'id, 'g, 'a>) -> R,
    ) -> R {
        run(CLinkageViews {
            analyzer: self,
            brand: std::marker::PhantomData,
        })
    }

    #[inline(never)]
    pub(super) fn bind_c_block_function(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        specifiers: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        name: &DeclaredName<'a>,
        scope: ArenaNode<'a, Scope>,
        (where_, location): (ArenaNode<'a, Scope>, u32),
    ) -> Result<(), AnalyzerFailure> {
        self.with_c_linkage(|views| {
            let declaration = CBlockDeclaration {
                function: CLinkageNode(function, views.brand),
                location,
                specifiers,
                info,
                name,
                scope,
                block: where_,
            };
            self.bind_c_block_function_state(views, declaration)
        })
    }

    #[inline(never)]
    pub(super) fn note_c_function_linkage(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        ty: &'a Type,
        definition: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        self.with_c_linkage(|views| {
            let function = CLinkageNode(function, views.brand);
            self.note_c_function_linkage_state(
                views,
                CDeclaredLinkage { function, ty },
                definition,
                location,
            )
        })
    }
}

struct RestoreInitializer<'call, 'a> {
    analyzer: &'call Analyzer<'a>,
    active: bool,
    saved: bool,
}

impl RestoreInitializer<'_, '_> {
    #[cold]
    #[inline(never)]
    fn restore(&self) {
        self.analyzer
            .set_body_field(|body| &mut body.static_local_initializer, self.saved);
    }
}

impl Drop for RestoreInitializer<'_, '_> {
    #[inline(always)]
    fn drop(&mut self) {
        if self.active {
            self.restore();
        }
    }
}

use super::ast_declarations_h::InitDeclarator;
use super::ast_types_h::{Declarator, FunctionQualifierKind, ParameterClause};
use super::entity_records_h::TemplateParameterEntity;
use super::function_records_h::{AllocationRole, BuiltinFunction, FunctionEntity, head_ref};
use super::generic_parameters_h::OwnFunctionSuffixSafe;
use super::identifier_table_h::Identifier;
use super::semantic_types_h::{RefQualifier, kVolatile};
use crate::compat::reentrant::Slot;

struct SwapTemplateEntities<'s, 'a> {
    slot: &'s Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>,
    entities: Vec<ArenaNode<'a, TemplateParameterEntity>>,
}

impl<'s, 'a> SwapTemplateEntities<'s, 'a> {
    fn new(slot: &'s Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>) -> Self {
        let mut entities = Vec::new();
        slot.swap(&mut entities);
        Self { slot, entities }
    }
}

impl Drop for SwapTemplateEntities<'_, '_> {
    fn drop(&mut self) {
        self.slot.swap(&mut self.entities);
    }
}

use super::ast_declarations_h::{
    BitFieldDecl, ClassDecl, EnumDecl, FunctionDecl, SimpleDecl, SpecialMemberDecl,
};
use super::ast_types_h::AttributeKind;
use crate::compat::byte_string::ByteString;

impl<'a> Analyzer<'a> {
    fn note_variably_modified_declaration(&self, scope: &'a Scope) {
        if scope.kind != ScopeKind::Block || self.body_.is_null() {
            return;
        }
        scope
            .initialized
            .set(scope.initialized.get().wrapping_add(1));
        self.switch_mut(|sw| sw.initialized = sw.initialized.wrapping_add(1));
    }
}

// Abbreviated signatures retain the original linked bodies. Only independently
// copied headers and declarator rows are writable during normalization.
pub(super) mod abbreviated_boundary {
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure};
    use super::super::ast_declarations_h::{
        ConstrainedTemplateDecl, Decl, DeclKind, FunctionDecl, InitDeclarator, SimpleDecl,
        SpecialMemberDecl, TemplateConstraintNode, TemplateDecl,
    };
    use super::super::ast_types_h::{
        Declarator, DeclaratorSuffix, ParameterClause, TemplateParameterList,
    };
    use super::super::generic_parameters_h::{
        GenericParametersFailure, InventFunctionParametersSafe, InventedFunctionParametersSafe,
        WithFunctionParametersSafe,
    };
    use super::super::semantic_graph_h::{Binding, Scope};
    use crate::compat::arena_h::ArenaNode;
    use crate::compat::arena_link::Link;
    use crate::compat::node::Must as _;
    use crate::compat::node::{Node, OptChild, OptRef, RefNode};
    use crate::compat::{BadAlloc, cpp_try};

    #[derive(Clone, Copy)]
    pub(in super::super) enum DeclarationShape<'a> {
        Function(Node<'a, FunctionDecl>),
        Special(Node<'a, SpecialMemberDecl>),
        Simple(Node<'a, SimpleDecl>),
    }

    #[derive(Clone, Copy)]
    enum OriginalBinding<'a> {
        Function(Node<'a, FunctionDecl>),
        Special(Node<'a, SpecialMemberDecl>),
        Simple(RefNode<'a, InitDeclarator>),
    }

    impl<'a> DeclarationShape<'a> {
        pub(in super::super) fn declarator(self) -> Option<RefNode<'a, Declarator>> {
            match self {
                Self::Function(node) => node.get().declarator.get(),
                Self::Special(node) => node.get().declarator.get(),
                Self::Simple(node) => first_declarator(node).get().declarator.get(),
            }
        }

        fn binding(self) -> &'a Link<Binding> {
            match self {
                Self::Function(node) => &node.get().declared,
                Self::Special(node) => &node.get().declared,
                Self::Simple(node) => &first_declarator(node).get().declared,
            }
        }

        fn original_binding(self) -> OriginalBinding<'a> {
            match self {
                Self::Function(node) => OriginalBinding::Function(node),
                Self::Special(node) => OriginalBinding::Special(node),
                Self::Simple(node) => OriginalBinding::Simple(first_declarator(node)),
            }
        }

        fn declaration(self) -> Node<'a, Decl> {
            match self {
                Self::Function(node) => node.upcast(),
                Self::Special(node) => node.upcast(),
                Self::Simple(node) => node.upcast(),
            }
        }
    }

    fn first_declarator<'a>(node: Node<'a, SimpleDecl>) -> RefNode<'a, InitDeclarator> {
        RefNode::from_ref(node.get().declarators.get(0).must())
    }

    // The only publication destinations come from the corresponding original
    // declaration, alongside a copy from the same analysis.
    pub(in super::super) struct RewrittenDeclaration<'a> {
        original_binding: OriginalBinding<'a>,
        replacement: DeclarationShape<'a>,
    }

    pub(in super::super) struct Abbreviation<'a, 'call> {
        analyzer: &'call Analyzer<'a>,
        scope: ArenaNode<'a, Scope>,
    }

    pub(in super::super) struct Invented<'a>(InventedFunctionParametersSafe<'a>);

    impl Invented<'_> {
        pub(in super::super) fn invalid_location(&self) -> u32 {
            self.0.invalid_location
        }
    }

    impl<'a, 'call> Abbreviation<'a, 'call> {
        pub(in super::super) fn analyzer(&self) -> &'call Analyzer<'a> {
            self.analyzer
        }

        pub(in super::super) fn invent(
            &self,
            parameters: Option<RefNode<'a, ParameterClause>>,
            head: Option<RefNode<'a, TemplateParameterList>>,
            location: u32,
        ) -> Result<Invented<'a>, AnalyzerFailure> {
            let invented = InventFunctionParametersSafe(
                self.analyzer.arena_,
                self.analyzer.identifiers_,
                parameters,
                head,
                location,
            );
            invented.map(Invented).map_err(|error| match error {
                GenericParametersFailure::Allocation(e) => AnalyzerFailure::Allocation(e),
                GenericParametersFailure::Intern(e) => e.into(),
                GenericParametersFailure::String(e) => e.into(),
            })
        }

        pub(in super::super) fn replace_signature(
            &self,
            declarator: Option<RefNode<'a, Declarator>>,
            suffix: &'a DeclaratorSuffix,
            invented: &Invented<'a>,
        ) -> Result<Option<RefNode<'a, Declarator>>, BadAlloc> {
            WithFunctionParametersSafe(
                self.analyzer.arena_,
                declarator,
                suffix,
                invented.0.parameters,
            )
        }

        fn single_declarator(
            &self,
            simple: Node<'a, SimpleDecl>,
            init: RefNode<'a, InitDeclarator>,
            signature: Option<Option<RefNode<'a, Declarator>>>,
        ) -> Result<Node<'a, SimpleDecl>, BadAlloc> {
            let mut arena = self.analyzer.arena_.as_discard_arena();
            let mut copy = arena.copy_node(simple)?;
            let mut row = arena.copy_ref(init)?;
            if let Some(parameters) = signature {
                row.set_ref(|r| &r.declarator, parameters);
            }
            copy.set_list(|c| &c.declarators, row.into_single_slice());
            Ok(copy.publish_derived())
        }

        pub(in super::super) fn copy_declarator_for_analysis(
            &self,
            simple: Node<'a, SimpleDecl>,
            index: u32,
        ) -> Result<RewrittenDeclaration<'a>, BadAlloc> {
            let init = RefNode::from_ref(simple.get().declarators.get(index).must());
            let one = self.single_declarator(simple, init, None)?;
            Ok(RewrittenDeclaration {
                original_binding: OriginalBinding::Simple(init),
                replacement: DeclarationShape::Simple(one),
            })
        }

        pub(in super::super) fn with_signature(
            &self,
            source: DeclarationShape<'a>,
            signature: Option<RefNode<'a, Declarator>>,
        ) -> Result<RewrittenDeclaration<'a>, BadAlloc> {
            let replacement = match source {
                DeclarationShape::Function(function) => {
                    let mut arena = self.analyzer.arena_.as_discard_arena();
                    let mut copy = arena.copy_node(function)?;
                    copy.set_ref(|f| &f.declarator, signature);
                    DeclarationShape::Function(copy.publish_derived())
                }
                DeclarationShape::Special(function) => {
                    let mut arena = self.analyzer.arena_.as_discard_arena();
                    let mut copy = arena.copy_node(function)?;
                    copy.set_ref(|f| &f.declarator, signature);
                    DeclarationShape::Special(copy.publish_derived())
                }
                DeclarationShape::Simple(simple) => DeclarationShape::Simple(
                    self.single_declarator(simple, first_declarator(simple), Some(signature))?,
                ),
            };
            Ok(RewrittenDeclaration {
                original_binding: source.original_binding(),
                replacement,
            })
        }

        pub(in super::super) fn analyze_single(
            &self,
            source: &RewrittenDeclaration<'a>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .declaration(source.replacement.declaration(), self.scope)
        }

        pub(in super::super) fn analyze_template(
            &self,
            normalized: &RewrittenDeclaration<'a>,
            written: Option<Node<'a, TemplateDecl>>,
            invented: Invented<'a>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            let mut arena = self.analyzer.arena_.as_discard_arena();
            let templ = if let Some(constraint) = written.and_then(TemplateConstraintNode) {
                let mut draft = cpp_try!(arena.alloc_draft(crate::compat::node::DraftVal::new(
                    ConstrainedTemplateDecl {
                        base_: TemplateDecl {
                            base_: Decl {
                                kind: DeclKind::ConstrainedTemplate,
                                pragma_visibility: Default::default(),
                                location,
                            },
                            parameters: OptRef::null(),
                            declaration: OptChild::null(),
                        },
                        constraint: OptChild::null(),
                    }
                )));
                draft.set_ref(|d| &d.base_.parameters, invented.0.head);
                draft.set_child(
                    |d| &d.base_.declaration,
                    Some(normalized.replacement.declaration()),
                );
                draft.set_child(|d| &d.constraint, Some(constraint));
                draft.publish_derived().upcast()
            } else {
                let mut draft = cpp_try!(arena.alloc_draft(crate::compat::node::DraftVal::new(
                    TemplateDecl {
                        base_: Decl {
                            kind: DeclKind::Template,
                            pragma_visibility: Default::default(),
                            location,
                        },
                        parameters: OptRef::null(),
                        declaration: OptChild::null(),
                    }
                )));
                draft.set_ref(|d| &d.parameters, invented.0.head);
                draft.set_child(
                    |d| &d.declaration,
                    Some(normalized.replacement.declaration()),
                );
                draft.publish_derived()
            };
            self.analyzer.template_declaration(templ, self.scope)
        }

        pub(in super::super) fn publish_binding(&self, rewrite: RewrittenDeclaration<'a>) {
            let target = rewrite.replacement.binding().handle();
            match rewrite.original_binding {
                OriginalBinding::Function(node) => {
                    self.analyzer
                        .arena_
                        .set_ast_link_graph(node, |n| &n.declared, target);
                }
                OriginalBinding::Special(node) => {
                    self.analyzer
                        .arena_
                        .set_ast_link_graph(node, |n| &n.declared, target);
                }
                OriginalBinding::Simple(init) => {
                    self.analyzer
                        .arena_
                        .set_ast_ref_link_graph(init, |i| &i.declared, target);
                }
            }
        }
    }

    impl<'a> Analyzer<'a> {
        #[cold]
        #[inline(never)]
        pub(in super::super) fn abbreviated_declaration(
            &self,
            decl: Node<'a, Decl>,
            scope: ArenaNode<'a, Scope>,
            written: Option<Node<'a, TemplateDecl>>,
        ) -> Result<bool, AnalyzerFailure> {
            Abbreviation {
                analyzer: self,
                scope,
            }
            .normalize_abbreviated(decl, written)
        }
    }
}

// Branded safe queries for the class-deduction algorithm. An invariant
// brand binds graph identities and argument extents to this demand.
pub(super) mod deduction_queries {
    use super::super::analysis_records_h::{Candidate, Resolution};
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
    use super::super::ast_declarations_h::InitDeclarator;
    use super::super::ast_expressions_h::{BracedInitList, Expr, ExprKind, FunctionalCastExpr};
    use super::super::ast_names_h::{Name, OptChildList};
    use super::super::ast_types_h::{DeclSpecKind, DeclSpecifier, Initializer, InitializerKind};
    use super::super::class_deduction_cpp;
    use super::super::conversions_h::ClassOfRef;
    use super::super::declaration_records_h::Specifiers;
    use super::super::entity_records_h::{BaseClass, ClassEntity, EntityKind};
    use super::super::function_records_h::{DeductionGuideKind, FunctionEntity};
    use super::super::lookup_h::LookupFilter;
    use super::super::semantic_graph_h::{Binding, Scope, ScopeKind};
    use super::super::semantic_types_h::{Type, TypeKind};
    use crate::compat::arena_h::ArenaNode;
    use crate::compat::arena_slice::{ArenaSlice, opt_child_slice_as_nodes};

    use crate::compat::node::Must as _;
    use crate::compat::node::{Node, OptChild, RefNode};
    use crate::compat::{BadAlloc, vector};
    use std::marker::PhantomData;
    use std::ptr;

    type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

    #[repr(transparent)]
    pub(in super::super) struct Record<'a, 'id, T>(&'a T, Brand<'id>);

    impl<T> Copy for Record<'_, '_, T> {}
    impl<T> Clone for Record<'_, '_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }

    pub(in super::super) type Class<'a, 'id> = Record<'a, 'id, ClassEntity>;
    pub(in super::super) type Deduced<'a, 'id> = Record<'a, 'id, Type>;
    type Base<'a, 'id> = Record<'a, 'id, BaseClass>;
    type TemplateName<'a, 'id> = Record<'a, 'id, Name>;

    #[derive(Clone, Copy)]
    pub(in super::super) struct Braced<'a, 'id>(Node<'a, BracedInitList>, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(in super::super) struct Guide<'a, 'id>(ArenaNode<'a, FunctionEntity>, Brand<'id>);

    impl<'a, 'id> Class<'a, 'id> {
        pub(in super::super) fn has_pattern(self, templ: Self) -> bool {
            self.0
                .templ
                .get()
                .and_then(|facts| facts.pattern.get())
                .is_some_and(|pattern| ptr::eq(pattern, templ.0))
        }
    }

    pub(in super::super) struct CompleteClass<'a, 'id>(Class<'a, 'id>);

    impl<'a, 'id> CompleteClass<'a, 'id> {
        pub(in super::super) fn first_base(self) -> Option<Base<'a, 'id>> {
            self.0.0.bases.get().map(|base| Record(base, PhantomData))
        }
    }

    impl<'a, 'id> Base<'a, 'id> {
        pub(in super::super) fn class(self) -> Option<Class<'a, 'id>> {
            let base = self.0.entity();
            let ty = base.r#type.get().must();
            ClassOfRef(ty).map(|cls| Record(cls, PhantomData))
        }

        pub(in super::super) fn next(self) -> Option<Self> {
            self.0.next.get().map(|next| Record(next, PhantomData))
        }
    }

    impl<'a> Deduced<'a, '_> {
        pub(in super::super) fn as_ref(self) -> &'a Type {
            self.0
        }

        pub(in super::super) fn template_template_parameter(self) -> bool {
            self.0.kind == TypeKind::TemplateTemplateParameter
        }

        pub(in super::super) fn class_entity(self) -> bool {
            self.0.entity.get().must().kind() == EntityKind::Class
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct WrittenName<'a, 'id>(&'a [DeclSpecifier], Brand<'id>);

    impl<'a, 'id> WrittenName<'a, 'id> {
        pub(in super::super) fn single_name(self) -> Option<TemplateName<'a, 'id>> {
            if self.0.len() != 1 {
                return None;
            }
            let specifier = &self.0[0];
            if specifier.kind != DeclSpecKind::Name {
                return None;
            }
            let name = specifier.name().must().get();
            Some(Record(name, PhantomData))
        }
    }

    impl TemplateName<'_, '_> {
        pub(in super::super) fn has_arguments(self) -> bool {
            self.0.last_component().has_arguments
        }
    }

    pub(in super::super) struct Found<'a, 'id> {
        binding: Option<ArenaNode<'a, Binding>>,
        ambiguous: bool,
        _brand: Brand<'id>,
    }

    impl Found<'_, '_> {
        pub(in super::super) fn found(&self) -> bool {
            self.binding.is_some()
        }

        pub(in super::super) fn ambiguous(&self) -> bool {
            self.ambiguous
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Declared<'call, 'a, 'id> {
        syntax: RefNode<'a, InitDeclarator>,
        specifiers: &'call Specifiers<'a>,
        brand: Brand<'id>,
    }

    impl<'a, 'id> Declared<'_, 'a, 'id> {
        pub(in super::super) fn syntax(self) -> RefNode<'a, InitDeclarator> {
            self.syntax
        }

        pub(in super::super) fn is_static(self) -> bool {
            self.specifiers.is_static
        }

        pub(in super::super) fn class(self) -> Class<'a, 'id> {
            let cls = self
                .specifiers
                .deduction
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must();
            Record(cls, PhantomData)
        }
    }

    pub(in super::super) struct Written<'slots>(&'slots Initializer);

    impl Written<'_> {
        pub(in super::super) fn is_copy(&self) -> bool {
            self.0.kind == InitializerKind::Assign
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Arguments<'slots, 'a, 'id> {
        raw: &'slots [Option<Node<'a, Expr>>],
        brand: Brand<'id>,
    }

    impl<'slots, 'a, 'id> Arguments<'slots, 'a, 'id> {
        pub(in super::super) fn len(self) -> u32 {
            self.raw.len() as u32
        }

        pub(in super::super) fn empty(self) -> bool {
            self.raw.is_empty()
        }

        pub(in super::super) fn at(self, index: u32) -> Operand<'a, 'id> {
            let expr = self.raw[index as usize].must();
            Operand(expr, PhantomData)
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Operand<'a, 'id>(Node<'a, Expr>, Brand<'id>);

    impl<'a, 'id> Operand<'a, 'id> {
        pub(in super::super) fn kind(&self) -> ExprKind {
            self.0.kind
        }

        pub(in super::super) fn braced(&self) -> Option<Braced<'a, 'id>> {
            let list = self.0.downcast::<BracedInitList>()?;
            Some(Braced(list, PhantomData))
        }

        pub(in super::super) fn source_class(&self) -> Option<Class<'a, 'id>> {
            let facts = self.0.get().facts.get().must();
            ClassOfRef(facts.r#type.get().must()).map(|cls| Record(cls, PhantomData))
        }
    }

    pub(in super::super) struct DefaultParameters<'a, 'id> {
        guide: Guide<'a, 'id>,
        count: u32,
    }

    impl DefaultParameters<'_, '_> {
        pub(in super::super) fn len(&self) -> u32 {
            self.count
        }

        pub(in super::super) fn has_default(&self, index: u32) -> bool {
            assert!(index < self.count);
            let guide = self.guide.0.as_ref();
            guide
                .default_arguments_slice()
                .is_some_and(|defaults| !defaults[index as usize].is_null())
        }
    }

    impl<'a, 'id> Guide<'a, 'id> {
        pub(in super::super) fn explicit(self) -> bool {
            self.0.as_ref().is_explicit.get()
        }

        pub(in super::super) fn constructor_parameters(self) -> Option<DefaultParameters<'a, 'id>> {
            let guide = self.0.as_ref();
            let facts = guide.templ.get()?;
            let kind = facts.deduction_guide.get();
            if kind != DeductionGuideKind::Constructor
                && kind != DeductionGuideKind::TemplateConstructor
            {
                return None;
            }
            let count = guide
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_count();
            Some(DefaultParameters { guide: self, count })
        }

        pub(in super::super) fn result_type(self) -> Option<Deduced<'a, 'id>> {
            self.0
                .as_ref()
                .base
                .r#type
                .get()
                .must()
                .element
                .borrow()
                .map(|ty| Record(ty, PhantomData))
        }
    }

    pub(in super::super) struct Guides<'a, 'id>(Vec<ArenaNode<'a, FunctionEntity>>, Brand<'id>);

    impl<'a, 'id> Guides<'a, 'id> {
        pub(in super::super) fn empty() -> Self {
            Self(Vec::new(), PhantomData)
        }

        pub(in super::super) fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        pub(in super::super) fn iter(&self) -> impl Iterator<Item = Guide<'a, 'id>> + '_ {
            self.0.iter().map(|&entry| Guide(entry, PhantomData))
        }

        pub(in super::super) fn retain_implicit(&mut self) {
            self.0.retain(|entry| !entry.is_explicit.get());
        }

        pub(in super::super) fn push(&mut self, guide: Guide<'a, 'id>) -> Result<(), BadAlloc> {
            vector::push(&mut self.0, guide.0)
        }
    }

    pub(in super::super) struct Chosen<'a, 'id> {
        candidate: Candidate<'a>,
        status: Resolution,
        brand: Brand<'id>,
    }

    impl<'a, 'id> Chosen<'a, 'id> {
        pub(in super::super) fn selected(&self) -> Option<Guide<'a, 'id>> {
            if self.status != Resolution::Selected {
                return None;
            }
            self.candidate
                .function
                .map(|function| Guide(function, PhantomData))
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Query<'call, 'arena, 'id> {
        analyzer: &'call Analyzer<'arena>,
        scope: ArenaNode<'arena, Scope>,
        brand: Brand<'id>,
    }

    fn enter<'call, 'arena, R>(
        analyzer: &'call Analyzer<'arena>,
        scope: ArenaNode<'arena, Scope>,
        run: impl for<'id> FnOnce(Query<'call, 'arena, 'id>) -> R,
    ) -> R {
        run(Query {
            analyzer,
            scope,
            brand: PhantomData,
        })
    }

    impl<'call, 'arena, 'id> Query<'call, 'arena, 'id> {
        pub(in super::super) fn error(
            &self,
            location: u32,
            message: &'static std::ffi::CStr,
        ) -> Result<(), AnalyzerFailure> {
            Analyzer::substitution_error(self.analyzer, location, Message::new(message), false)
                .map(|_| ())
        }

        pub(in super::super) fn class_scope(&self) -> bool {
            self.analyzer.declaration_scope(self.scope.as_ref()).kind == ScopeKind::Class
        }

        pub(in super::super) fn dependent(&self) -> bool {
            self.analyzer.template_depth_.get() != 0
        }

        pub(in super::super) fn failed(&self) -> bool {
            self.analyzer.failed()
        }

        pub(in super::super) fn with_written<R>(
            &self,
            declaration: Declared<'call, 'arena, 'id>,
            run: impl for<'slots> FnOnce(
                Written<'slots>,
                Arguments<'slots, 'arena, 'id>,
                Option<Braced<'arena, 'id>>,
            ) -> R,
        ) -> R {
            let empty = Initializer::new(
                InitializerKind::Parenthesized,
                OptChild::null(),
                OptChildList::none(),
                0,
            );
            let init_node = declaration.syntax.get().initializer.get();
            let written = Written(init_node.map_or(&empty, RefNode::get));
            let single;
            let list;
            let raw: &[Option<Node<'arena, Expr>>] = if let Some(init) = init_node {
                let init_ref = init.get();
                let expression = init_ref.expression.get();
                list = expression.and_then(|expr| expr.downcast::<BracedInitList>());
                single = [expression];
                if init_ref.kind == InitializerKind::Parenthesized {
                    opt_child_slice_as_nodes(init_ref.arguments.as_slice())
                } else if let Some(list) = list {
                    opt_child_slice_as_nodes(list.get().elements.as_slice())
                } else {
                    &single
                }
            } else {
                list = None;
                &[]
            };
            run(
                written,
                Arguments {
                    raw,
                    brand: PhantomData,
                },
                list.map(|l| Braced(l, PhantomData)),
            )
        }

        pub(in super::super) fn dependent_cast(
            &self,
            declaration: Declared<'call, 'arena, 'id>,
            arguments: Arguments<'_, 'arena, 'id>,
            list: Option<Braced<'arena, 'id>>,
            location: u32,
        ) -> Result<Option<Deduced<'arena, 'id>>, AnalyzerFailure> {
            let mut arena = self.analyzer.arena_.as_discard_arena();
            let mut cast = arena.alloc_zeroed::<FunctionalCastExpr>()?;
            cast.set(|c| &c.base_.kind, ExprKind::FunctionalCast);
            cast.set(|c| &c.base_.location, location);
            if let Some(spec) = declaration.specifiers.type_specifier {
                cast.set_list(
                    |c| &c.r#type,
                    ArenaSlice::from_slice(std::slice::from_ref(spec.get())),
                );
            }
            if let Some(list) = list {
                cast.set_child(|c| &c.braced, Some(list.0));
            } else {
                let copied = arena.copy_opt_child_slice(arguments.raw)?;
                cast.set_opt_child_list(|c| &c.arguments, copied);
            }
            let cast_node = cast.publish_derived();
            self.analyzer
                .dependent_decltype(cast_node.upcast(), self.scope)
                .map(|ty| ty.map(|t| Record(t, PhantomData)))
        }

        pub(in super::super) fn qualify(
            &self,
            declaration: Declared<'call, 'arena, 'id>,
            ty: Deduced<'arena, 'id>,
        ) -> Result<Option<&'arena Type>, AnalyzerFailure> {
            Ok(Some(
                self.analyzer
                    .types_
                    .qualified(ty.0, declaration.specifiers.cv)?,
            ))
        }

        pub(in super::super) fn lookup(
            &self,
            name: TemplateName<'arena, 'id>,
        ) -> Result<Found<'arena, 'id>, AnalyzerFailure> {
            let found = self
                .analyzer
                .lookup_name(name.0, self.scope, LookupFilter::Ordinary)?;
            Ok(Found {
                binding: found.binding,
                ambiguous: found.ambiguous,
                _brand: PhantomData,
            })
        }

        pub(in super::super) fn template_name_type(
            &self,
            found: Found<'arena, 'id>,
        ) -> Result<Option<Deduced<'arena, 'id>>, AnalyzerFailure> {
            let Some(binding) = found.binding else {
                return Ok(None);
            };
            Ok(self
                .analyzer
                .template_name_type(binding, false)?
                .map(|ty| Record(ty, PhantomData)))
        }

        pub(in super::super) fn require_complete(
            &self,
            source: Class<'arena, 'id>,
        ) -> Result<Option<CompleteClass<'arena, 'id>>, AnalyzerFailure> {
            let complete = self.analyzer.require_complete(Some(source.0))?;
            Ok(complete.then_some(CompleteClass(source)))
        }

        pub(in super::super) fn braced_argument(
            &self,
            expression: Braced<'arena, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.braced_argument(expression.0, self.scope)
        }

        pub(in super::super) fn typed(
            &self,
            expression: Operand<'arena, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.typed(Some(expression.0), self.scope)?;
            Ok(())
        }

        pub(in super::super) fn candidates(
            &self,
            templ: Class<'arena, 'id>,
            arguments: Arguments<'_, 'arena, 'id>,
            list: Option<Braced<'arena, 'id>>,
        ) -> Result<Guides<'arena, 'id>, AnalyzerFailure> {
            let mut guides = Vec::new();
            self.analyzer.class_deduction_candidates(
                templ.0,
                arguments.raw,
                list.map(|l| l.0),
                &mut guides,
            )?;
            Ok(Guides(guides, PhantomData))
        }

        pub(in super::super) fn chosen(&self) -> Chosen<'arena, 'id> {
            Chosen {
                candidate: Candidate::zeroed(),
                status: Resolution::NoViable,
                brand: PhantomData,
            }
        }

        pub(in super::super) fn initializer_list_constructor(
            &self,
            guide: Guide<'arena, 'id>,
        ) -> bool {
            self.analyzer.initializer_list_constructor(guide.0.as_ref())
        }

        pub(in super::super) fn resolve(
            &self,
            arguments: Arguments<'_, 'arena, 'id>,
            set: &mut Guides<'arena, 'id>,
            chosen: &mut Chosen<'arena, 'id>,
        ) -> Result<Resolution, AnalyzerFailure> {
            let result = self.analyzer.resolve_nodes(
                arguments.raw,
                &set.0,
                None,
                &mut chosen.candidate,
                None,
                false,
            )?;
            chosen.status = result;
            Ok(result)
        }

        pub(in super::super) fn resolve_list(
            &self,
            list: Braced<'arena, 'id>,
            set: &mut Guides<'arena, 'id>,
            chosen: &mut Chosen<'arena, 'id>,
        ) -> Result<Resolution, AnalyzerFailure> {
            let single = [Some(list.0.upcast())];
            let arguments = Arguments {
                raw: &single,
                brand: PhantomData,
            };
            self.resolve(arguments, set, chosen)
        }
    }

    impl<'a> Analyzer<'a> {
        #[inline(never)]
        pub(in super::super) fn deduce_class_declaration(
            &self,
            specifiers: &Specifiers<'a>,
            init: RefNode<'a, InitDeclarator>,
            scope: ArenaNode<'a, Scope>,
            location: u32,
        ) -> Result<Option<&'a Type>, AnalyzerFailure> {
            enter(self, scope, |query| {
                let declared = Declared {
                    syntax: init,
                    specifiers,
                    brand: PhantomData,
                };
                class_deduction_cpp::deduce_class_declaration(query, declared, location)
            })
        }

        #[cold]
        #[inline(never)]
        pub(in super::super) fn deduction_template(
            &self,
            ty: &'a [DeclSpecifier],
            scope: ArenaNode<'a, Scope>,
        ) -> Result<Option<&'a Type>, AnalyzerFailure> {
            enter(self, scope, |query| {
                class_deduction_cpp::deduction_template(query, WrittenName(ty, PhantomData))
            })
        }

        #[inline(never)]
        pub(in super::super) fn deduce_class_type(
            &self,
            templ: &'a ClassEntity,
            arguments: &[Option<Node<'a, Expr>>],
            scope: ArenaNode<'a, Scope>,
            location: u32,
            copy_initialization: bool,
            list: Option<Node<'a, BracedInitList>>,
        ) -> Result<Option<&'a Type>, AnalyzerFailure> {
            enter(self, scope, |query| {
                let arguments = Arguments {
                    raw: arguments,
                    brand: PhantomData,
                };
                let templ = Record(templ, PhantomData);
                let ty = class_deduction_cpp::deduce_class_type(
                    query,
                    templ,
                    arguments,
                    location,
                    copy_initialization,
                    list.map(|node| Braced(node, PhantomData)),
                )?;
                Ok(ty.map(Deduced::as_ref))
            })
        }
    }
}

#[path = "analyzer_declarations/declarators.rs"]
mod declarators;
use declarators::{
    CompatibleVariableTypes, IncompleteCEnum, IncompleteCTentativeType, LocalFriendBlock,
};
#[path = "analyzer_declarations/variables.rs"]
mod variables;
use variables::HasDefaultArgument;
#[path = "analyzer_declarations/functions.rs"]
mod functions;
#[path = "analyzer_declarations/redeclarations.rs"]
mod redeclarations;
pub use functions::LiteralOperatorSuffix;
use functions::{DeclarationAttribute, TokenSafeSection, WrittenInitializerList};

pub(crate) struct ObjectInitialization {
    member: bool,
    definition: bool,
    typed_initialization: bool,
}

pub(crate) struct VariableDeclaration {
    qualified: bool,
    member: bool,
    definition: bool,
    initialized: bool,
}

pub(crate) struct VariableStorage {
    is_extern: bool,
    member: bool,
    initialized: bool,
}
