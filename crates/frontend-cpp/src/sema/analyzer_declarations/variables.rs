use super::*;
impl<'a> Analyzer<'a> {
    pub(super) fn note_c_variable_linkage(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        ty: &'a Type,
        where_: &'a Scope,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let variable_ref = variable.as_ref();
        let name = variable_ref.base.name.borrow();
        let linkage = self.c_variable_linkage(name);
        let file = where_.kind == ScopeKind::Namespace;
        if linkage.is_none() && file {
            return Ok(());
        }
        let known = if let Some(index) = linkage {
            self.c_variable_linkages_.at(index).r#type
        } else {
            variable_ref.base.r#type.get().must()
        };
        let rules = self.conversions();
        if !rules.c_type_compatible(known, ty, false)? {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"conflicting declarations of a C object with linkage",
                ),
            ));
        }
        let composite = rules.c_composite_type(known, ty)?;
        if let Some(index) = linkage {
            self.c_variable_linkages_.update_at(index, |record| {
                record.r#type = composite;
                record.file_declared = record.file_declared || file;
            });
            return Ok(());
        }
        let entry = self
            .names_
            .find(variable_ref.base.owner.get().must(), name.must());
        let file_declared = entry
            .and_then(|entry| entry.value)
            .is_some_and(|value| value.entity.ptr() == variable.as_ptr().cast());
        self.c_variable_linkage_index_.set(
            name.map_or(ptr::null(), ptr::from_ref).cast(),
            self.c_variable_linkages_.len() as u32,
        )?;
        self.c_variable_linkages_.push(CVariableLinkage {
            variable,
            r#type: composite,
            file_declared,
        })?;
        Ok(())
    }
    pub(super) fn redeclare_variable(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        mut ty: &'a Type,
        (s, info): (&Specifiers<'a>, &DeclaratorInfo<'a>),
        where_: &'a Scope,
        (qualified, initialized, definition): (bool, bool, &mut bool),
        location: u32,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let variable_ref = variable.as_ref();
        let prior = variable_ref.base.r#type.get().must();
        if !self.c_source_.get()
            && !CompatibleVariableTypes(prior, ty)
            && (where_.kind != ScopeKind::Block
                || !s.is_extern
                || self.template_depth_.get() == 0
                || (!self.dependent_type(prior) && !self.dependent_type(ty)))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"conflicting declaration of a variable"),
            ));
        }
        if variable_ref.is_thread_local().get() != s.is_thread_local {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"declarations of a variable with different thread storage duration",
                ),
            ));
        }
        if (s.is_static || (self.c_source_.get() && s.is_constexpr))
            && where_.kind == ScopeKind::Namespace
            && !variable_ref.internal_linkage.get()
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a static declaration of a variable declared with external linkage",
                ),
            ));
        }
        if where_.kind == ScopeKind::Namespace
            && !qualified
            && variable_ref.c_linkage.get() != self.c_language_.get()
        {
            Self::agree_language_linkage(self, variable_ref.c_linkage.get(), location)?;
        }
        if *definition && variable_ref.defined.get() {
            if !self.c_source_.get()
                || where_.kind != ScopeKind::Namespace
                || (initialized && !variable_ref.c_tentative().get())
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"redefinition of a variable"),
                ));
            }
            if !initialized {
                *definition = false;
            }
        }
        if self.c_source_.get() {
            if variable_ref.base.owner.ptr().cast_const() == ptr::from_ref(where_) {
                variable.set_link_ref(|v| &v.base.r#type, Some(ty));
            }
        } else if prior.kind == TypeKind::Array && !prior.has_array_bound() {
            variable.set_link_ref(|v| &v.base.r#type, Some(ty));
        } else if ty.kind == TypeKind::Array
            && !ty.has_array_bound()
            && prior.kind == TypeKind::Array
        {
            ty = prior;
        }
        if let Some(asm_label) = info.asm_label
            && self
                .graph_
                .asm_label_cstr(variable.as_ptr().cast())
                .is_none()
        {
            self.graph_
                .set_asm_label(variable.as_ptr().cast(), asm_label)?;
        }
        Ok(ty)
    }
    pub(super) fn defer_c_tentative_definition(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let variable_ref = variable.as_ref();
        if !IncompleteCTentativeType(variable_ref.base.r#type.get().must()) {
            return Ok(false);
        }
        let message = c"a tentative definition with internal linkage has incomplete type";
        if variable_ref.internal_linkage.get() {
            let allowed = match self.positions_.get() {
                Some(positions) => positions.allow_gnu_c_extension(location, message)?,
                None => false,
            };
            if !allowed {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(message),
                ));
            }
        }
        self.c_tentative_definitions_
            .push(TentativeDefinition { variable, location })?;
        Ok(true)
    }
    pub(in super::super) fn finish_c_function_constraints(&self) -> Result<(), AnalyzerFailure> {
        for index in 0..self.c_function_constraints_.len() {
            let constraint = self.c_function_constraints_.at(index);
            let function = constraint.function;
            if function.gnu_inline().get() && !function.internal_linkage.get() {
                continue;
            }
            let message = constraint.message.unwrap();
            if constraint.definition_required {
                if !function.defined.get() {
                    let allowed = match self.positions_.get() {
                        Some(positions) => {
                            positions.allow_gnu_c_extension(constraint.location, message)?
                        }
                        None => false,
                    };
                    if !allowed {
                        return Err(Self::error(
                            self,
                            constraint.location,
                            super::super::analyzer_h::Message::new(message),
                        ));
                    }
                }
            } else if !function.c_external_definition().get() {
                return Err(Self::error(
                    self,
                    constraint.location,
                    super::super::analyzer_h::Message::new(message),
                ));
            }
        }
        Ok(())
    }
    pub(in super::super) fn note_c_inline_reference(&self, binding: &'a Binding, location: u32) {
        self.c_inline_constraint_.with_top_mut(|constraint| {
            if constraint.message.is_some() {
                return;
            }
            let internal = if binding.kind == BindingKind::Variable {
                binding
                    .entity
                    .get_as::<VariableEntity>()
                    .must()
                    .internal_linkage
                    .get()
            } else {
                binding.kind == BindingKind::Function
                    && binding
                        .entity
                        .get_as::<FunctionEntity>()
                        .must()
                        .internal_linkage
                        .get()
            };
            if internal {
                constraint.location = location;
                constraint.message = Some(
                    c"an external C inline definition refers to an identifier with internal linkage",
                );
            }
        });
    }
    pub(in super::super) fn note_c_inline_object(
        &self,
        mut element: &'a Type,
        scope: &Scope,
        persistent: bool,
        location: u32,
    ) {
        self.c_inline_constraint_.with_top_mut(|constraint| {
            if constraint.message.is_some() || scope.kind != ScopeKind::Block || !persistent {
                return;
            }
            while let Some(inner) = element.array_element() {
                element = inner;
            }
            if element.cv & kConst == 0 {
                constraint.location = location;
                constraint.message = Some(
                    c"an external C inline definition defines a modifiable object with static or thread storage duration",
                );
            }
        });
    }
    pub(super) fn note_c_inline_declaration(
        &self,
        function: &'a FunctionEntity,
        specifiers: &Specifiers<'a>,
        definition: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if definition {
            function
                .c_extern_inline_definition()
                .set(specifiers.is_inline && specifiers.is_extern);
        }
        if self.c_before_c99_.get() {
            if definition {
                function
                    .c_external_definition()
                    .set(!specifiers.is_inline || !specifiers.is_extern);
            }
            return Ok(());
        }
        if specifiers.is_extern || !specifiers.is_inline {
            function.c_external_definition().set(true);
        }
        if specifiers.is_inline
            && !function.is_inline.get()
            && !function.defined.get()
            && !definition
            && !function.internal_linkage.get()
        {
            self.c_function_constraints_.push(CFunctionConstraint {
                function,
                location,
                definition_required: true,
                message: Some(
                    c"an external C inline function must have a definition in the same translation unit",
                ),
            })?;
        }
        Ok(())
    }
    pub(in super::super) fn finish_c_tentative_definitions(&self) -> Result<(), AnalyzerFailure> {
        for index in 0..self.c_tentative_definitions_.len() {
            let entry = self.c_tentative_definitions_.at(index);
            let variable = entry.variable;
            let variable_ref = variable.as_ref();
            let location = entry.location;
            let ty = variable_ref.base.r#type.get().must();
            if !variable_ref.c_tentative().get() || !IncompleteCTentativeType(ty) {
                continue;
            }
            if ty.kind != TypeKind::Array {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a tentative definition still has incomplete type at the end of the translation unit",
                    ),
                ));
            }
            let completed = self.types_.array(ty.element_type().must(), 1, None)?;
            variable.set_link_ref(|v| &v.base.r#type, Some(completed));
        }
        Ok(())
    }
    pub(super) fn check_variable_object(
        &self,
        s: &Specifiers<'a>,
        ty: &'a Type,
        where_: &'a Scope,
        initializer: Option<RefNode<'a, Initializer>>,
        super::ObjectInitialization {
            member,
            definition,
            typed_initialization,
        }: super::ObjectInitialization,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let runtime_array = ty.runtime_array();
        let bound_from_list = typed_initialization
            && ty.kind == TypeKind::Array
            && !runtime_array
            && !ty.has_array_bound()
            && WrittenInitializerList(initializer).is_some();
        if runtime_array {
            if where_.kind != ScopeKind::Block || s.is_static || s.is_extern || s.is_thread_local {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a variable-length array requires automatic storage",
                    ),
                ));
            }
            if let Some(init) = initializer {
                let list = WrittenInitializerList(Some(init));
                if !self.c23_.get() || list.is_none_or(|list| !list.elements.is_empty()) {
                    return Err(Self::error(
                        self,
                        init.location,
                        super::super::analyzer_h::Message::new(
                            c"a variable-length array initializer must be empty and requires C23",
                        ),
                    ));
                }
            }
        }
        if ty.layout_flags.c_variably_modified()
            && (where_.kind != ScopeKind::Block || s.is_extern || member)
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a variably modified object must be declared without linkage at block scope",
                ),
            ));
        }
        if member || definition {
            let mut object = if bound_from_list {
                ty.element_type().must()
            } else {
                ty
            };
            while object.kind == TypeKind::Array
                && (object.has_array_bound()
                    || !object.owner.is_null()
                    || object.runtime_array()
                    || member)
            {
                object = object.element_type().must();
            }
            if (object.kind == TypeKind::Array && !s.is_static)
                || (self.c_source_.get() && IncompleteCEnum(object))
                || (object.unqualified_type().kind == TypeKind::Class
                    && self.template_depth_.get() == 0
                    && !crate::compat::cpp_try!(
                        self.require_complete(object.unqualified_type().class_entity())
                    ))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"variable of incomplete type"),
                ));
            }
            if self.semantic() && self.template_depth_.get() == 0 {
                crate::compat::cpp_try!(self.check_abstract_object(Some(object), location));
            }
        }
        Ok(bound_from_list)
    }
    pub(in super::super) fn typed_initializer(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        ty: &'a Type,
        initializer: &'a Initializer,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if self.deferring_reserved_.get() == 0 {
            crate::compat::cpp_try!(self.initialize_variable(
                variable,
                ty,
                initializer,
                scope,
                location,
            ));
            return Ok(true);
        }
        if self.deferred_reserved_call() {
            return Ok(false);
        }
        let unevaluated = self.unevaluated_.get();
        crate::compat::cpp_try!(self.initialize_variable(
            variable,
            ty,
            initializer,
            scope,
            location,
        ));
        if !self.deferred_reserved_call() {
            return Ok(true);
        }
        Self::consume_deferred_call(self);
        self.unevaluated_.set(unevaluated);
        if let Some(function) = self.body_field(|body| &body.function).flatten() {
            function.unanalyzed_body().set(true);
        }
        Ok(false)
    }
    pub(in super::super) fn check_variable_specifiers(
        &self,
        s: &Specifiers<'a>,
        ty: &'a Type,
        where_: &'a Scope,
        super::VariableDeclaration {
            qualified,
            member,
            definition,
            initialized,
        }: super::VariableDeclaration,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if member
            && !qualified
            && ty.is_reference()
            && where_.entity.get_as::<ClassEntity>().must().key.get()
                == super::super::token_kind_h::TokenKind::KW_UNION
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a union data member cannot have reference type",
                ),
            ));
        }
        if s.is_static && where_.kind == ScopeKind::Class {
            let mut owner = where_.entity.get().must().owner.get();
            while let Some(current) = owner
                && current.kind != ScopeKind::Namespace
            {
                if current.kind == ScopeKind::Block || current.kind == ScopeKind::Function {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"static data member of a local class",
                        ),
                    ));
                }
                owner = current.parent.get();
            }
        }
        if s.is_mutable {
            let mut object = ty;
            while object.kind == TypeKind::Array {
                object = object.element_type().must();
            }
            if !member || (object.cv & kConst) != 0 || ty.is_reference() {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"mutable on a variable that is no non-const, non-reference data member",
                    ),
                ));
            }
        }
        if s.is_extern && initialized && where_.kind == ScopeKind::Block {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"an initializer on a block-scope extern declaration",
                ),
            ));
        }
        if ty.is_reference() && !initialized && definition && where_.kind != ScopeKind::Class {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"reference declared without an initializer",
                ),
            ));
        }
        if s.is_constexpr {
            if self.c_source_.get() && !initialized {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a C constexpr object requires an initializer",
                    ),
                ));
            }
            let in_class = where_.kind == ScopeKind::Class && !qualified;
            if in_class && member {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"a constexpr non-static data member"),
                ));
            } else if in_class && !initialized {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a constexpr static data member declared without an initializer",
                    ),
                ));
            } else if !in_class && !definition {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a constexpr variable declaration that is not a definition",
                    ),
                ));
            }
        }
        Ok(())
    }
    pub(in super::super) fn earlier_variable(
        &self,
        s: &Specifiers<'a>,
        name: &DeclaredName<'a>,
        where_: ArenaNode<'a, Scope>,
        (qualified, initialized, definition): (bool, bool, &mut bool),
        location: u32,
        c_visible: Option<ArenaNode<'a, Binding>>,
    ) -> Result<Option<ArenaNode<'a, VariableEntity>>, AnalyzerFailure> {
        let where_ref = where_.as_ref();
        let mut variable: Option<ArenaNode<'a, VariableEntity>> = None;
        if qualified {
            let previous = crate::compat::cpp_try!(self.names_.qualified(
                where_ref,
                name.key.must(),
                LookupFilter::Ordinary,
            ));
            let Some(previous_binding) = previous
                .binding
                .filter(|binding| binding.kind == BindingKind::Variable)
            else {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"qualified definition does not match a declaration",
                    ),
                ));
            };
            if s.is_static && where_ref.kind == ScopeKind::Class {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"static on a static data member's definition outside its class",
                    ),
                ));
            }
            let found_var = previous_binding
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<VariableEntity>();
            if found_var.as_ref().member.get() {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"an out-of-class definition names a non-static data member",
                    ),
                ));
            }
            if self.explicit_specialization_.get() && Self::instance_class(Some(where_ref)) {
                *definition = crate::compat::cpp_try!(self.explicit_variable_specialization(
                    found_var,
                    initialized,
                    location,
                ));
            }
            variable = Some(found_var);
        } else if self.explicit_specialization_.get() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"an explicit specialization of a variable is not supported",
                ),
            ));
        } else {
            let entry = self.names_.find(where_ref, name.key.must());
            if let Some(entry) = entry {
                if let Some(value) = entry.value {
                    if value.kind != BindingKind::Variable || where_ref.kind == ScopeKind::Class {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"redeclaration of a name in the same scope",
                            ),
                        ));
                    }
                    let found_var = value
                        .get_same_link(|b| &b.entity)
                        .must()
                        .cast::<VariableEntity>();
                    let found_ref = found_var.as_ref();
                    if where_ref.kind != ScopeKind::Namespace
                        && (!s.is_extern
                            || !((found_ref.base.owner.ptr() == where_.as_ptr()
                                && found_ref.is_extern.get())
                                || ptr::eq(
                                    found_ref.base.owner.ptr(),
                                    Self::enclosing_namespace(where_ref),
                                )))
                    {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"redeclaration of a name in the same scope",
                            ),
                        ));
                    }
                    variable = Some(found_var);
                }
                if let Some(ty) = entry.r#type
                    && (ty.kind != BindingKind::Type
                        || (IsClassTemplate(Some(ty.as_ref()))
                            && ty.entity.ptr() != where_ref.entity.ptr()))
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"variable name conflicts with an earlier declaration",
                        ),
                    ));
                }
                if let Some(ty) = entry.r#type
                    && ty.entity.get().must().kind() == EntityKind::TemplateParameter
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"variable name conflicts with a template parameter",
                        ),
                    ));
                }
            }
        }
        if variable.is_none() && where_ref.kind == ScopeKind::Block && s.is_extern {
            if let Some(visible_binding) = c_visible
                && visible_binding.kind == BindingKind::Variable
            {
                let visible = visible_binding
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<VariableEntity>();
                let visible_ref = visible.as_ref();
                if visible_ref.is_extern.get()
                    || visible_ref.base.owner.get().must().kind == ScopeKind::Namespace
                {
                    return Ok(Some(visible));
                }
            }
            let space = Self::enclosing_namespace(where_ref);
            let outer = self.names_.find(space, name.key.must());
            if let Some(value) = outer.and_then(|outer| outer.value)
                && value.kind == BindingKind::Variable
                && let Some(entity) = value.get_same_link(|b| &b.entity)
                && ptr::eq(entity.owner.ptr(), space)
            {
                variable = Some(entity.cast::<VariableEntity>());
            }
        }
        if variable.is_none()
            && self.c_source_.get()
            && (where_ref.kind == ScopeKind::Namespace
                || (where_ref.kind == ScopeKind::Block && s.is_extern))
            && let Some(index) = self.c_variable_linkage(name.key)
        {
            variable = Some(self.c_variable_linkages_.at(index).variable);
        }
        Ok(variable)
    }
    pub(in super::super) fn new_variable(
        &self,
        s: &Specifiers<'a>,
        (asm_label, name): (Option<BorrowedCStr<'a>>, &DeclaredName<'a>),
        where_: ArenaNode<'a, Scope>,
        ty: &'a Type,
        super::VariableStorage {
            is_extern,
            member,
            initialized,
        }: super::VariableStorage,
        (location, structured_binding): (u32, bool),
    ) -> Result<Option<ArenaNode<'a, VariableEntity>>, AnalyzerFailure> {
        let where_ref = where_.as_ref();
        let c_block_extern =
            self.c_source_.get() && is_extern && where_ref.kind == ScopeKind::Block;
        let owner = if c_block_extern {
            Self::enclosing_namespace_node(where_)
        } else {
            where_
        };
        let variable = if structured_binding {
            let binding = crate::compat::cpp_try!(
                self.new_entity_node::<super::super::binding_records_h::BindingEntity>(
                    EntityKind::Variable,
                    name.key,
                    Some(where_),
                    Some(ty),
                )
            );
            binding.upcast()
        } else {
            let variable = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                name.key,
                Some(owner),
                Some(ty),
            ));
            variable
        };
        let variable_ref = variable.as_ref();
        if let Some(asm_label) = asm_label {
            use super::super::asm_model_h::{Register, RegisterBank};
            use super::super::asm_registers_h::{parse_aarch64_register, parse_register};
            use super::super::assembly_packet_h::fixed_register;
            use super::super::target_model_h::{Architecture, describe};

            let architecture = describe(self.types_.target()).architecture;
            let arm = architecture == Architecture::AArch64;
            if s.is_register
                && where_ref.kind == ScopeKind::Block
                && (architecture == Architecture::X86_64 || arm)
            {
                let reg_name = asm_label.as_c_str().to_bytes();
                let mut reg = Register::default();
                let valid = if arm {
                    parse_aarch64_register(reg_name, reg_name.len(), &mut reg)
                } else {
                    parse_register(reg_name, reg_name.len(), &mut reg)
                };
                if !valid
                    || match reg.bank {
                        RegisterBank::Gpr if arm => reg.number == 29 || reg.number > 30,
                        RegisterBank::Gpr => reg.number >= 16,
                        bank => bank != RegisterBank::Vector,
                    }
                    || reg.offset != 0
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(if arm {
                            c"invalid AArch64 register for a local assembly operand"
                        } else {
                            c"invalid x86-64 register for a local assembly operand"
                        }),
                    ));
                }
                variable_ref.set_asm_register(fixed_register(&reg));
            } else {
                crate::compat::cpp_try!(
                    self.graph_
                        .set_asm_label(variable.as_ptr().cast(), asm_label)
                );
            }
        }
        variable_ref.is_extern.set(is_extern);
        variable_ref.is_static.set(s.is_static);
        variable_ref.base.flags()[C_REGISTER_STORAGE].set(self.c_source_.get() && s.is_register);
        if variable_ref.base.flags()[C_REGISTER_STORAGE].get()
            && where_ref.kind == ScopeKind::Namespace
        {
            use super::super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
            use super::super::target_model_h::{Architecture, data_layout, describe};

            let target = self.types_.target();
            let architecture = describe(target).architecture;
            let stack = if let Some(asm_label) = asm_label {
                let reg = asm_label.as_c_str().to_bytes();
                let reg = reg.strip_prefix(b"%").unwrap_or(reg);
                (architecture == Architecture::X86_64 && reg == b"rsp")
                    || (architecture == Architecture::I386 && reg == b"esp")
                    || (architecture == Architecture::AArch64 && reg == b"sp")
            } else {
                false
            };
            let mut kind = IntegralKind::new(0, false, false, false);
            if !stack
                || initialized
                || ty.cv & super::super::semantic_types_h::kAtomic != 0
                || (!ty.is_reference()
                    && ty.kind != TypeKind::Pointer
                    && (!IntegralKindOf(ty, &mut kind)
                        || kind.bits != u32::from(data_layout(target).pointer_bytes) * 8))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"file-scope register variables require an uninitialized native stack pointer type",
                    ),
                ));
            }
            let message = c"a file-scope register declaration is a GNU C extension";
            if !self.c_explicit_extension_.get()
                && let Some(positions) = self.positions_.get()
                && !crate::compat::cpp_try!(positions.allow_gnu_c_extension(location, message))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(message),
                ));
            }
            variable_ref.c_stack_pointer().set(true);
        }
        variable_ref.member.set(member);
        variable_ref.is_thread_local().set(s.is_thread_local);
        variable_ref.is_inline().set(
            self.hosted_.get()
                && (s.is_inline
                    || (self.cxx17_.get()
                        && s.is_constexpr
                        && where_ref.kind == ScopeKind::Class
                        && s.is_static))
                && (where_ref.kind == ScopeKind::Namespace
                    || (where_ref.kind == ScopeKind::Class && s.is_static)),
        );
        if where_ref.kind == ScopeKind::Block
            && !self.body_.is_null()
            && (s.is_static || s.is_thread_local)
            && let Some(key) = name.key
        {
            let earlier = crate::compat::cpp_try!(self.local_number(key.length_key().cast()));
            if earlier != 0 {
                crate::compat::cpp_try!(
                    self.graph_
                        .local_discriminators
                        .set(variable.as_ptr().cast(), earlier as u32)
                );
            }
        }
        if where_ref.kind == ScopeKind::Namespace {
            let mut object = ty;
            while object.kind == TypeKind::Array {
                object = object.element_type().must();
            }
            variable_ref.internal_linkage.set(
                s.is_static
                    || (self.c_source_.get() && s.is_constexpr)
                    || (where_ref
                        .entity
                        .get_as::<NamespaceEntity>()
                        .must()
                        .internal
                        .get()
                        && !self.c_language_.get())
                    || (!self.c_source_.get()
                        && (object.cv & kConst) != 0
                        && !is_extern
                        && !ty.is_reference()
                        && !variable_ref.is_inline().get()),
            );
            variable_ref.c_linkage.set(self.c_language_.get());
            crate::compat::cpp_try!(self.agree_block_linkage(
                variable.as_graph_ref().upcast(),
                variable_ref.c_linkage.get(),
                variable_ref.internal_linkage.get(),
                location,
            ));
        } else if where_ref.kind == ScopeKind::Block && is_extern {
            variable_ref.c_linkage.set(c_block_extern);
            crate::compat::cpp_try!(self.agree_block_linkage(
                variable.as_graph_ref().upcast(),
                self.c_language_.get(),
                false,
                location,
            ));
            crate::compat::cpp_try!(self.note_block_linkage(
                variable.as_graph_ref().upcast(),
                where_ref,
                self.c_language_.get(),
            ));
        }
        if member
            && let Some(owner) = where_
                .get_same_link(|s| &s.entity)
                .and_then(ArenaNode::downcast::<ClassEntity>)
        {
            crate::compat::cpp_try!(self.add_data_member(
                owner,
                variable.upcast(),
                0,
                false,
                location,
                s.quiet_c_extensions,
            ));
            let owner_ref = owner.as_ref();
            let current_access = self.current_access_.get();
            owner_ref.non_pod.set(
                owner_ref.non_pod.get()
                    || current_access != super::super::token_kind_h::TokenKind::KW_PUBLIC
                    || initialized
                    || ty.is_reference(),
            );
            owner_ref.not_aggregate.set(
                owner_ref.not_aggregate.get()
                    || current_access != super::super::token_kind_h::TokenKind::KW_PUBLIC
                    || (initialized && !self.cxx14_.get()),
            );
            owner_ref
                .members_initialized
                .set(owner_ref.members_initialized.get() || initialized);
        }
        Ok(Some(variable))
    }
    pub(in super::super) fn note_block_linkage(
        &self,
        entity: GraphRef<'a, Entity>,
        block: &'a Scope,
        c_linkage: bool,
    ) -> Result<(), AnalyzerFailure> {
        let newest = self.block_linkage_index_.find(entity.name.get().cast());
        crate::compat::cpp_try!(self.block_linkages_.push(
            super::super::analyzer_h::BlockLinkage {
                space: Self::enclosing_namespace(block),
                entity,
                c_linkage,
                next: if newest == PointerMap::kMissing {
                    0
                } else {
                    newest
                },
            }
        ));
        crate::compat::cpp_try!(
            self.block_linkage_index_
                .set(entity.name.get().cast(), self.block_linkages_.len() as u32)
        );
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn agree_block_linkage(
        &self,
        entity: GraphRef<'a, Entity>,
        c_linkage: bool,
        internal: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if self.block_linkages_.is_empty() {
            return Ok(());
        }
        let mut space = entity.owner.get().must();
        if space.kind != ScopeKind::Namespace {
            space = Self::enclosing_namespace(space);
        }
        let newest = self.block_linkage_index_.find(entity.name.get().cast());
        let mut i = if newest == PointerMap::kMissing {
            0
        } else {
            newest
        };
        while i != 0 {
            let record = self.block_linkages_.at(i.wrapping_sub(1) as usize);
            if ptr::eq(record.space, space) {
                let earlier = record.entity;
                if earlier.kind() != entity.kind() {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"a declaration of another kind of entity than a block-scope declaration of its name",
                        ),
                    ));
                }
                if entity.kind() == EntityKind::Function {
                    let function = entity
                        .cast::<super::super::function_records_h::FunctionEntity>()
                        .get();
                    let block = earlier
                        .cast::<super::super::function_records_h::FunctionEntity>()
                        .get();
                    let first = crate::compat::cpp_try!(
                        self.signature_of(function.base.r#type.get().must())
                    );
                    let second =
                        crate::compat::cpp_try!(self.signature_of(block.base.r#type.get().must()));
                    if !ptr::eq(first, second) {
                        i = record.next;
                        continue;
                    }
                    if function.friend_defaults.get() || block.friend_defaults.get() {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"a friend supplying defaults is not the only declaration",
                            ),
                        ));
                    }
                    if crate::compat::cpp_try!(
                        self.declared_type(function.base.r#type.get().must())
                    )
                    .element
                    .ptr()
                        != crate::compat::cpp_try!(
                            self.declared_type(block.base.r#type.get().must())
                        )
                        .element
                        .ptr()
                    {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"a declaration of a function with another type than a block-scope declaration's",
                            ),
                        ));
                    }
                } else {
                    let earlier_ty = earlier.r#type.get().must();
                    let entity_ty = entity.r#type.get().must();
                    let compatible = if self.c_source_.get() {
                        self.conversions()
                            .c_type_compatible(earlier_ty, entity_ty, false)?
                    } else {
                        CompatibleVariableTypes(earlier_ty, entity_ty)
                    };
                    if !compatible {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"a declaration of a variable with another type than a block-scope declaration's",
                            ),
                        ));
                    }
                    if earlier.cast::<VariableEntity>().is_thread_local().get()
                        != entity.cast::<VariableEntity>().is_thread_local().get()
                    {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"declarations of a variable with different thread storage duration",
                            ),
                        ));
                    }
                }
                if internal {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"an internal declaration of an entity a block-scope declaration gave external linkage",
                        ),
                    ));
                }
                if c_linkage != record.c_linkage {
                    crate::compat::cpp_try!(Self::agree_language_linkage(
                        self,
                        record.c_linkage,
                        location,
                    ));
                }
            }
            i = record.next;
        }
        Ok(())
    }
    pub(in super::super) fn agree_language_linkage(
        &self,
        c_linkage: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if c_linkage != self.c_language_.get()
            && (self.c_language_.get() || self.linkage_specified_.get())
        {
            return Err(self.error(
                location,
                super::super::analyzer_h::Message::new(
                    c"declarations of an entity with different language linkages",
                ),
            ));
        }
        Ok(())
    }
}
pub(super) fn HasDefaultArgument(clause: Option<RefNode<'_, ParameterClause>>) -> bool {
    let Some(clause) = clause else {
        return false;
    };
    for param in clause.get().parameters.as_slice() {
        if param.get().is_some_and(|p| !p.default_argument.is_null()) {
            return true;
        }
    }
    false
}
impl<'a> Analyzer<'a> {
    pub(in super::super) fn declare_declarator(
        &self,
        s: &Specifiers<'a>,
        init: RefNode<'a, InitDeclarator>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        self.declare_declarator_with_alignment(s, init, scope, location, None, None)
    }
    pub(super) fn declare_declarator_with_alignment(
        &self,
        s: &Specifiers<'a>,
        init: RefNode<'a, InitDeclarator>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        c_alignment: Option<&AlignmentRequest<'a>>,
        leading: Option<RefNode<'a, Attribute>>,
    ) -> Result<(), AnalyzerFailure> {
        let base_type = if s.deduction.is_some() {
            self.deduce_class_declaration(s, init, scope, location)?
        } else {
            s.r#type
        };
        let Some(base_type) = base_type else {
            return Ok(());
        };
        let saved_auto = self.auto_declarator_.get();
        let saved_suffix = self.placeholder_suffix_.get();
        let s_ty = s.r#type.map_or(ptr::null(), ptr::from_ref);
        self.auto_declarator_.set(
            (s_ty == self.auto_placeholder() || s_ty == self.decltype_auto_placeholder())
                && !s.is_typedef,
        );
        let init_ref = init.get();
        let init_decl = init_ref.declarator.get();
        self.placeholder_suffix_.set(if !s.is_typedef {
            OwnFunctionSuffixSafe(init_decl).map(RefNode::from_ref)
        } else {
            None
        });
        let mut info = crate::compat::cpp_try!(self.declarator(
            init_decl.map(RefNode::get),
            Some(base_type),
            scope,
            location,
            Some(s),
            super::super::analyzer_h::DeclaratorUse::Declaration,
        ));
        self.auto_declarator_.set(saved_auto);
        self.placeholder_suffix_.set(saved_suffix);
        if self.deferred_reserved_call() {
            return Ok(());
        }
        if info.name.is_none() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"declarator without a name"),
            ));
        }
        if let Some(bounds) = info.runtime_bounds {
            self.graph_
                .set_runtime_bounds(init_ref.declarator.ptr().cast(), bounds.as_ref())?;
        }
        if info.name.must().get().last_component().has_arguments
            && !s.is_typedef
            && info.r#type.must().kind != TypeKind::Function
        {
            if self.explicit_specialization_.get() {
                crate::compat::cpp_try!(self.variable_explicit_specialization(
                    s,
                    &info,
                    init_ref.initializer.get(),
                    scope,
                    info.location,
                ));
            } else if self.template_depth_.get() != 0
                && self
                    .template_scope_
                    .get()
                    .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
            {
                crate::compat::cpp_try!(self.variable_partial_specialization(
                    s,
                    &info,
                    init_ref.initializer.get(),
                    scope,
                    info.location,
                ));
            } else if self.template_depth_.get() == 0 {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(
                        c"a template-id declarator outside a specialization's declaration",
                    ),
                ));
            }
            return Ok(());
        }
        let function = !s.is_typedef && info.r#type.must().kind == TypeKind::Function;
        if function && self.c_source_.get() && scope.kind == ScopeKind::Class {
            return Err(Self::error(
                self,
                info.location,
                super::super::analyzer_h::Message::new(
                    c"a C record member cannot have function type",
                ),
            ));
        }
        if self.c_language_.get()
            && (leading.is_some()
                || init_decl.is_some_and(|d| !d.attributes.is_null() || !d.nested.is_null()))
        {
            info.overloadable =
                DeclarationAttribute(leading, init_decl, AttributeKind::Overloadable).is_some();
            if info.overloadable && !function && self.c_source_.get() {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(
                        c"the overloadable attribute requires a function",
                    ),
                ));
            }
        }
        if s.is_virtual && !function {
            return Err(Self::error(
                self,
                info.location,
                super::super::analyzer_h::Message::new(
                    c"virtual in a declaration that declares no function",
                ),
            ));
        }
        if s.is_explicit && !function {
            return Err(Self::error(
                self,
                info.location,
                super::super::analyzer_h::Message::new(
                    c"explicit in a declaration that declares no function",
                ),
            ));
        }
        if s.is_inline
            && (s.is_typedef || self.declaration_scope(scope.as_ref()).kind == ScopeKind::Block)
        {
            return Err(Self::error(
                self,
                info.location,
                super::super::analyzer_h::Message::new(
                    c"inline in a typedef or block-scope declaration",
                ),
            ));
        }
        if s.is_mutable && (s.is_typedef || info.r#type.must().kind == TypeKind::Function) {
            return Err(Self::error(
                self,
                info.location,
                super::super::analyzer_h::Message::new(
                    c"mutable in a typedef or function declaration",
                ),
            ));
        }
        if s.is_typedef {
            if info.r#type.must().layout_flags.c_variably_modified() {
                self.note_variably_modified_declaration(self.declaration_scope(scope.as_ref()));
            }
            if info.name.must().get().qualified()
                || init_ref.initializer.get().is_some()
                || info.virt_suffix.is_some()
            {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(c"invalid typedef declarator"),
                ));
            }
            if s.is_constexpr {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(c"constexpr in a typedef declaration"),
                ));
            }
            if !self.cxx17_.get()
                && Self::DeclaratorSpecifiesExceptions(init_decl.map(RefNode::get))
            {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(
                        c"an exception-specification in a typedef declaration",
                    ),
                ));
            }
            let info_ty = info.r#type.map_or(ptr::null(), ptr::from_ref);
            if info_ty == self.auto_placeholder() || info_ty == self.decltype_auto_placeholder() {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(c"typedef of auto"),
                ));
            }
            if self.c_source_.get()
                && DeclarationAttribute(leading, init_decl, AttributeKind::TransparentUnion)
                    .is_some()
            {
                info.r#type =
                    Some(self.c_transparent_union_type(info.r#type.must(), info.location)?);
            }
            crate::compat::cpp_try!(self.check_type_packs(info.r#type, info.location));
            let name = crate::compat::cpp_try!(self.declared_name(
                info.name.must().get(),
                self.declaration_scope(scope.as_ref()),
            ));
            let binding = crate::compat::cpp_try!(self.declare_typedef(
                &name,
                info.r#type.must(),
                scope,
                info.location,
                s.quiet_c_extensions,
            ))
            .must();
            if self.declaration_scope(scope.as_ref()).kind == ScopeKind::Block {
                let cppgm_binding_flag_value = self.names_.dependent_uses() != s.uses;
                crate::semantic_graph_h::Binding::set_dependent(
                    binding.as_ref(),
                    cppgm_binding_flag_value,
                );
            }
            self.arena_
                .set_ast_ref_link_graph(init, |i| &i.declared, Some(binding.as_graph_ref()));
            return Ok(());
        }
        self.declare_value_declarator(s, (init, init_decl), scope, info, function, c_alignment)
    }

    fn declare_value_declarator(
        &self,
        s: &Specifiers<'a>,
        (init, init_decl): (RefNode<'a, InitDeclarator>, Option<RefNode<'a, Declarator>>),
        scope: ArenaNode<'a, Scope>,
        mut info: DeclaratorInfo<'a>,
        function: bool,
        c_alignment: Option<&AlignmentRequest<'a>>,
    ) -> Result<(), AnalyzerFailure> {
        let init_ref = init.get();
        let initializing_static = self.cxx20_.get()
            && !function
            && init_ref.initializer.get().is_some()
            && (s.is_static || s.is_thread_local)
            && self.body_field(|body| &body.coroutine).flatten().is_some()
            && self.declaration_scope(scope.as_ref()).kind == ScopeKind::Block;
        let saved_static_local = if initializing_static {
            self.body_field(|body| &body.static_local_initializer)
                .unwrap_or(false)
        } else {
            false
        };
        let _restore_initializer = RestoreInitializer {
            analyzer: self,
            active: initializing_static,
            saved: saved_static_local,
        };
        if initializing_static {
            self.set_body_field(|body| &mut body.static_local_initializer, true);
        }
        let declared_auto =
            if info.r#type.must().kind != TypeKind::Function && self.holds_auto(info.r#type) {
                info.r#type
            } else {
                None
            };
        if declared_auto.is_some() {
            if self.declaration_scope(scope.as_ref()).kind == ScopeKind::Class && !s.is_static {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(
                        c"auto in a non-static data member's declaration",
                    ),
                ));
            }
            info.r#type = crate::compat::cpp_try!(self.deduced_type(
                s,
                info.r#type.must(),
                init_ref.initializer.get(),
                None,
                scope,
                info.location,
                false,
            ));
            if self.deferred_reserved_call() {
                return Ok(());
            }
        }
        if info.r#type.must().kind == TypeKind::Function {
            let initializer = init_ref.initializer.get();
            let deleted = initializer.is_some_and(|init| init.kind == InitializerKind::Delete);
            let defaulted = initializer.is_some_and(|init| init.kind == InitializerKind::Default);
            let (binding, function) = crate::compat::cpp_try!(self.declare_function(
                s,
                &info,
                scope,
                defaulted,
                info.location,
                deleted,
            ))
            .must();
            if self.semantic() && self.template_depth_.get() == 0 {
                crate::compat::cpp_try!(self.pure_specifier(
                    function,
                    initializer,
                    self.declaration_scope(scope.as_ref()).kind == ScopeKind::Class
                        && !s.is_friend
                        && info.qualifier.is_none(),
                    info.location,
                ));
            }
            self.note_user_provided(function.as_ref(), initializer);
            if defaulted {
                crate::compat::cpp_try!(self.default_definition(
                    function,
                    info.qualifier.is_none(),
                    info.location,
                ));
            }
            self.arena_
                .set_ast_ref_link_graph(init, |i| &i.declared, Some(binding.as_graph_ref()));
            return Ok(());
        }
        if self.c_source_.get() && s.is_register {
            let home = self.declaration_scope(scope.as_ref()).kind;
            let explicit_asm = home == ScopeKind::Namespace
                && info.asm_label.is_some()
                && (!self.c_pedantic_.get() || s.quiet_c_extensions);
            if home != ScopeKind::Block && !explicit_asm {
                return Err(Self::error(
                    self,
                    info.location,
                    super::super::analyzer_h::Message::new(
                        c"register storage requires a block-scope object or parameter",
                    ),
                ));
            }
        }
        let declared = crate::compat::cpp_try!(self.declare_variable_with_alignment(
            s,
            &info,
            init_ref.initializer.get(),
            scope,
            info.location,
            (false, c_alignment),
        ))
        .must();
        self.arena_
            .set_ast_ref_link_graph(init, |i| &i.declared, Some(declared.as_graph_ref()));
        let declared_entity_node = declared.get_same_link(|b| &b.entity);
        if let Some(declared_auto) = declared_auto
            && self.template_depth_.get() != 0
            && self.dependent_type(info.r#type.must())
            && let Some(entity) = declared_entity_node
            && let Some(var_node) = entity.downcast::<VariableEntity>()
            && let Some(facts_node) = var_node.get_same_link(|v| &v.templ)
            && !facts_node.as_ref().head.is_null()
        {
            facts_node.set_link_ref(|f| &f.auto_type, Some(declared_auto));
            facts_node.as_ref().auto_cv.set(s.cv);
            crate::compat::cpp_try!(
                self.note_placeholder_constraint(facts_node.as_ptr().cast(), s.type_specifier)
            );
        }
        if !self.semantic() {
            return Ok(());
        }
        let declared_entity = declared_entity_node.must().as_graph_ref();
        crate::compat::cpp_try!(self.note_nothrow_target(
            declared_entity,
            info.r#type.must(),
            init_decl,
            Some(scope),
        ));
        if init_ref.initializer.get().is_some()
            && self.template_depth_.get() == 0
            && self.nothrow_targets_.find(declared_entity.as_ptr().cast()) != PointerMap::kMissing
        {
            crate::compat::cpp_try!(self.check_nothrow_initializer(init_ref.initializer.get()));
        }
        Ok(())
    }
}
