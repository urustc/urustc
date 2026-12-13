use super::*;
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn substitute_function(
        &self,
        r#type: &'a Type,
        substitution: &Substitution<'_, 'a>,
        leading: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let mut result = if leading {
            crate::compat::cpp_try!(self.substitute(r#type.element_type(), substitution))
        } else {
            None
        };
        if leading && result.is_none() {
            return Ok(None);
        }
        let mut parameters = TypeList::new();
        for &param in r#type.param_list() {
            let before = parameters.len();
            crate::compat::cpp_try!(self.substitute_list(
                &[Some(param)],
                substitution,
                &mut parameters,
            ));
            if parameters.as_slice()[before..].iter().any(Option::is_none) {
                return Ok(None);
            }
        }
        if !leading {
            result = crate::compat::cpp_try!(self.substitute(r#type.element_type(), substitution));
        }
        let Some(result) = result else {
            return Ok(None);
        };
        let param_slice = req(all_some_refs(parameters.as_slice()));
        let void_type = self.types_.fundamental(FundamentalType::Void);
        let storage_half = self.types_.fundamental(FundamentalType::StorageHalf);
        let mut invalid = result.kind == TypeKind::Function
            || result.kind == TypeKind::Array
            || ptr::from_ref(result.unqualified_type()) == storage_half;
        for &parameter in param_slice {
            let unqual = ptr::from_ref(parameter.unqualified_type());
            invalid = invalid || unqual == void_type || unqual == storage_half;
        }
        if invalid {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                0,
                super::super::analyzer_h::Message::new(
                    c"a function type returning an array or function, with a void parameter, or using __fp16 by value"
                ),
                false,
            ));
            return Ok(None);
        }
        let exception = if let Some(owner) = r#type.owner.borrow() {
            let Some(exception) =
                crate::compat::cpp_try!(self.substitute(Some(owner), substitution))
            else {
                return Ok(None);
            };
            Some(exception)
        } else {
            None
        };
        Ok(Some(crate::compat::cpp_try!(
            self.types_.function_with_exception(
                result,
                param_slice,
                r#type.variadic,
                r#type.function_cv,
                r#type.r#ref,
                exception,
            )
        )))
    }
    #[inline(never)]
    pub(in super::super) fn substitute_member(
        &self,
        r#type: &'a Type,
        substitution: &Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, 0));
        let entity = r#type.entity.handle().must();
        // The name is only read here, as in the C++: an unnamed member class
        // or enumeration has none and returns below before any use of it.
        let name = entity.get().name.borrow();
        let enclosing = if r#type.kind == TypeKind::TemplateParameter {
            entity
                .cast::<TemplateParameterEntity>()
                .get()
                .qualifier
                .get()
        } else {
            entity
                .get()
                .owner
                .get()
                .and_then(|s| s.entity.get())
                .and_then(|e| e.r#type.get())
        };
        let substituted = crate::compat::cpp_try!(self.substitute(enclosing, substitution));
        if substituted.map(ptr::from_ref) == enclosing.map(ptr::from_ref) {
            return Ok(Some(r#type));
        }
        let Some(substituted) = substituted else {
            return Ok(None);
        };
        if self.dependent_type(substituted) {
            if r#type.kind == TypeKind::TemplateParameter {
                let member =
                    crate::compat::cpp_try!(self.dependent_member(substituted, name.must()));
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(member, r#type.cv)
                )));
            }
            return Ok(Some(r#type));
        }
        let cls = substituted.unqualified_type().class_entity();
        let defining = cls.is_some_and(|c| !c.complete.get() && !c.scope.is_null());
        if defining {
            self.incomplete_classes_seen_
                .set(self.incomplete_classes_seen_.get().wrapping_add(1));
        }
        let Some(cls) = cls else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                0,
                super::super::analyzer_h::Message::new(
                    c"a dependent name's qualifier is not a complete class"
                ),
                false,
            ));
            return Ok(None);
        };
        if !defining && !crate::compat::cpp_try!(self.require_complete(Some(cls))) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                0,
                super::super::analyzer_h::Message::new(
                    c"a dependent name's qualifier is not a complete class"
                ),
                true,
            ));
            return Ok(None);
        }
        let found = crate::compat::cpp_try!(self.names_.qualified(
            cls.scope.get().must(),
            name.must(),
            if r#type.kind == TypeKind::TemplateParameter {
                LookupFilter::Ordinary
            } else {
                LookupFilter::Elaborated
            },
        ));
        let Some(binding) = found.binding.filter(|binding| {
            !found.ambiguous
                && (binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias)
        }) else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                0,
                super::super::analyzer_h::Message::new(if found.ambiguous {
                    c"an ambiguous dependent name"
                } else {
                    c"a dependent name does not name a type in its instantiated qualifier"
                }),
                false,
            ));
            return Ok(None);
        };
        let binding_ref = binding.as_ref();
        if r#type.kind == TypeKind::TemplateParameter
            && !crate::compat::cpp_try!(self.check_template_name_type(binding_ref, 0))
        {
            return Ok(None);
        }
        if self.soft_substitution_.get() != 0
            && let Some(context) = self.substitution_context_.get()
            && !(binding_ref.access.get() == Access::Public
                && binding_ref.declared_in.ptr() == cls.scope.ptr())
        {
            crate::compat::cpp_try!(self.check_access_in_context(
                Some(binding_ref),
                Some(cls),
                None,
                context,
                0,
            ));
            if self.failed() {
                return Ok(None);
            }
        }
        let member = crate::compat::cpp_try!(self.binding_type(binding_ref, 0)).must();
        Ok(Some(crate::compat::cpp_try!(
            self.types_.qualified(member, r#type.cv)
        )))
    }
    #[inline(never)]
    pub(in super::super) fn at_least_as_specialized(
        &self,
        first: &'a FunctionEntity,
        second: &'a FunctionEntity,
        arguments: u32,
        form: Ordering,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::analyzer_keys_h::FunctionOrderKey;
        let (Some(head), Some(other)) = (head_of(first), head_of(second)) else {
            return Ok(false);
        };
        if other.parameter_count() == 0 {
            return Ok(false);
        }
        let key = FunctionOrderKey {
            first: ptr::from_ref(first),
            second: ptr::from_ref(second),
            first_type: first.base.r#type.ptr(),
            second_type: second.base.r#type.ptr(),
            first_head: ptr::from_ref(head).cast(),
            second_head: ptr::from_ref(other).cast(),
            access: if self.soft_substitution_.get() != 0 {
                self.substitution_context_
                    .get()
                    .map_or(ptr::null(), SubstitutionContext::entity_ptr)
            } else {
                ptr::null()
            },
            arguments,
            element: self.deduced_element_.get(),
            form: form.0,
        };
        if let Some(known) = self.function_orderings_.find(&key) {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.graph_
                    .function_order_reuses
                    .set(self.graph_.function_order_reuses.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.graph_
                    .function_order_reuses
                    .update(|mut counter| *counter.pre_increment());
            }
            return Ok(known);
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .function_order_builds
                .set(self.graph_.function_order_builds.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .function_order_builds
                .update(|mut counter| *counter.pre_increment());
        }
        let incomplete = self.incomplete_classes_seen_.get();
        let result =
            crate::compat::cpp_try!(self.compute_function_order(first, second, arguments, form));
        if !self.failed()
            && self.incomplete_classes_seen_.get() == incomplete
            && !self.function_orderings_.contains(&key)
        {
            crate::compat::cpp_try!(self.function_orderings_.insert(&key, &result));
        }
        Ok(result)
    }
    pub(in super::super) fn compute_function_order(
        &self,
        first: &'a FunctionEntity,
        second: &'a FunctionEntity,
        arguments: u32,
        form: Ordering,
    ) -> Result<bool, AnalyzerFailure> {
        let (Some(head), Some(other)) = (head_of(first), head_of(second)) else {
            return Ok(false);
        };
        if other.parameter_count() == 0 {
            return Ok(false);
        }
        self.ordering_template_defaults_
            .with_frame(TypeList::new(), || {
                let mut unique = crate::compat::cpp_try!(TypeList::try_with_len(
                    head.parameter_count() as usize,
                    None
                ));
                for (i, (slot, &param)) in unique
                    .as_mut_slice()
                    .iter_mut()
                    .zip(head.parameter_list().iter())
                    .enumerate()
                {
                    *slot = Some(crate::compat::cpp_try!(
                        self.synthesized_argument(param, i as u32)
                    ));
                }
                let substitution = Self::substitution_of(head, unique.as_slice());
                if form == Ordering::FunctionType {
                    return self.function_type_at_least_as_specialized(
                        first,
                        second,
                        &substitution,
                    );
                }
                let inserting = form == Ordering::CallInserting
                    && NonstaticMember(first) != NonstaticMember(second);
                let from_inserted = inserting && NonstaticMember(first);
                let to_inserted = inserting && NonstaticMember(second);
                let from = first.base.r#type.get().must();
                let to = second.base.r#type.get().must().canonical_type();
                let from_pack = from
                    .param_list()
                    .last()
                    .is_some_and(|ty| ty.kind == TypeKind::Expansion);
                let to_pack = to
                    .param_list()
                    .last()
                    .is_some_and(|ty| ty.kind == TypeKind::Expansion);
                let from_fixed = from
                    .param_count()
                    .wrapping_sub(u32::from(from_pack))
                    .wrapping_add(u32::from(from_inserted));
                let to_fixed = to
                    .param_count()
                    .wrapping_sub(u32::from(to_pack))
                    .wrapping_add(u32::from(to_inserted));
                let depth = u32::from(other.parameter_list()[0].depth.get());
                let mut deduced = crate::compat::cpp_try!(TypeList::try_with_len(
                    other.parameter_count() as usize,
                    None
                ));
                let mut packed = TypeList::new();
                let mut compared = TypeList::new();
                for i in 0..arguments {
                    if i >= from_fixed && !from_pack {
                        break;
                    }
                    if i >= to_fixed && !to_pack {
                        break;
                    }
                    let a_from_pack = i >= from_fixed;
                    let parameter = crate::compat::cpp_try!(self.ordering_parameter(
                        first,
                        if a_from_pack { from_fixed } else { i },
                        from_inserted,
                    ))
                    .must();
                    let substituted = crate::compat::cpp_try!(self.substitute(
                        if a_from_pack {
                            parameter.element_type()
                        } else {
                            Some(parameter)
                        },
                        &substitution,
                    ))
                    .must();
                    let given =
                        crate::compat::cpp_try!(self.types_.adjusted_parameter(substituted));
                    let a = if given.is_reference() {
                        given.element_type().must()
                    } else {
                        given
                    };
                    if i >= to_fixed {
                        let ordered = crate::compat::cpp_try!(self.ordering_type(a));
                        crate::compat::cpp_try!(packed.push(Some(ordered)));
                        continue;
                    }
                    if a_from_pack {
                        return Ok(false);
                    }
                    let parameter =
                        crate::compat::cpp_try!(self.ordering_parameter(second, i, to_inserted))
                            .must();
                    let adjusted =
                        crate::compat::cpp_try!(self.types_.adjusted_parameter(parameter));
                    let p = if adjusted.is_reference() {
                        adjusted.element_type().must()
                    } else {
                        adjusted
                    };
                    let ordered_p = crate::compat::cpp_try!(self.ordering_type(p));
                    let ordered_a = crate::compat::cpp_try!(self.ordering_type(a));
                    if !crate::compat::cpp_try!(self.deduce_type(
                        ordered_p,
                        ordered_a,
                        depth,
                        &mut deduced,
                        false,
                    )) {
                        return Ok(false);
                    }
                    crate::compat::cpp_try!(compared.push(Some(p)));
                }
                let deduced_slice = deduced.as_slice();
                if Undeduced(other, deduced_slice) {
                    for &item in compared.as_slice() {
                        if NamesUndeduced(item, depth, deduced_slice, 0) {
                            return Ok(false);
                        }
                    }
                }
                if packed.is_empty() {
                    return Ok(true);
                }
                let pattern = crate::compat::cpp_try!(
                    self.types_
                        .adjusted_parameter(to.param_list().last().must().element_type().must(),)
                );
                let pattern = if pattern.is_reference() {
                    pattern.element_type().must()
                } else {
                    pattern
                };
                let pattern = crate::compat::cpp_try!(self.ordering_type(pattern));
                self.deduce_pack_types(pattern, packed.as_slice(), depth, &mut deduced)
            })
    }
    #[inline(never)]
    pub(in super::super) fn function_type_at_least_as_specialized(
        &self,
        first: &'a FunctionEntity,
        second: &'a FunctionEntity,
        substitution: &Substitution<'_, 'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let from = first.base.r#type.get().must();
        let to = second.base.r#type.get().must().canonical_type();
        let to_pack = to
            .param_list()
            .last()
            .is_some_and(|last| last.kind == TypeKind::Expansion);
        let mut given = SmallList::<&'a Type, 8>::new();
        let from_params = from.param_list();
        for (i, &parameter) in from_params.iter().enumerate() {
            if parameter.kind == TypeKind::Expansion
                && i.wrapping_add(1) == from_params.len()
                && i >= to.param_count() as usize
                && !to_pack
            {
                break;
            }
            let Some(substituted) = crate::compat::cpp_try!(self.substitute(
                if parameter.kind == TypeKind::Expansion {
                    parameter.element_type()
                } else {
                    Some(parameter)
                },
                substitution,
            )) else {
                return Ok(false);
            };
            let entry = if parameter.kind == TypeKind::Expansion {
                crate::compat::cpp_try!(self.types_.expansion(substituted))
            } else {
                substituted
            };
            crate::compat::cpp_try!(given.push(entry));
        }
        let void_type = self.types_.fundamental_ref(FundamentalType::Void).must();
        let a = crate::compat::cpp_try!(self.types_.function(
            void_type,
            given.as_slice(),
            from.variadic,
            from.function_cv,
            from.r#ref,
        ));
        let p = crate::compat::cpp_try!(self.types_.function(
            void_type,
            to.param_list(),
            to.variadic,
            to.function_cv,
            to.r#ref,
        ));
        let other = head_of(second).must();
        let depth = u32::from(other.parameter_list()[0].depth.get());
        let mut deduced = crate::compat::cpp_try!(TypeList::try_with_len(
            other.parameter_count() as usize,
            None
        ));
        if !crate::compat::cpp_try!(self.deduce_type(p, a, depth, &mut deduced, false)) {
            return Ok(false);
        }
        if Self::names_placeholder(from.element_type(), 0)
            || Self::names_placeholder(to.element_type(), 0)
        {
            return Ok(true);
        }
        let Some(result) =
            crate::compat::cpp_try!(self.substitute(from.element_type(), substitution))
        else {
            return Ok(false);
        };
        self.deduce_type(to.element_type().must(), result, depth, &mut deduced, false)
    }
    pub(in super::super) fn result_at_least_as_specialized(
        &self,
        first: &'a FunctionEntity,
        second: &'a FunctionEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let (Some(head), Some(other)) = (head_of(first), head_of(second)) else {
            return Ok(false);
        };
        if other.parameter_count() == 0 {
            return Ok(false);
        }
        let mut unique = crate::compat::cpp_try!(TypeList::try_with_len(
            head.parameter_count() as usize,
            None
        ));
        for (i, (slot, &param)) in unique
            .as_mut_slice()
            .iter_mut()
            .zip(head.parameter_list().iter())
            .enumerate()
        {
            *slot = Some(crate::compat::cpp_try!(
                self.synthesized_argument(param, i as u32)
            ));
        }
        let substitution = Self::substitution_of(head, unique.as_slice());
        let Some(a) = crate::compat::cpp_try!(
            self.substitute(first.base.r#type.get().must().element_type(), &substitution,)
        ) else {
            return Ok(false);
        };
        let a = a.canonical_type();
        let p = second
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let mut deduced = crate::compat::cpp_try!(TypeList::try_with_len(
            other.parameter_count() as usize,
            None
        ));
        let p = crate::compat::cpp_try!(self.ordering_type(if p.is_reference() {
            p.element_type().must()
        } else {
            p
        }));
        let a = crate::compat::cpp_try!(self.ordering_type(if a.is_reference() {
            a.element_type().must()
        } else {
            a
        }));
        self.deduce_type(
            p,
            a,
            u32::from(other.parameter_list()[0].depth.get()),
            &mut deduced,
            false,
        )
    }
    pub(in super::super) fn conversion_template_order(
        &self,
        first: &'a FunctionEntity,
        second: &'a FunctionEntity,
    ) -> Result<i32, AnalyzerFailure> {
        let forward = crate::compat::cpp_try!(self.result_at_least_as_specialized(first, second));
        let backward = crate::compat::cpp_try!(self.result_at_least_as_specialized(second, first));
        if forward != backward {
            return Ok(if forward { 1 } else { -1 });
        }
        let p = first
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let q = second
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        if !forward || !p.is_reference() || !q.is_reference() {
            return Ok(0);
        }
        if p.kind != q.kind {
            return Ok(if p.kind == TypeKind::LValueReference {
                1
            } else {
                -1
            });
        }
        let pcv = ReferredCv(p);
        let qcv = ReferredCv(q);
        if pcv == qcv {
            return Ok(0);
        }
        Ok(if (pcv & qcv) == qcv {
            1
        } else if (pcv & qcv) == pcv {
            -1
        } else {
            0
        })
    }
    pub(in super::super) fn deduce_from_base(
        &self,
        p: &'a Type,
        a: &'a Type,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(cls) = a.unqualified_type().class_entity() else {
            return Ok(false);
        };
        if p.unqualified_type().kind != TypeKind::Class
            || !self.dependent_type(p)
            || !crate::compat::cpp_try!(self.require_complete(Some(cls)))
        {
            return Ok(false);
        }
        let mut found = TypeList::new();
        let mut unique = true;
        let visit = self.conversions().new_visit();
        let mut pending = SmallList::<&'a ClassEntity, 8>::new();
        crate::compat::cpp_try!(pending.push(cls));
        while let Some(current) = pending.pop() {
            let mut base = current.bases.get();
            while let Some(edge) = base {
                let base_class = edge.class();
                if base_class.derivation_visit.get() == visit {
                    base = edge.next.get();
                    continue;
                }
                base_class.derivation_visit.set(visit);
                {
                    let mut trial = crate::compat::cpp_try!(arguments.try_clone());
                    if crate::compat::cpp_try!(self.deduce_class(
                        p.unqualified_type(),
                        base_class.base.r#type.get().must(),
                        depth,
                        &mut trial,
                    )) {
                        if !found.is_empty()
                            && !type_lists_equal(found.as_slice(), trial.as_slice())
                        {
                            unique = false;
                        }
                        crate::compat::cpp_try!(found.try_clone_from(&trial));
                    } else {
                        crate::compat::cpp_try!(pending.push(base_class));
                    }
                }
                base = edge.next.get();
            }
        }
        if found.is_empty() || !unique {
            return Ok(false);
        }
        crate::compat::cpp_try!(arguments.try_clone_from(&found));
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn deduce_argument(
        &self,
        mut p: &'a Type,
        mut a: &'a Type,
        category: ValueCategory,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if p.is_reference() {
            let p_elem = req(p.element_type());
            let forwarding = p.kind == TypeKind::RValueReference
                && p_elem.cv == 0
                && p_elem.kind == TypeKind::TemplateParameter;
            if forwarding && category == ValueCategory::LValue {
                a = crate::compat::cpp_try!(self.types_.reference(a, false));
            }
            p = p_elem;
            return Ok(
                crate::compat::cpp_try!(self.deduce_type(p, a, depth, arguments, true))
                    || crate::compat::cpp_try!(self.deduce_from_base(p, a, depth, arguments)),
            );
        }
        if a.kind == TypeKind::Array {
            a = crate::compat::cpp_try!(self.types_.pointer(req(a.element_type())));
        } else if a.kind == TypeKind::Function {
            a = crate::compat::cpp_try!(self.types_.pointer(a));
        } else {
            a = a.unqualified_type();
        }
        let p_unqual = p.unqualified_type();
        if p_unqual.kind == TypeKind::Pointer
            && a.kind == TypeKind::Pointer
            && let Some(p_elem) = p_unqual.element_type()
            && p_elem.kind == TypeKind::Function
            && p_elem.owner.is_null()
            && let Some(function) = a.element_type()
            && function.is_nothrow_function()
        {
            let ty = crate::compat::cpp_try!(self.types_.function(
                req(function.element_type()),
                function.param_list(),
                function.variadic,
                function.function_cv,
                function.r#ref,
            ));
            a = crate::compat::cpp_try!(self.types_.pointer(ty));
        }
        Ok(
            crate::compat::cpp_try!(self.deduce_type(p_unqual, a, depth, arguments, true))
                || (p_unqual.kind == TypeKind::Pointer
                    && a.kind == TypeKind::Pointer
                    && crate::compat::cpp_try!(self.deduce_from_base(
                        req(p_unqual.element_type()),
                        req(a.element_type()),
                        depth,
                        arguments,
                    )))
                || crate::compat::cpp_try!(self.deduce_from_base(p_unqual, a, depth, arguments)),
        )
    }
    #[inline(never)]
    pub(in super::super) fn deduce_overloaded(
        &self,
        p: &'a Type,
        mut functions: Option<&'a FunctionList>,
        depth: u32,
        arguments: &mut TypeList<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let mut trial = TypeList::new();
        let mut found = TypeList::new();
        let mut matched: Option<&'a FunctionEntity> = None;
        while let Some(node) = functions {
            let binding = node.binding.get().must();
            let function = binding.entity.get_as::<FunctionEntity>().must();
            if function.templated.get() {
                return Ok(());
            }
            if Binding::invisible(binding) || matched.is_some_and(|m| ptr::eq(m, function)) {
                functions = node.next.get();
                continue;
            }
            let mut a = function.base.r#type.get().must().canonical_type();
            if function.member.get() && !function.is_static.get() {
                let owner_ty = function
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must();
                a = crate::compat::cpp_try!(self.types_.member_pointer(owner_ty, a));
            }
            crate::compat::cpp_try!(trial.try_clone_from(arguments));
            if !crate::compat::cpp_try!(self.deduce_argument(
                p,
                a,
                ValueCategory::LValue,
                depth,
                &mut trial,
            )) {
                functions = node.next.get();
                continue;
            }
            if matched.is_some() {
                return Ok(());
            }
            matched = Some(function);
            crate::compat::cpp_try!(found.try_clone_from(&trial));
            functions = node.next.get();
        }
        if matched.is_some() {
            crate::compat::cpp_try!(arguments.try_clone_from(&found));
        }
        Ok(())
    }
}
