use super::*;
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn define_reference(
        &self,
        global: &mut Global,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        let list = initializer.and_then(|init| {
            if init.kind != InitializerKind::Parenthesized {
                init.get().expression.get()
            } else {
                None
            }
        });
        let array = list.is_some_and(|expression| {
            expression.kind == ExprKind::BracedInit
                && expression.get().facts.get().is_some_and(|facts| {
                    facts.r#type.get().must().kind == SemanticKind::Array
                        && facts.category()
                            == super::super::expression_facts_h::ValueCategory::PRValue
                })
        });
        let single = if array {
            list
        } else {
            initializer.and_then(SingleInitializer)
        };
        let Some(single) = single else {
            return Ok(false);
        };
        let bound = if self.has_analyzer() {
            crate::compat::cpp_try!(self.analyzer().evaluated_value(variable))
        } else {
            None
        };
        let extended = if let Some(bound) = bound
            && bound.kind() == SemanticValueKind::Pointer
            && bound.root() == RootKind::Temporary
            && bound.address_offset() == 0
        {
            bound.address_entity().as_temp()
        } else {
            None
        };
        let conversion = single.get().facts.get().must().conversion.borrow();
        let declaration = variable;
        let mut target: StaticValue<'u> = crate::compat::zeroed::zeroed();
        if array
            || conversion.is_some_and(|conversion| {
                conversion.form == super::super::expression_facts_h::ConversionForm::Reference
                    && conversion.temporary
            })
        {
            let object = if array {
                declaration.base.r#type.get().must().element_type().must()
            } else {
                conversion.must().result.borrow().must()
            };
            let mut storage = zero_global();
            let mut data = StaticData::default();
            if array {
                if declaration.is_thread_local().get()
                    || FunctionLowering::needs_destruction(object)
                {
                    return Ok(false);
                }
                let available = if let Some(extended) = extended {
                    crate::compat::cpp_try!(
                        self.constant_data(object, extended, &mut data, location,)
                    )
                } else {
                    crate::compat::cpp_try!(self.static_element(object, single, &mut data,))
                };
                if !available {
                    return Ok(false);
                }
                crate::compat::cpp_try!(self.null_member_pointers(object, &mut data));
                crate::compat::cpp_try!(PreserveStaticOffsets(
                    &mut data,
                    self.program_.pointer_type().pointer_bytes() as u8,
                ));
            } else {
                let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
                if object.unqualified_type().kind == SemanticKind::Class
                    || !crate::compat::cpp_try!(self.static_converted(
                        single,
                        object.unqualified_type(),
                        &mut value,
                        false,
                    ))
                {
                    return Ok(false);
                }
                storage.typed = true;
                storage.r#type = crate::compat::cpp_try!(self.storage_type(object));
                let mut item = zero_data_item();
                crate::compat::cpp_try!(self.static_item_value(object, &value, &mut item));
                storage.init = if item.kind == DataItemKind::Scalar {
                    GlobalInit::Constant
                } else {
                    GlobalInit::Zero
                };
                storage.constant = item.constant;
            }
            let made = match extended {
                Some(extended) => self
                    .constant_temporaries_
                    .find(ptr::from_ref(extended).cast()),
                None => PointerMap::kMissing,
            };
            let mut temporary = made;
            if made == PointerMap::kMissing {
                let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__ref_tmp__"));
                crate::compat::cpp_try!(
                    spelling.append(declaration.base.name.borrow().must().spelling_bytes())
                );
                temporary = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes(),));
                if array {
                    storage.init = GlobalInit::Data;
                    storage.first_item = self.program_.data_items_len() as u32;
                    storage.item_count = data.items.len() as u32;
                    crate::compat::cpp_try!(self.program_.insert_data_items(&data.items,));
                    let size = crate::compat::cpp_try!(self.size_of(object, location));
                    let alignment = crate::compat::cpp_try!(self.alignment_of(object, location));
                    crate::compat::cpp_try!(self.state_storage_type(
                        &mut storage,
                        size,
                        if self.object_mode_.get() && size >= 16 && alignment < 16 {
                            16
                        } else {
                            alignment
                        },
                    ));
                }
                crate::compat::cpp_try!(self.program_.declare_global(
                    temporary,
                    SymbolKind::GlobalDefinition,
                    &storage,
                ));
                self.program_
                    .set_symbol_binding(temporary as usize, SBM_INTERNAL);
                if (array || storage.init == GlobalInit::Constant)
                    && crate::compat::cpp_try!(self.readonly_object(object))
                {
                    self.program_
                        .set_symbol_storage(temporary as usize, GSM_READONLY);
                }
                crate::compat::cpp_try!(self.name_temporary(temporary));
                if let Some(extended) = extended {
                    crate::compat::cpp_try!(
                        self.constant_temporaries_
                            .set(ptr::from_ref(extended).cast(), temporary)
                    );
                }
            }
            target.kind = StaticValueKind::Address;
            target.symbol = temporary;
            target.offset = 0;
        } else {
            target.kind = StaticValueKind::Address;
            if !crate::compat::cpp_try!(self.static_binding(
                single,
                declaration.base.r#type.get().must(),
                &mut target,
            )) {
                return Ok(false);
            }
        }
        global.init = GlobalInit::Address;
        global.address = target.symbol;
        global.addend = target.offset;
        crate::compat::cpp_try!(self.reference_index_.set(
            ptr::from_ref(variable).cast(),
            self.reference_targets_.len() as u32
        ));
        crate::compat::cpp_try!(self.reference_targets_.push(target));
        Ok(true)
    }
    pub fn static_object(
        &self,
        ty: &'u SemanticType,
        initializer: RefNode<'u, Initializer>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        if initializer.array_copy.get() || initializer.kind == InitializerKind::Parenthesized {
            return Ok(false);
        }
        let expr = initializer.get().expression.get().must();
        if let Some(literal) = super::super::c_initializer_h::StaticCompoundInitializer(Some(expr))
        {
            return self.static_element(ty, literal.upcast(), out);
        }
        if expr.kind != ExprKind::BracedInit
            && !(self.analyzer().c_source() && ClassOfRef(ty).is_some())
        {
            return self.static_string(ty, expr, out);
        }
        self.static_element(ty, expr, out)
    }
    #[inline(never)]
    pub fn static_element(
        &self,
        ty: &'u SemanticType,
        element: Node<'u, Expr>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let expression = element;
        if expression.kind == ExprKind::BracedInit
            || (self.analyzer().c_source() && ClassOfRef(ty).is_some())
        {
            let plan = super::super::c_initializer_h::CInitializerOf(
                super::super::c_initializer_h::CInitializerOperand(Some(expression)),
            );
            if let Some(plan) = plan {
                return self.static_c_initializer(plan, out);
            }
        }
        if let Some(literal) =
            super::super::c_initializer_h::StaticCompoundInitializer(Some(expression))
        {
            let conversion = expression
                .get()
                .facts
                .get()
                .and_then(|facts| facts.conversion.borrow());
            if conversion.is_none_or(|conversion| {
                conversion.first
                    != super::super::expression_facts_h::LvalueTransform::ArrayToPointer
            }) {
                return self.static_element(ty, literal.upcast(), out);
            }
        }
        if let Some(list) = expression.downcast::<BracedInitList>()
            && let Some(source) = list.get().result_source.node()
        {
            return self.static_element(ty, source, out);
        }
        if self.analyzer().c_source()
            && matches!(
                ty.unqualified_type().kind,
                SemanticKind::Complex | SemanticKind::Vector
            )
        {
            let checked = self.analyzer().checked_c_static_value(expression);
            if let Some(checked) = checked
                && ptr::eq(
                    checked.r#type().must().unqualified_type(),
                    ty.unqualified_type(),
                )
            {
                return self.constant_data(ty, checked, out, expression.location);
            }
        }
        if ty.kind == SemanticKind::Array {
            let Some(list) = expression.downcast::<BracedInitList>() else {
                return self.static_string(ty, element, out);
            };
            if list.elements.len() == 1 {
                let first = list.get().elements.as_slice()[0].get().must();
                if first.kind != ExprKind::BracedInit
                    && WithoutParentheses(first).kind == ExprKind::Literal
                    && first.get().facts.get().must().r#type.get().must().kind
                        == SemanticKind::Array
                    && super::super::string_literals_h::IsCharacterArrayElement(
                        ty.element_type().must(),
                    )
                {
                    return self.static_string(ty, first, out);
                }
            }
            let mut next = 0;
            return self.static_aggregate(ty, Some(list), &mut next, out, None, false);
        }
        if ty.unqualified_type().kind == SemanticKind::Class {
            let Some(list) = expression.downcast::<BracedInitList>() else {
                return Ok(false);
            };
            if !super::super::aggregates_h::IsAggregateClass(ClassOfRef(ty).must())
                && (expression.facts.is_null()
                    || !crate::compat::cpp_try!(ProgramLowering::memberwise_constructor(
                        expression.get().facts.get().must().entity.handle(),
                        list.elements.len(),
                    )))
            {
                return Ok(false);
            }
            let mut next = 0;
            return self.static_aggregate(ty, Some(list), &mut next, out, None, false);
        }
        if ty.unqualified_type().kind == SemanticKind::Complex {
            return self.static_complex(ty, element, out);
        }
        if ty.unqualified_type().kind == SemanticKind::Vector {
            return Ok(match expression.downcast::<BracedInitList>() {
                Some(list) => crate::compat::cpp_try!(self.static_vector(ty, list, out,)),
                None => false,
            });
        }
        if let Some(list) = expression.downcast::<BracedInitList>() {
            if ty.is_reference()
                && expression.get().facts.get().is_some_and(|facts| {
                    facts.r#type.get().must().kind == SemanticKind::Array
                        && facts.category()
                            == super::super::expression_facts_h::ValueCategory::PRValue
                })
            {
                return Ok(false);
            }
            if list.elements.is_empty() {
                return self.missing_element(ty, false, out);
            }
            return self.static_element(ty, list.get().elements.as_nodes()[0].must(), out);
        }
        if ty.unqualified_type().kind == SemanticKind::MemberPointer {
            let value =
                crate::compat::cpp_try!(self.analyzer().constant_scalar_initializer(expression));
            return Ok(match value {
                Some(value) => {
                    crate::compat::cpp_try!(
                        self.constant_data(ty, value, out, expression.location,)
                    )
                }
                None => false,
            });
        }
        if ty.is_reference() {
            let mut item = zero_data_item();
            item.kind = DataItemKind::Address;
            item.r#type = self.program_.pointer_type();
            let conversion = expression
                .get()
                .facts
                .get()
                .and_then(|facts| facts.conversion.borrow());
            let mut target: StaticValue<'u> = crate::compat::zeroed::zeroed();
            if conversion.is_some_and(|conversion| conversion.temporary)
                || !crate::compat::cpp_try!(self.static_binding(element, ty, &mut target,))
            {
                return Ok(false);
            }
            item.address = target.symbol;
            item.amount = target.offset;
            crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
            return Ok(true);
        }
        let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
        if !crate::compat::cpp_try!(self.static_converted(
            element,
            ty.unqualified_type(),
            &mut value,
            false,
        )) {
            let Some(value_type) = expression
                .get()
                .facts
                .get()
                .and_then(|facts| facts.r#type.get())
            else {
                return Ok(false);
            };
            let mut kind = IntegralKind::new(0, false, false, false);
            if IntegralKindOf(value_type, &mut kind) {
                return Ok(false);
            }
            let evaluated =
                crate::compat::cpp_try!(self.analyzer().constant_scalar_initializer(expression));
            return Ok(match evaluated {
                Some(evaluated) => crate::compat::cpp_try!(self.constant_data(
                    ty,
                    evaluated,
                    out,
                    expression.location,
                )),
                None => false,
            });
        }
        let mut item = zero_data_item();
        if !crate::compat::cpp_try!(self.static_item_value(ty, &value, &mut item,)) {
            return Ok(false);
        }
        crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
        Ok(true)
    }
    pub fn static_item_list(
        &self,
        ty: &'u SemanticType,
        member: bool,
        list: Option<Node<'u, BracedInitList>>,
        next: &mut u32,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let element = list
            .and_then(|list| list.get().elements.get(*next))
            .and_then(|element| element.get());
        let Some(element) = element else {
            return self.missing_element(ty, member, out);
        };
        if super::super::aggregates_h::IsSubaggregate(ty)
            && element.kind != ExprKind::BracedInit
            && !super::super::aggregates_h::InitializesSubaggregate(ty, element)
        {
            return self.static_aggregate(ty, list, next, out, None, false);
        }
        *next = next.wrapping_add(1);
        self.static_element(ty, element, out)
    }
    pub fn static_string(
        &self,
        ty: &'u SemanticType,
        element: Node<'u, Expr>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let Some(literal) = WithoutParentheses(element).downcast::<LiteralExpr>() else {
            return Ok(false);
        };
        if ty.kind != SemanticKind::Array
            || literal
                .get()
                .base_
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .kind
                != SemanticKind::Array
            || !super::super::string_literals_h::IsCharacterArrayElement(ty.element_type().must())
        {
            return Ok(false);
        }
        let mut scratch = Vec::new();
        let units = crate::compat::cpp_try!(ReadStringCodeUnits(literal, &mut scratch, None,));
        if !units.has_units() {
            return Ok(false);
        }
        let unit = crate::compat::cpp_try!(self.storage_type(ty.element_type().must()));
        for i in 0..ty.bound {
            let item = DataItem {
                kind: DataItemKind::Scalar,
                r#type: unit,
                constant: IntegerConstant(if i < units.size() as u64 {
                    units.unit(i as usize)
                } else {
                    0
                }),
                address: 0,
                amount: 0,
            };
            crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
        }
        Ok(true)
    }
    pub fn static_vector(
        &self,
        ty: &'u SemanticType,
        list: Node<'u, BracedInitList>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let vector = ty.unqualified_type();
        let lane = vector.element_type().must().unqualified_type();
        if lane.kind == SemanticKind::Fundamental
            && lane.fundamental == super::super::fundamental_type_h::FundamentalType::Bool
        {
            return Ok(false);
        }
        if list.elements.len() as u64 > vector.bound {
            return Ok(false);
        }
        for &element in list.get().elements.as_nodes() {
            let element = element.must();
            let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
            let mut item = zero_data_item();
            if element.kind == ExprKind::BracedInit
                || !crate::compat::cpp_try!(
                    self.static_converted(element, lane, &mut value, false,)
                )
                || !crate::compat::cpp_try!(self.static_item_value(lane, &value, &mut item,))
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
        }
        crate::compat::cpp_try!(ProgramLowering::append_zero(
            (vector.bound.wrapping_sub(list.elements.len() as u64))
                .wrapping_mul(crate::compat::cpp_try!(self.size_of(lane, 0)),),
            out,
        ));
        Ok(true)
    }
    pub fn static_complex(
        &self,
        ty: &'u SemanticType,
        expr: Node<'u, Expr>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let e = WithoutParentheses(expr);
        let singleton = [Some(e)];
        let parts: &[Option<Node<'u, Expr>>] = if let Some(list) = e.downcast::<BracedInitList>() {
            list.get().elements.as_nodes()
        } else if let Some(call) = e.downcast::<super::super::ast_expressions_h::CallExpr>()
            && e.get().facts.get().is_some_and(|facts| {
                facts.flags() & super::super::expression_facts_h::kIntrinsic != 0
                    && (facts.value() & 0xff) as u8
                        == super::super::function_records_h::Intrinsic::MakeComplex.0
            })
        {
            call.get().arguments.as_nodes()
        } else {
            &singleton
        };
        let part = ty.unqualified_type().element_type().must();
        if parts.len() == 1
            && let Some(first) = parts[0]
            && first.kind != ExprKind::BracedInit
            && let Some(first_type) = first.get().facts.get().and_then(|facts| facts.r#type.get())
            && !super::super::conversions_h::IsComplex(first_type)
        {
            let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
            let mut item = zero_data_item();
            if !crate::compat::cpp_try!(self.static_converted(
                first,
                part.unqualified_type(),
                &mut value,
                false,
            )) || !crate::compat::cpp_try!(self.static_item_value(part, &value, &mut item,))
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
            return self.missing_element(part, false, out);
        }
        if parts.len() != 2 {
            return Ok(false);
        }
        for &argument in parts {
            let argument = argument.must();
            let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
            let mut item = zero_data_item();
            if !crate::compat::cpp_try!(self.static_converted(
                argument,
                part.unqualified_type(),
                &mut value,
                false,
            )) || !crate::compat::cpp_try!(self.static_item_value(part, &value, &mut item,))
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
        }
        Ok(true)
    }
    #[inline(never)]
    pub fn static_aggregate(
        &self,
        ty: &'u SemanticType,
        list: Option<Node<'u, BracedInitList>>,
        next: &mut u32,
        out: &mut StaticData,
        plan: Option<GraphRef<'u, super::super::c_initializer_h::CInitializer>>,
        omit_c_tail: bool,
    ) -> Result<bool, SymbolFailure> {
        let type_view = ty;
        let list_len = list.map_or(0, |list| list.elements.len());
        if type_view.kind == SemanticKind::Class
            && !type_view
                .unqualified_type()
                .class_entity()
                .must()
                .bases
                .is_null()
        {
            return Ok(false);
        }
        if type_view.kind == SemanticKind::Array {
            return self.static_array_elements(type_view, list, list_len, next, out);
        }
        let entity = ClassOfRef(type_view).must();
        let is_union = entity.key.get() == TokenKind::KW_UNION;
        let mut explicit = plan.map_or(&[][..], |plan| plan.get().record_children());
        let selected = if !is_union {
            None
        } else if let Some(first) = explicit.first() {
            first.member.get()
        } else {
            super::super::aggregates_h::ListUnionMemberRef(entity, list, *next)
        };
        let extent = plan
            .and_then(super::super::c_initializer_h::CInitializer::storage_extent)
            .unwrap_or(0);
        let size = if extent != 0 {
            extent
        } else {
            self.size_of(ty, 0)?
        };
        let mut position = 0u64;
        let mut trailing = 0u64;
        let mut bits = Vec::new();
        let mut unit_at = 0u64;
        let mut members = entity.members.get();
        while let Some(member) = members {
            if omit_c_tail && *next == list_len {
                break;
            }
            if let Some(selected) = selected
                && !ptr::eq(member, selected)
            {
                members = member.next.get();
                continue;
            }
            let child = match explicit.split_first() {
                Some((first, rest)) if first.member.get().is_some_and(|m| ptr::eq(m, member)) => {
                    explicit = rest;
                    first.initializer.handle()
                }
                _ => None,
            };
            let variable = member.variable.handle().must().cast::<VariableEntity>();

            let list = list.filter(|l| l.includes_member(*next, member));
            if (list.is_none() || *next >= list_len) && !variable.member_initializer.is_null() {
                return Ok(false);
            }
            if member.bit_field.get() {
                if variable.base.name.is_null() {
                    members = member.next.get();
                    continue;
                }
                let mut element = if let Some(child) = child {
                    child.get().value.node()
                } else if let Some(list) = list
                    && *next < list_len
                {
                    let e = list.get().elements.get(*next).must().get();
                    *next = next.wrapping_add(1);
                    e
                } else {
                    None
                };
                if let Some(inner) = element.and_then(|e| e.downcast::<BracedInitList>()) {
                    element = inner.get().elements.get(0).and_then(|first| first.get());
                }
                let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
                if let Some(element) = element
                    && (!crate::compat::cpp_try!(self.static_converted(
                        element,
                        variable.get().base.r#type.get().must().unqualified_type(),
                        &mut value,
                        false,
                    )) || value.kind != StaticValueKind::Integer)
                {
                    return Ok(false);
                }
                let bit = crate::compat::cpp_try!(self.member_bit_offset(variable.get(), 0,));
                let layout = member;
                if layout.unit_shared.get()
                    || layout.unit_split.get() != 0
                    || layout.unit_bytes.get() > 8
                {
                    return Ok(false);
                }
                if bits.is_empty() || layout.unit_offset.get() != unit_at {
                    crate::compat::cpp_try!(ProgramLowering::flush_bits(
                        &mut bits,
                        &mut position,
                        out,
                    ));
                    if layout.unit_offset.get() < position {
                        return Ok(false);
                    }
                    crate::compat::cpp_try!(ProgramLowering::append_zero(
                        layout.unit_offset.get().wrapping_sub(position),
                        out,
                    ));
                    unit_at = layout.unit_offset.get();
                    position = unit_at;
                    crate::compat::cpp_try!(vector::assign(
                        &mut bits,
                        layout.unit_bytes.get() as usize,
                        0u8,
                    ));
                }
                let mut k = 0u64;
                while k < layout.width.get() && k < 64 {
                    let at = bit.wrapping_add(k) / 8 - unit_at;
                    if at >= bits.len() as u64 {
                        return Ok(false);
                    }
                    if ((value.bits >> k) & 1) != 0 {
                        bits[at as usize] |= 1u8 << (bit.wrapping_add(k) % 8);
                    }
                    k += 1;
                }
                if is_union {
                    break;
                }
                members = member.next.get();
                continue;
            }
            crate::compat::cpp_try!(ProgramLowering::flush_bits(&mut bits, &mut position, out));
            let offset = crate::compat::cpp_try!(self.member_offset(variable.get(), 0));
            if offset > position {
                crate::compat::cpp_try!(ProgramLowering::append_zero(offset - position, out));
            }
            if let Some(child) = child {
                if !self.static_c_initializer(child, out)? {
                    return Ok(false);
                }
                let bytes = self.c_initializer_size(child)?;
                let declared = variable.get().base.r#type.get().must();
                let child_type = child.get().r#type.get().must();
                if extent == 0
                    && !ptr::eq(child_type, declared)
                    && child_type.kind == SemanticKind::Array
                    && !declared.has_array_bound()
                {
                    trailing = bytes;
                }
                position = offset.wrapping_add(bytes);
                if is_union {
                    break;
                }
                members = member.next.get();
                continue;
            }
            let element = list
                .and_then(|list| list.get().elements.get(*next))
                .and_then(|element| element.get());
            if let Some(element) = element
                && list
                    .must()
                    .get()
                    .base_
                    .facts
                    .get()
                    .is_some_and(|facts| facts.flags() & kFlexibleElements != 0)
                && member.next.is_null()
                && {
                    let declared = variable.get().base.r#type.get().must();
                    declared.kind == SemanticKind::Array && !declared.has_array_bound()
                }
            {
                let given = {
                    let expression = WithoutParentheses(element);
                    let facts = expression.get().facts.get().must();
                    let given = facts.r#type.get().must();
                    if given.kind != SemanticKind::Array {
                        return Ok(false);
                    }
                    given
                };
                *next = next.wrapping_add(1);
                if !crate::compat::cpp_try!(self.static_element(given, element, out,)) {
                    return Ok(false);
                }
                trailing = crate::compat::cpp_try!(self.size_of(given, 0));
                position = offset.wrapping_add(trailing);
                members = member.next.get();
                continue;
            }
            let member_type = variable.get().base.r#type.get().must();
            if !crate::compat::cpp_try!(self.static_item_list(member_type, true, list, next, out,))
            {
                return Ok(false);
            }
            position = offset.wrapping_add(crate::compat::cpp_try!(self.size_of(member_type, 0,)));
            if is_union {
                break;
            }
            members = member.next.get();
        }
        crate::compat::cpp_try!(ProgramLowering::flush_bits(&mut bits, &mut position, out));
        if size.wrapping_add(trailing) > position {
            crate::compat::cpp_try!(ProgramLowering::append_zero(
                size.wrapping_add(trailing) - position,
                out,
            ));
        }
        Ok(true)
    }

    fn static_array_elements(
        &self,
        type_view: &'u SemanticType,
        list: Option<Node<'u, BracedInitList>>,
        list_len: u32,
        next: &mut u32,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let mut i = 0;
        while i < type_view.bound && list.is_some() && *next < list_len {
            if !crate::compat::cpp_try!(self.static_item_list(
                type_view.element_type().must(),
                false,
                list,
                next,
                out,
            )) {
                return Ok(false);
            }
            i += 1;
        }
        if i < type_view.bound {
            if !ProgramLowering::zero_initialized(type_view.element_type().must(), 0) {
                return Ok(false);
            }
            let size = crate::compat::cpp_try!(self.size_of(type_view.element_type().must(), 0));
            crate::compat::cpp_try!(ProgramLowering::append_zero(
                (type_view.bound - i).wrapping_mul(size),
                out
            ));
        }
        Ok(true)
    }
}
impl ProgramLowering<'_> {
    pub fn memberwise_constructor(
        entity: Option<GraphRef<'_, Entity>>,
        arguments: u32,
    ) -> Result<bool, BadAlloc> {
        let Some(constructor) = entity.and_then(|entity| entity.downcast::<FunctionEntity>())
        else {
            return Ok(false);
        };
        if !constructor.constructor.get()
            || constructor.is_constexpr.get()
            || !constructor.delegation.is_null()
        {
            return Ok(false);
        }
        let Some(body) = constructor.body.borrow() else {
            return Ok(false);
        };
        if !body.try_block.is_null()
            || body.body.get().is_none_or(|body| !body.items.empty())
            || constructor.scope.is_null()
        {
            return Ok(false);
        }
        let cls = constructor
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must();
        let ty = constructor.base.r#type.get().must().canonical_type();
        if !cls.bases.is_null()
            || cls.polymorphic.get()
            || ty.param_count() != arguments
            || constructor.init_count() != arguments
        {
            return Ok(false);
        }
        let mut parameters = Vec::new();
        let mut binding = constructor.scope.get().must().bindings.get();
        while let Some(record) = binding {
            if record.kind == super::super::semantic_graph_h::BindingKind::Parameter {
                crate::compat::cpp_try!(vector::push(&mut parameters, record.entity.ptr()));
            }
            binding = record.next.get();
        }
        if parameters.len() != arguments as usize {
            return Ok(false);
        }
        for (i, init) in constructor.init_slice().iter().enumerate() {
            if !init.base.is_null() {
                return Ok(false);
            }
            let Some(member) = init.member.get() else {
                return Ok(false);
            };
            if member.bit_field.get() || init.inner_count() != 0 {
                return Ok(false);
            }
            let Some(written) = init.mem_initializer.get() else {
                return Ok(false);
            };
            if !written.list.is_null() || written.arguments.len() != 1 {
                return Ok(false);
            }
            let argument = WithoutParentheses(written.arguments.get(0).must().get().must());
            if argument.kind != ExprKind::Id
                || argument
                    .facts
                    .get()
                    .is_none_or(|facts| facts.entity.ptr().cast_const() != parameters[i])
                || !ptr::eq(
                    ty.param_list()[i].unqualified_type(),
                    member
                        .variable
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .unqualified_type(),
                )
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn constexpr_image(
        &self,
        variable: &'u VariableEntity,
        initializer: RefNode<'u, Initializer>,
    ) -> Result<ConstantImage, SymbolFailure> {
        let ty = variable.base.r#type.get().must();
        let recorded = crate::compat::cpp_try!(self.analyzer().evaluated_value(variable));
        let mut data = StaticData::default();
        if recorded.is_none()
            || !crate::compat::cpp_try!(self.constant_data(ty, recorded.must(), &mut data, 0,))
        {
            data.items.clear();
            if !crate::compat::cpp_try!(self.static_object(ty, initializer, &mut data,)) {
                return Ok(ConstantImage {
                    symbol: kNoId,
                    zero: false,
                });
            }
        }
        let mut zero = true;
        for item in &data.items {
            zero = zero
                && (item.kind == DataItemKind::Zero
                    || (item.kind == DataItemKind::Scalar
                        && item.constant.bits.low == 0
                        && item.constant.bits.high == 0));
        }
        if zero {
            return Ok(ConstantImage {
                symbol: kNoId,
                zero: true,
            });
        }
        let mut key = ByteString::new();
        for item in &data.items {
            let words = [
                item.kind.0 as u64,
                item.r#type.kind_bits(),
                item.r#type.align_log2(),
                item.r#type.bytes(),
                item.constant.kind.0 as u64,
                item.constant.float_kind.0 as u64,
                item.constant.bits.low,
                item.constant.bits.high,
                item.address as u64,
                item.amount as u64,
            ];
            let bytes = words.map(u64::to_ne_bytes);
            crate::compat::cpp_try!(key.append(bytes.as_flattened()));
        }
        if let Some(found) = self
            .constexpr_images_
            .try_borrow()
            .must()
            .find(key.as_bytes())
        {
            return Ok(ConstantImage {
                symbol: found,
                zero: false,
            });
        }
        let image;
        {
            let next_id = self
                .constexpr_images_
                .try_borrow()
                .must()
                .size()
                .wrapping_add(1) as u64;
            let mut spelling = crate::compat::cpp_try!(decimal::unsigned(next_id));
            crate::compat::cpp_try!(spelling.insert_prefix(b"__constexpr_template__"));
            image = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        }
        let mut storage = zero_global();
        storage.init = GlobalInit::Data;
        storage.first_item = self.program_.data_items_len() as u32;
        storage.item_count = data.items.len() as u32;
        crate::compat::cpp_try!(self.program_.insert_data_items(&data.items,));
        crate::compat::cpp_try!(self.program_.declare_global(
            image,
            SymbolKind::GlobalDefinition,
            &storage,
        ));
        self.program_
            .set_symbol_binding(image as usize, SBM_INTERNAL);
        self.program_
            .set_symbol_storage(image as usize, GSM_READONLY);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        crate::compat::cpp_try!(
            self.constexpr_images_
                .try_borrow_mut()
                .must()
                .emplace(key.as_bytes(), image)
        );
        Ok(ConstantImage {
            symbol: image,
            zero: false,
        })
    }
    #[inline(never)]
    pub fn static_converted(
        &self,
        expr: Node<'u, Expr>,
        mut target: &'u SemanticType,
        out: &mut StaticValue<'u>,
        nonconstant: bool,
    ) -> Result<bool, SymbolFailure> {
        let Some(facts) = expr.get().facts.get() else {
            return Ok(false);
        };
        let Some(facts_type) = facts.r#type.get() else {
            return Ok(false);
        };
        let converting = facts
            .conversion
            .borrow()
            .and_then(|c| c.constructor.borrow());
        if let Some(converting) = converting
            && converting.conversion.get()
            && WithoutParentheses(expr).kind == ExprKind::Lambda
            && IsPointerLike(target.unqualified_type())
        {
            let owner_cls = ClassOfRef(
                converting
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
            );
            let closure =
                owner_cls.and_then(|cls| self.unit_graph().closure_facts_ref(ptr::from_ref(cls)));
            let Some(closure) = closure else {
                return Ok(false);
            };
            let Some(invoker) = closure.invoker.get() else {
                return Ok(false);
            };
            if !closure
                .conversion
                .get()
                .is_some_and(|c| ptr::eq(c, converting))
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.demand(invoker, EntryVariant::Complete,));
            *out = crate::compat::zeroed::zeroed();
            out.kind = StaticValueKind::Address;
            out.symbol = crate::compat::cpp_try!(self.function_symbol(invoker));
            out.offset = 0;
            return Ok(true);
        }
        let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
        if !crate::compat::cpp_try!(self.static_value(expr, &mut value, nonconstant,)) {
            return Ok(false);
        }
        let from = if facts_type.kind == SemanticKind::Array
            || facts_type.kind == SemanticKind::Function
        {
            None
        } else {
            Some(facts_type.unqualified_type())
        };
        target = target.unqualified_type();
        if SoftFloatOf(target) != SoftFloat::None {
            return Ok(crate::compat::cpp_try!(SoftStaticValue(
                &value,
                from,
                SoftFloatOf(target),
                out,
            )));
        }
        // The binary64 host cannot provide an x87 value at its own precision.
        #[cfg(all(target_vendor = "apple", target_arch = "aarch64"))]
        if IsFloating(target)
            && crate::compat::cpp_try!(self.storage_type(target)).kind() == TypeKind::F80
        {
            return Ok(false);
        }
        if value.kind == StaticValueKind::Soft {
            return Ok(from.is_some_and(|from| {
                SoftFloatOf(from) != SoftFloat::None
                    && SoftStaticConverted(&value, SoftFloatOf(from), target, out)
            }));
        }
        if IsFloating(target) {
            if value.kind == StaticValueKind::Integer {
                let input = value;
                if !IntegralStaticFloating(&input, from, target, &mut value) {
                    return Ok(false);
                }
            }
            if value.kind != StaticValueKind::Floating {
                return Ok(false);
            }
            let kind = crate::compat::cpp_try!(self.storage_type(target)).kind();
            value.floating.value =
                crate::compat::cpp_try!(super::super::lowir_literals_h::float_value(
                    kind,
                    &crate::compat::cpp_try!(float_literal(kind, value.floating.value)),
                ));
            *out = value;
            return Ok(true);
        }
        if IsIntegralLike(target) {
            let mut kind = IntegralKind::new(0, false, false, false);
            if !IntegralKindOf(target, &mut kind) {
                return Ok(false);
            }
            if value.kind == StaticValueKind::Floating {
                if kind.bits > 64 {
                    let limit = LongDouble::from_unsigned(9223372036854775808);
                    let f = value.floating.value;
                    let zero = LongDouble::from_unsigned(0);
                    let one = LongDouble::from_unsigned(1);
                    if !(f.compare(limit.negated().sub_extended(one))
                        == Some(std::cmp::Ordering::Greater)
                        && f.compare(limit.mul_extended(LongDouble::from_unsigned(2)))
                            == Some(std::cmp::Ordering::Less))
                        || (!kind.is_signed
                            && matches!(
                                f.compare(one.negated()),
                                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
                            ))
                    {
                        return Ok(false);
                    }
                    value.bits = if f.compare(limit) == Some(std::cmp::Ordering::Less) {
                        f.to_signed() as u64
                    } else {
                        f.to_unsigned()
                    };
                    value.high = if f.compare(zero) == Some(std::cmp::Ordering::Less)
                        && (value.bits as i64) < 0
                    {
                        u64::MAX
                    } else {
                        0
                    };
                    value.kind = StaticValueKind::Integer;
                    *out = value;
                    return Ok(true);
                }
                value.bits = if kind.is_bool {
                    u64::from(
                        value.floating.value.compare(LongDouble::from_unsigned(0))
                            != Some(std::cmp::Ordering::Equal),
                    )
                } else if kind.is_signed {
                    value.floating.value.to_signed() as u64
                } else {
                    value.floating.value.to_unsigned()
                };
                value.kind = StaticValueKind::Integer;
            } else if value.kind == StaticValueKind::Null {
                value.kind = StaticValueKind::Integer;
                value.bits = 0;
                value.high = 0;
            } else if value.kind == StaticValueKind::Address {
                if kind.is_bool {
                    value.kind = StaticValueKind::Integer;
                    value.bits = 1;
                    value.high = 0;
                } else if kind.bits < self.program_.pointer_type().pointer_bytes() * 8 {
                    return Ok(false);
                }
                *out = value;
                return Ok(true);
            }
            if kind.bits <= 64 {
                if kind.is_bool && value.high != 0 {
                    value.bits = 1;
                }
                value.bits = ConvertIntegral(value.bits, kind);
                value.high = if kind.is_signed && (value.bits as i64) < 0 {
                    u64::MAX
                } else {
                    0
                };
            } else if target.kind == SemanticKind::BitInt
                && let Some(from) = from
            {
                let mut source = IntegralKind::new(0, false, false, false);
                if IntegralKindOf(from, &mut source) {
                    let high = if source.bits > 64 {
                        value.high
                    } else if source.is_signed && (value.bits as i64) < 0 {
                        u64::MAX
                    } else {
                        0
                    };
                    let wide = super::super::integral_arithmetic_h::ConvertWideIntegral(
                        (u128::from(high) << 64) | u128::from(value.bits),
                        kind,
                    );
                    value.bits = wide as u64;
                    value.high = (wide >> 64) as u64;
                }
            }
            *out = value;
            return Ok(true);
        }
        if IsPointerLike(target) {
            if value.kind == StaticValueKind::Integer && value.bits == 0 && value.high == 0 {
                value.kind = StaticValueKind::Null;
            }
            if value.kind == StaticValueKind::Floating {
                return Ok(false);
            }
            let conversion = facts.conversion.borrow();
            if value.kind == StaticValueKind::Address
                && conversion
                    .is_some_and(|conversion| conversion.second == ValueConversion::DerivedToBase)
                && let Some(from) = from
                && from.kind == SemanticKind::Pointer
                && !crate::compat::cpp_try!(self.static_base_offset(
                    ClassOfRef(from.element_type().must()).must(),
                    ClassOfRef(target.element_type().must()).must(),
                    &mut value,
                    expr.location,
                    false,
                ))
            {
                return Ok(false);
            }
            *out = value;
            return Ok(true);
        }
        Ok(false)
    }
}
pub(super) fn FloatingArithmetic<T: FloatingArithmeticScalar>(
    op: TokenKind,
    left: LongDouble,
    right: LongDouble,
) -> LongDouble {
    let a = T::from_extended(left);
    let b = T::from_extended(right);
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    {
        LongDouble::from_bits(CalculateIeeeFloat(
            match op {
                TokenKind::OP_PLUS => b'+',
                TokenKind::OP_MINUS => b'-',
                TokenKind::OP_STAR => b'*',
                _ => b'/',
            },
            a,
            b,
        ))
    }
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    {
        let result = match op {
            TokenKind::OP_PLUS => a.add_scalar(b),
            TokenKind::OP_MINUS => a.sub_scalar(b),
            TokenKind::OP_STAR => a.mul_scalar(b),
            _ => a.div_scalar(b),
        };
        result.extended()
    }
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn static_value(
        &self,
        expr: Node<'u, Expr>,
        out: &mut StaticValue<'u>,
        nonconstant: bool,
    ) -> Result<bool, SymbolFailure> {
        let expression = WithoutParentheses(expr);
        if let Some(label) =
            expression.downcast::<super::super::ast_expressions_h::LabelAddressExpr>()
        {
            *out = crate::compat::zeroed::zeroed();
            out.kind = StaticValueKind::Address;
            out.symbol = crate::compat::cpp_try!(self.code_label(label));
            return Ok(true);
        }
        let Some(facts) = expression.get().facts.get() else {
            return Ok(false);
        };
        let Some(ty) = facts.r#type.get() else {
            return Ok(false);
        };
        if self.analyzer().c_source() {
            use super::super::constant_values_h::IntegerValue;
            use super::super::expression_facts_h::{kFolded, kWideFolded};
            if IsIntegralLike(ty)
                && let Some(written) = expression.downcast::<LiteralExpr>()
            {
                let mut literal = IntegerValue(Some(ty), facts.value());
                if written.bit_int {
                    literal.set_high_bits(LiteralExpr::integer_high_bits(written));
                }
                return self.static_c_value(&literal, out, expression.location);
            }
            if IsIntegralLike(ty) && facts.flags() & kFolded != 0 {
                let mut value = IntegerValue(Some(ty), facts.value());
                if facts.flags() & kWideFolded != 0 {
                    let enumerator = facts
                        .entity
                        .handle()
                        .must()
                        .cast::<super::super::entity_records_h::EnumeratorEntity>();
                    value.set_high_bits(
                        super::super::entity_records_h::wide_enumerator_high(enumerator).must(),
                    );
                }
                return self.static_c_value(&value, out, expression.location);
            }
            let checked = self.analyzer().checked_c_static_value(expression);
            if let Some(checked) = checked {
                return self.static_c_value(&checked.to_draft(), out, expression.location);
            }
        }
        #[cfg(all(target_vendor = "apple", target_arch = "aarch64"))]
        if IsFloating(ty) && crate::compat::cpp_try!(self.storage_type(ty)).kind() == TypeKind::F80
        {
            return Ok(false);
        }
        if (ty.kind == SemanticKind::Array || ty.kind == SemanticKind::Function)
            && facts.category() != super::super::expression_facts_h::ValueCategory::PRValue
        {
            *out = crate::compat::zeroed::zeroed();
            out.kind = StaticValueKind::Address;
            return self.static_lvalue(expression, out);
        }
        let integral = IsIntegralLike(ty);
        if integral && !nonconstant {
            let mut constant = super::super::semantic_types_h::Constant::zero();
            let mut high = 0;
            if crate::compat::cpp_try!(self.analyzer().integral_constant_wide(
                Some(expression),
                self.static_scope_.get(),
                &mut constant,
                &mut high,
            )) {
                *out = crate::compat::zeroed::zeroed();
                out.kind = StaticValueKind::Integer;
                out.bits = constant.bits;
                out.high = high;
                return Ok(true);
            }
        }
        match expression.kind {
            ExprKind::Literal => {
                let literal = expression.cast::<LiteralExpr>();
                if !IsFloating(ty) || facts.flags() & kUserLiteral != 0 {
                    return Ok(false);
                }
                let bits = if literal.floating {
                    let [low, high] = literal.cast::<FloatingLiteralExpr>().bits_words();
                    Literal { low, high }
                } else {
                    let length = facts.value() as u32;
                    let text = &literal.get().spelling.bytes()[..length as usize];
                    let mut bytes = [0u8; 16];
                    let mut scratch = ByteString::new();
                    if !crate::compat::cpp_try!(ScanFloatingValueForTarget(
                        text,
                        length,
                        ty.unqualified_type().fundamental,
                        &mut scratch,
                        &mut bytes,
                        ty.layout_flags.target(),
                    )) {
                        return Ok(false);
                    }
                    Literal {
                        low: u64::from_ne_bytes(bytes[..8].try_into().must()),
                        high: u64::from_ne_bytes(bytes[8..].try_into().must()),
                    }
                };
                if SoftFloatOf(ty) != SoftFloat::None {
                    *out = crate::compat::zeroed::zeroed();
                    out.kind = StaticValueKind::Soft;
                    out.bits = bits.low;
                    out.high = bits.high;
                    return Ok(true);
                }
                let kind = crate::compat::cpp_try!(self.storage_type(ty)).kind();
                *out = crate::compat::zeroed::zeroed();
                out.kind = StaticValueKind::Floating;
                out.floating.value = crate::compat::cpp_try!(
                    super::super::lowir_literals_h::float_value(kind, &bits)
                );
                Ok(true)
            }
            ExprKind::KeywordLiteral => {
                if expression
                    .cast::<super::super::ast_expressions_h::KeywordLiteralExpr>()
                    .keyword
                    != TokenKind::KW_NULLPTR
                {
                    return Ok(false);
                }
                *out = crate::compat::zeroed::zeroed();
                out.kind = StaticValueKind::Null;
                Ok(true)
            }
            ExprKind::Unary => {
                let unary = expression.cast::<super::super::ast_expressions_h::UnaryExpr>();
                let operand = unary.get().operand.get().must();
                if unary.op == TokenKind::OP_AMP {
                    *out = crate::compat::zeroed::zeroed();
                    out.kind = StaticValueKind::Address;
                    return self.static_lvalue(operand, out);
                }
                if (unary.op == TokenKind::OP_MINUS || unary.op == TokenKind::OP_PLUS)
                    && IsFloating(ty)
                {
                    if !crate::compat::cpp_try!(self.static_converted(operand, ty, out, false,)) {
                        return Ok(false);
                    }
                    if out.kind == StaticValueKind::Soft {
                        if unary.op == TokenKind::OP_MINUS && SoftFloatOf(ty) != SoftFloat::Quad {
                            out.bits ^= 0x8000;
                        } else if unary.op == TokenKind::OP_MINUS {
                            out.high ^= 1u64 << 63;
                        }
                        return Ok(true);
                    }
                    if out.kind != StaticValueKind::Floating {
                        return Ok(false);
                    }
                    if unary.op == TokenKind::OP_MINUS {
                        out.floating.value = out.floating.value.negated();
                    }
                    return Ok(true);
                }
                if unary.op == TokenKind::OP_PLUS && IsPointerLike(ty) {
                    return self.static_converted(operand, ty, out, false);
                }
                Ok(false)
            }
            ExprKind::Binary => self.static_binary_value(out, expression, ty),
            ExprKind::Conditional => {
                let conditional =
                    expression.cast::<super::super::ast_expressions_h::ConditionalExpr>();
                let cond_expr = conditional.get().condition.get().must();
                let mut condition = super::super::semantic_types_h::Constant::zero();
                if !crate::compat::cpp_try!(self.analyzer().integral_constant(
                    cond_expr,
                    self.static_scope_.get(),
                    &mut condition,
                )) {
                    return Ok(false);
                }
                let selected = if condition.bits != 0 {
                    conditional.get().then_expr.get()
                } else {
                    conditional.get().else_expr.get()
                };
                self.static_converted(selected.unwrap_or(cond_expr), ty, out, integral)
            }
            ExprKind::Cast => {
                if facts.flags() & super::super::expression_facts_h::kRuntimeTypeEvaluation != 0 {
                    return Ok(false);
                }
                let operand = expression
                    .cast::<super::super::ast_expressions_h::CastExpr>()
                    .get()
                    .operand
                    .get()
                    .must();
                if !crate::compat::cpp_try!(self.static_converted(
                    operand,
                    ty,
                    out,
                    integral && IntegralOperand(operand),
                )) {
                    return Ok(false);
                }
                if facts.flags()
                    & (super::super::expression_facts_h::kDerivedCast
                        | super::super::expression_facts_h::kBaseCast)
                    == 0
                    || out.kind != StaticValueKind::Address
                {
                    return Ok(true);
                }
                let to = ClassOfRef(ty.unqualified_type().element_type().must()).must();
                let from = ClassOfRef(
                    operand
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .unqualified_type()
                        .element_type()
                        .must(),
                )
                .must();
                if facts.flags() & super::super::expression_facts_h::kDerivedCast != 0 {
                    out.offset = out
                        .offset
                        .wrapping_sub(crate::compat::cpp_try!(self.base_offset(
                            to,
                            from,
                            expression.location
                        )) as i64);
                } else if !crate::compat::cpp_try!(self.static_base_offset(
                    from,
                    to,
                    out,
                    expression.location,
                    false,
                )) {
                    return Ok(false);
                }
                Ok(true)
            }
            ExprKind::FunctionalCast => {
                let cast = expression.cast::<FunctionalCastExpr>();
                if cast.braced.is_null() && cast.arguments.len() == 1 {
                    let arg = cast.get().arguments.get(0).must().get().must();
                    return self.static_converted(arg, ty, out, integral && IntegralOperand(arg));
                }
                Ok(false)
            }
            ExprKind::Call => {
                let call = expression.cast::<super::super::ast_expressions_h::CallExpr>();
                if facts.flags() & super::super::expression_facts_h::kIntrinsic != 0 {
                    let which =
                        super::super::function_records_h::Intrinsic((facts.value() & 0xff) as u8);
                    if (which != super::super::function_records_h::Intrinsic::Nan
                        && which != super::super::function_records_h::Intrinsic::Inf)
                        || !IsFloating(ty)
                    {
                        return Ok(false);
                    }
                    *out = crate::compat::zeroed::zeroed();
                    if SoftFloatOf(ty) == SoftFloat::Quad {
                        let value = if which == super::super::function_records_h::Intrinsic::Inf {
                            super::super::binary128_h::infinity()
                        } else {
                            super::super::binary128_h::quiet_nan(crate::compat::cpp_try!(
                                super::super::string_literals_h::BuiltinNanPayload(
                                    call.get().arguments.get(0).must().get().must(),
                                )
                            ))
                        };
                        out.kind = StaticValueKind::Soft;
                        out.bits = value.low;
                        out.high = value.high;
                        return Ok(true);
                    }
                    out.kind = StaticValueKind::Floating;
                    out.floating.value =
                        if which == super::super::function_records_h::Intrinsic::Nan {
                            crate::compat::cpp_try!(super::super::string_literals_h::BuiltinNan(
                                super::super::fundamental_type_h::FloatingRepresentationForTarget(
                                    ty.unqualified_type().fundamental,
                                    ty.layout_flags.target(),
                                ),
                                call.get().arguments.get(0).must().get().must(),
                            ))
                        } else {
                            LongDouble::from_words(0x8000000000000000, 0x7fff)
                        };
                    return Ok(true);
                }
                if facts.flags() & super::super::expression_facts_h::kDirectCall != 0
                    || call.arguments.len() != 1
                    || !call.get().callee.node().must().facts.is_null()
                {
                    return Ok(false);
                }
                let arg = call.get().arguments.get(0).must().get().must();
                self.static_converted(arg, ty, out, integral && IntegralOperand(arg))
            }
            _ => Ok(false),
        }
    }

    fn static_binary_value(
        &self,
        out: &mut StaticValue<'u>,
        expression: Node<'u, Expr>,
        ty: &'u SemanticType,
    ) -> Result<bool, SymbolFailure> {
        let binary = expression.cast::<super::super::ast_expressions_h::BinaryExpr>();
        let additive = binary.op == TokenKind::OP_PLUS || binary.op == TokenKind::OP_MINUS;
        let left_expr = binary.get().left.get().must();
        let right_expr = binary.get().right.get().must();
        if additive && IsPointerLike(ty) {
            let left_type = left_expr.get().facts.get().must().r#type.get().must();
            let left_pointer = IsPointerLike(left_type) || left_type.kind == SemanticKind::Array;
            let pointer = if left_pointer { left_expr } else { right_expr };
            let count = if left_pointer { right_expr } else { left_expr };
            let mut base: StaticValue<'u> = crate::compat::zeroed::zeroed();
            let mut offset = super::super::semantic_types_h::Constant::zero();
            if !crate::compat::cpp_try!(self.static_converted(pointer, ty, &mut base, false,)) {
                return Ok(false);
            }
            // In C an integer converted to a pointer is a fixed
            // address, and the scaled count adds to its bits.
            let fixed_address = base.kind == StaticValueKind::Integer && self.analyzer().c_source();
            if (!fixed_address && base.kind != StaticValueKind::Address)
                || !crate::compat::cpp_try!(self.analyzer().integral_constant(
                    count,
                    self.static_scope_.get(),
                    &mut offset,
                ))
            {
                return Ok(false);
            }
            let mut scaled =
                (offset.bits as i64).wrapping_mul(crate::compat::cpp_try!(self.size_of(
                    ty.unqualified_type().element_type().must(),
                    expression.location,
                )) as i64);
            if binary.op == TokenKind::OP_MINUS {
                scaled = scaled.wrapping_neg();
            }
            *out = base;
            if fixed_address {
                out.bits = out.bits.wrapping_add(scaled as u64);
            } else {
                out.offset = out.offset.wrapping_add(scaled);
            }
            return Ok(true);
        }
        if !IsFloating(ty)
            || (!additive && binary.op != TokenKind::OP_STAR && binary.op != TokenKind::OP_DIV)
        {
            return Ok(false);
        }
        let mut left: StaticValue<'u> = crate::compat::zeroed::zeroed();
        let mut right: StaticValue<'u> = crate::compat::zeroed::zeroed();
        if !crate::compat::cpp_try!(self.static_converted(left_expr, ty, &mut left, false,))
            || !crate::compat::cpp_try!(self.static_converted(right_expr, ty, &mut right, false,))
        {
            return Ok(false);
        }
        if SoftFloatOf(ty) != SoftFloat::None {
            return Ok(crate::compat::cpp_try!(SoftStaticArithmetic(
                binary.op,
                SoftFloatOf(ty),
                &left,
                &right,
                out,
            )));
        }
        *out = left;
        out.floating.value = match crate::compat::cpp_try!(self.storage_type(ty)).kind() {
            TypeKind::F32 => {
                FloatingArithmetic::<f32>(binary.op, left.floating.value, right.floating.value)
            }
            TypeKind::F64 => LongDouble::from_double(
                FloatingArithmetic::<f64>(binary.op, left.floating.value, right.floating.value)
                    .to_double(),
            ),
            #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
            _ => LongDouble::from_bits(crate::compat::cpp_try!(CalculateExtended80(
                match binary.op {
                    TokenKind::OP_PLUS => b'+',
                    TokenKind::OP_MINUS => b'-',
                    TokenKind::OP_STAR => b'*',
                    _ => b'/',
                },
                left.floating.value.bits(),
                right.floating.value.bits(),
            ))),
            #[cfg(not(any(
                target_os = "wasi",
                all(target_arch = "aarch64", target_os = "linux")
            )))]
            _ => FloatingArithmetic::<LongDouble>(
                binary.op,
                left.floating.value,
                right.floating.value,
            ),
        };
        Ok(true)
    }
}
pub(super) fn IsBaseClass(derived: &ClassEntity, base: &ClassEntity) -> bool {
    if ptr::eq(derived, base) {
        return true;
    }
    for vb in super::super::vtable_records_h::VirtualBaseView(derived) {
        if vb
            .base_record()
            .base
            .get()
            .is_some_and(|b| ptr::eq(b, base))
        {
            return true;
        }
    }
    let mut edge = derived.bases.get();
    while let Some(record) = edge {
        if !record.is_virtual.get()
            && let Some(next_base) = record.base.get()
            && IsBaseClass(next_base, base)
        {
            return true;
        }
        edge = record.next.get();
    }
    false
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn static_base_offset(
        &self,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        value: &mut StaticValue<'u>,
        location: u32,
        member: bool,
    ) -> Result<bool, SymbolFailure> {
        let route = crate::compat::cpp_try!(self.base_route(from, to, location));
        if route.via.is_none() {
            value.offset = value.offset.wrapping_add(route.offset as i64);
            return Ok(true);
        }
        let owner = if member { Some(from) } else { value.root };
        let Some(owner) = owner else {
            return Ok(false);
        };
        if !IsBaseClass(owner, from) {
            return Ok(false);
        }
        let origin = if member {
            value.offset
        } else if value.stride != 0 {
            value
                .offset
                .wrapping_sub(value.offset % value.stride as i64)
        } else {
            0
        };
        let placed = crate::compat::cpp_try!(self.base_route(owner, to, location));
        value.offset =
            origin
                .wrapping_add(placed.offset as i64)
                .wrapping_add(if let Some(via) = placed.via {
                    crate::compat::cpp_try!(self.virtual_base_offset(owner, via,)) as i64
                } else {
                    0
                });
        Ok(true)
    }
    pub fn static_binding(
        &self,
        expr: Node<'u, Expr>,
        reference: &'u SemanticType,
        out: &mut StaticValue<'u>,
    ) -> Result<bool, SymbolFailure> {
        if !crate::compat::cpp_try!(self.static_lvalue(expr, out)) {
            return Ok(false);
        }
        let conversion = expr.get().facts.get().must().conversion.borrow();
        if conversion.is_some_and(|c| c.second == ValueConversion::DerivedToBase) {
            return self.static_base_offset(
                ClassOfRef(expr.get().facts.get().must().r#type.get().must()).must(),
                ClassOfRef(reference.element_type().must()).must(),
                out,
                expr.location,
                WithoutParentheses(expr).kind == ExprKind::Member,
            );
        }
        Ok(true)
    }
}
