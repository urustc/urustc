use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn bit_field_unit(
        &self,
        access: Option<Node<'u, MemberExpr>>,
        expr: Node<'u, Expr>,
        field: &BitField<'u>,
    ) -> Result<Place, EmissionFailure> {
        let variable = field.variable.must();
        let mut object;
        let mut from;
        let alias = BindingAlias(
            WithoutParentheses(expr)
                .get()
                .facts
                .get()
                .must()
                .entity
                .handle(),
        );
        if let Some(alias) = alias {
            let decomposition = alias.get().decomposition.get().must();
            let place = crate::compat::cpp_try!(self.variable_place(
                decomposition.object.handle().map(GraphRef::upcast),
                decomposition.r#type.get(),
                expr.location,
            ));
            object = crate::compat::cpp_try!(self.address_of(&place));
            from = ClassOfRef(decomposition.r#type.get().must());
        } else if let Some(access) = access {
            let access_ref = access.get();
            let base_node = access_ref.base.node().must();
            let mut object_type = WithoutParentheses(base_node)
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must();
            if access_ref.op == TokenKind::OP_ARROW {
                object =
                    crate::compat::cpp_try!(self.operand(base_node, ConversionContext::Operand))
                        .value;
                object_type = if object_type.kind == SK::Array {
                    object_type.element_type().must()
                } else {
                    object_type.unqualified_type().element_type().must()
                };
            } else {
                object = crate::compat::cpp_try!(self.object_address(base_node));
            }
            from = ClassOfRef(object_type);
        } else {
            if WithoutParentheses(expr).get().facts.get().must().flags() & kAnonymousMember != 0 {
                let mut offset = 0;
                let home = crate::compat::cpp_try!(self.lowering_.member_home(
                    variable,
                    &mut offset,
                    expr.location
                ))
                .must();
                if home.anonymous.get()
                    && let Some(binding) = home.storage.get()
                {
                    let storage = binding.entity.handle().must().cast::<VariableEntity>();
                    let outer = crate::compat::cpp_try!(self.variable_place(
                        Some(storage.upcast()),
                        storage.get().base.r#type.get(),
                        expr.location,
                    ));
                    let address = crate::compat::cpp_try!(self.address_of(&outer));
                    let mut place: Place = crate::compat::zeroed::zeroed();
                    place.storage = crate::compat::cpp_try!(
                        self.field_address(address, offset.wrapping_add(field.unit_offset))
                    );
                    crate::compat::cpp_try!(self.mark_untyped(place.storage));
                    Self::qualify(
                        &mut place,
                        expr.get().facts.get().must().r#type.get().must(),
                    );
                    return Ok(place);
                }
            }
            object = crate::compat::cpp_try!(self.object_pointer(expr.location));
            from = self.object_class_current();
        }
        if let Some(naming) =
            crate::compat::cpp_try!(self.lowering_.member_naming_class(WithoutParentheses(expr)))
        {
            if let Some(from_cls) = from {
                object = crate::compat::cpp_try!(self.to_base(
                    object,
                    from_cls,
                    naming,
                    expr.location,
                    BaseAccess::Table,
                ));
            }
            from = Some(naming);
        }
        let mut anonymous = 0;
        let holder = crate::compat::cpp_try!(self.lowering_.member_holder(
            variable,
            from,
            &mut anonymous,
            expr.location
        ));
        object = crate::compat::cpp_try!(self.anonymous_object(
            object,
            &mut from,
            holder,
            expr.location,
        ));
        if let (Some(from_cls), Some(holder_cls)) = (from, holder) {
            object = crate::compat::cpp_try!(self.to_base(
                object,
                from_cls,
                holder_cls,
                expr.location,
                BaseAccess::Table,
            ));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = crate::compat::cpp_try!(
            self.field_address(object, anonymous.wrapping_add(field.unit_offset))
        );
        Self::qualify(
            &mut place,
            expr.get().facts.get().must().r#type.get().must(),
        );
        Ok(place)
    }
    pub fn designated_bit_field(&self, expr: Node<'u, Expr>) -> Option<&'u VariableEntity> {
        let entity = WithoutParentheses(expr)
            .get()
            .facts
            .get()
            .must()
            .entity
            .handle();
        if let Some(alias) = BindingAlias(entity) {
            return alias.get().member.get();
        }
        entity.map(|e| e.cast::<VariableEntity>().get())
    }
    pub fn bit_field_access(
        &self,
        expr: Node<'u, Expr>,
        found: &mut bool,
    ) -> Option<Node<'u, MemberExpr>> {
        let e = WithoutParentheses(expr);
        if let Some(selection) = e.downcast::<SelectionExpr>() {
            return self.bit_field_access(selection.get().selected.node().must(), found);
        }
        *found = false;
        let facts = e.get().facts.get()?;
        let entity = facts.entity.handle()?;
        if entity.kind() != EntityKind::Variable {
            return None;
        }
        if let Some(alias) = BindingAlias(Some(entity)) {
            *found = e.kind == ExprKind::Id
                && alias
                    .get()
                    .member
                    .get()
                    .is_some_and(|member| member.bit_field.get());
            return None;
        }
        let variable = entity.cast::<VariableEntity>().get();
        if !variable.bit_field.get() || !variable.member.get() {
            return None;
        }
        if let Some(member) = e.downcast::<MemberExpr>() {
            *found = true;
            return Some(member);
        }
        *found = e.kind == ExprKind::Id && facts.flags() & (kImplicitThis | kAnonymousMember) != 0;
        None
    }
    #[inline(never)]
    pub fn bit_field_value(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let e = WithoutParentheses(expr);
        if let Some(selection) = e.downcast::<SelectionExpr>() {
            return self.bit_field_value(selection.get().selected.node().must());
        }
        match e.kind {
            ExprKind::Assign => {
                let assign = e.cast::<BinaryExpr>();
                return if assign.op == TokenKind::OP_ASS {
                    self.bit_field_assignment(assign)
                } else {
                    self.bit_field_compound_assignment(assign)
                };
            }
            ExprKind::Unary => return self.bit_field_increment(e.cast::<UnaryExpr>(), true),
            ExprKind::Binary => {
                let comma = e.cast::<BinaryExpr>();
                if comma.op == TokenKind::OP_COMMA {
                    crate::compat::cpp_try!(self.discard(comma.get().left.get().must()));
                    return self.bit_field_value(comma.get().right.get().must());
                }
            }
            _ => {
                let mut found = false;
                let access = self.bit_field_access(e, &mut found);
                if found {
                    let field = crate::compat::cpp_try!(
                        self.bit_field(self.designated_bit_field(e).must(), e.location)
                    );
                    let unit = crate::compat::cpp_try!(self.bit_field_unit(access, e, &field));
                    return self.read_bit_field(&field, &unit, true);
                }
            }
        }
        Err(crate::compat::cpp_try!(LoweringError::new(
            e.location,
            c"a bit-field glvalue outside the supported forms",
        ))
        .into())
    }
    pub fn bit_field_assignment(
        &self,
        expr: Node<'u, BinaryExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let mut update = self.assignment_update(expr);
        self.update_bit_field(expr.get().left.get().must(), &mut update, None)
    }
    pub fn bit_field_compound_assignment(
        &self,
        expr: Node<'u, BinaryExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let mut update = self.assignment_update(expr);
        self.update_bit_field(expr.get().left.get().must(), &mut update, None)
    }
    pub fn assignment_update(&self, expr: Node<'u, BinaryExpr>) -> BitFieldUpdate<'u> {
        let mut update: BitFieldUpdate<'u> = crate::compat::zeroed::zeroed();
        update.source = Some(expr);
        update.location = expr.base_.location;
        if expr.op == TokenKind::OP_ASS {
            update.kind = BitFieldUpdateKind::Assign;
            return update;
        }
        update.kind = BitFieldUpdateKind::Compound;
        update.operation = expr.get().base_.facts.get().must().target();
        update.op = (match expr.op {
            TokenKind::OP_PLUSASS => TokenKind::OP_PLUS,
            TokenKind::OP_MINUSASS => TokenKind::OP_MINUS,
            TokenKind::OP_STARASS => TokenKind::OP_STAR,
            TokenKind::OP_DIVASS => TokenKind::OP_DIV,
            TokenKind::OP_MODASS => TokenKind::OP_MOD,
            TokenKind::OP_XORASS => TokenKind::OP_XOR,
            TokenKind::OP_BANDASS => TokenKind::OP_AMP,
            TokenKind::OP_BORASS => TokenKind::OP_BOR,
            TokenKind::OP_LSHIFTASS => TokenKind::OP_LSHIFT,
            TokenKind::OP_RSHIFTASS => TokenKind::OP_RSHIFT,
            _ => expr.op,
        })
        .0 as u32;
        update
    }
    pub fn bit_field_increment(
        &self,
        expr: Node<'u, UnaryExpr>,
        prefix: bool,
    ) -> Result<RValue, EmissionFailure> {
        let mut update: BitFieldUpdate<'u> = crate::compat::zeroed::zeroed();
        update.kind = BitFieldUpdateKind::Increment;
        update.decrement = expr.op == TokenKind::OP_DEC;
        update.prefix = prefix;
        update.location = expr.base_.location;
        self.update_bit_field(expr.get().operand.get().must(), &mut update, None)
    }
    pub fn update_operand(
        &self,
        update: &mut BitFieldUpdate<'u>,
        capture: Option<&AsmOutputCapture<'u>>,
    ) -> Result<RValue, EmissionFailure> {
        if update.kind == BitFieldUpdateKind::Capture {
            return Ok(capture.must().empty);
        }
        if update.evaluated || update.kind == BitFieldUpdateKind::Increment {
            return Ok(update.right);
        }
        update.evaluated = true;
        let source = update.source.must();
        let right = source.get().right.get().must();
        if update.kind == BitFieldUpdateKind::Compound {
            update.right =
                crate::compat::cpp_try!(self.operand(right, ConversionContext::CompoundAssignment));
            return Ok(update.right);
        }
        if let Some(list) = right.downcast::<BracedInitList>() {
            let list = list.get();
            update.right = if list.elements.empty() {
                crate::compat::cpp_try!(self.zero_value(update.r#type.must()))
            } else {
                crate::compat::cpp_try!(self.operand(
                    list.elements.get(0).must().get().must(),
                    ConversionContext::BitFieldAssignment,
                ))
            };
        } else {
            update.right =
                crate::compat::cpp_try!(self.operand(right, ConversionContext::BitFieldAssignment));
        }
        Ok(update.right)
    }
    #[inline(never)]
    pub fn update_bit_field(
        &self,
        target: Node<'u, Expr>,
        update: &mut BitFieldUpdate<'u>,
        mut capture: Option<&mut AsmOutputCapture<'u>>,
    ) -> Result<RValue, EmissionFailure> {
        let node = WithoutParentheses(target);
        if update.kind == BitFieldUpdateKind::Capture
            && (node.kind == ExprKind::Assign
                || node
                    .downcast::<UnaryExpr>()
                    .is_some_and(|step| matches!(step.op, TokenKind::OP_INC | TokenKind::OP_DEC)))
        {
            return AsmCaptureDesignator {
                lowering: *self,
                target: node,
                update,
                capture: capture.must(),
            }
            .capture_asm_designator();
        }
        if let Some(choice) = node.downcast::<ConditionalExpr>() {
            update.r#type = node.get().facts.get().must().r#type.get();
            crate::compat::cpp_try!(self.update_operand(update, capture.as_deref()));
            let then_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondThen));
            let else_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondElse));
            let end = crate::compat::cpp_try!(self.new_block(BlockKind::CondEnd));
            crate::compat::cpp_try!(self.begin_guard_scope());
            crate::compat::cpp_try!(self.branch_condition(
                choice.get().condition.get().must(),
                then_block,
                else_block,
                false,
            ));
            crate::compat::cpp_try!(self.place(then_block));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            let first = crate::compat::cpp_try!(self.update_bit_field(
                choice.get().then_expr.get().must(),
                update,
                capture.as_deref_mut(),
            ));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
            let mut slot: Place = crate::compat::zeroed::zeroed();
            slot.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Cond, first.r#type)
            ));
            crate::compat::cpp_try!(self.store(first.r#type, &first, &slot));
            crate::compat::cpp_try!(self.jump(end));
            crate::compat::cpp_try!(self.place(else_block));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            let mut second = crate::compat::cpp_try!(self.update_bit_field(
                choice.get().else_expr.get().must(),
                update,
                capture.as_deref_mut(),
            ));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
            if second.r#type != first.r#type {
                second = crate::compat::cpp_try!(self.copy(first.r#type, &second));
            }
            crate::compat::cpp_try!(self.store(first.r#type, &second, &slot));
            crate::compat::cpp_try!(self.jump(end));
            crate::compat::cpp_try!(self.place(end));
            self.guard_scopes_
                .set(self.guard_scopes_.get().wrapping_sub(1));
            return self.load(first.r#type, &slot);
        }
        if node
            .get()
            .facts
            .get()
            .is_none_or(|facts| facts.flags() & kBitField == 0)
        {
            return self.apply_object_update(node, update, capture);
        }
        let mut field: BitField<'u> = crate::compat::zeroed::zeroed();
        let mut unit: Place = crate::compat::zeroed::zeroed();
        if let Some(comma) = node.downcast::<BinaryExpr>()
            && comma.op == TokenKind::OP_COMMA
        {
            crate::compat::cpp_try!(self.discard(comma.get().left.get().must()));
            return self.update_bit_field(comma.get().right.get().must(), update, capture);
        }
        if !crate::compat::cpp_try!(self.resolve_bit_field(node, &mut field, &mut unit)) {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                node.location,
                c"a bit-field designator outside the supported forms",
            ))
            .into());
        }
        if update.kind == BitFieldUpdateKind::Increment
            && update.prefix
            && Self::side_effect_free(node, false, 0)
        {
            let old = crate::compat::cpp_try!(self.read_bit_field(&field, &unit, true));
            let ty = field
                .variable
                .must()
                .base
                .r#type
                .get()
                .must()
                .unqualified_type();
            let operation = self.field_operation_type(&field);
            let widened = if ptr::eq(operation, ty) {
                old
            } else {
                crate::compat::cpp_try!(self.convert(
                    &old,
                    ty,
                    operation,
                    ConversionContext::CompoundAssignment,
                    false,
                ))
            };
            let next = crate::compat::cpp_try!(self.stepped(
                &widened,
                operation,
                update.decrement,
                update.location,
            ));
            crate::compat::cpp_try!(self.resolve_bit_field(node, &mut field, &mut unit));
            let value = crate::compat::cpp_try!(self.to_unit(&field, &next, operation));
            return self.write_bit_field(&field, &unit, &value, true);
        }
        self.apply_bit_field_update(&field, &unit, update, capture)
    }
    pub fn resolve_bit_field(
        &self,
        target: Node<'u, Expr>,
        field: &mut BitField<'u>,
        unit: &mut Place,
    ) -> Result<bool, EmissionFailure> {
        let e = WithoutParentheses(target);
        if let Some(selection) = e.downcast::<SelectionExpr>() {
            return self.resolve_bit_field(selection.get().selected.node().must(), field, unit);
        }
        match e.kind {
            ExprKind::Binary => {
                let comma = e.cast::<BinaryExpr>();
                if comma.op == TokenKind::OP_COMMA {
                    crate::compat::cpp_try!(self.discard(comma.get().left.get().must()));
                    return self.resolve_bit_field(comma.get().right.get().must(), field, unit);
                }
            }
            ExprKind::Conditional => return Ok(false),
            ExprKind::Assign | ExprKind::Unary => {
                let mut inner: BitFieldUpdate<'u> = crate::compat::zeroed::zeroed();
                let operand;
                if e.kind == ExprKind::Unary {
                    let step = e.cast::<UnaryExpr>();
                    if step.op != TokenKind::OP_INC && step.op != TokenKind::OP_DEC {
                        return Err(crate::compat::cpp_try!(LoweringError::new(
                            e.location,
                            c"a bit-field glvalue outside the supported forms",
                        ))
                        .into());
                    }
                    inner.kind = BitFieldUpdateKind::Increment;
                    inner.decrement = step.op == TokenKind::OP_DEC;
                    inner.prefix = true;
                    inner.location = e.location;
                    operand = step.get().operand.get().must();
                } else {
                    let assign = e.cast::<BinaryExpr>();
                    inner = self.assignment_update(assign);
                    operand = assign.get().left.get().must();
                }
                if !crate::compat::cpp_try!(self.resolve_bit_field(operand, field, unit)) {
                    return Ok(false);
                }
                crate::compat::cpp_try!(self.apply_bit_field_update(field, unit, &mut inner, None));
                return Ok(true);
            }
            _ => {
                let mut found = false;
                let access = self.bit_field_access(e, &mut found);
                if found {
                    *field = crate::compat::cpp_try!(
                        self.bit_field(self.designated_bit_field(e).must(), e.location)
                    );
                    *unit = crate::compat::cpp_try!(self.bit_field_unit(access, e, field));
                    return Ok(true);
                }
            }
        }
        Err(crate::compat::cpp_try!(LoweringError::new(
            e.location,
            c"a bit-field glvalue outside the supported forms",
        ))
        .into())
    }
    #[inline(never)]
    pub fn apply_bit_field_update(
        &self,
        field: &BitField<'u>,
        unit: &Place,
        update: &mut BitFieldUpdate<'u>,
        capture: Option<&mut AsmOutputCapture<'u>>,
    ) -> Result<RValue, EmissionFailure> {
        let variable = field.variable.must();
        let ty = variable.base.r#type.get().must();
        update.r#type = Some(ty);
        match update.kind {
            BitFieldUpdateKind::Capture => AsmCaseCapture {
                lowering: *self,
                capture: capture.must(),
                field: Some(field),
                place: unit,
                ty,
            }
            .capture_asm_case(),
            BitFieldUpdateKind::Assign => {
                let operand =
                    crate::compat::cpp_try!(self.update_operand(update, capture.as_deref()));
                let fitted = crate::compat::cpp_try!(self.fit(&operand, ty));
                let value = crate::compat::cpp_try!(self.to_unit(field, &fitted, ty));
                self.write_bit_field(field, unit, &value, true)
            }
            BitFieldUpdateKind::Compound => {
                let old = crate::compat::cpp_try!(self.read_bit_field(field, unit, true));
                let right =
                    crate::compat::cpp_try!(self.update_operand(update, capture.as_deref()));
                let unqualified = ty.unqualified_type();
                let operation = update.operation.must();
                let widened = crate::compat::cpp_try!(self.convert(
                    &old,
                    unqualified,
                    operation,
                    ConversionContext::CompoundAssignment,
                    false,
                ));
                let mut result = crate::compat::cpp_try!(
                    self.arithmetic_op(update.op, operation, &widened, &right,)
                );
                let converted = crate::compat::cpp_try!(self.convert(
                    &result,
                    operation,
                    unqualified,
                    ConversionContext::CompoundAssignment,
                    false,
                ));
                let fitted = crate::compat::cpp_try!(self.fit(&converted, unqualified));
                result = crate::compat::cpp_try!(self.to_unit(field, &fitted, unqualified));
                self.write_bit_field(field, unit, &result, true)
            }
            _ => {
                let old = crate::compat::cpp_try!(self.read_bit_field(field, unit, true));
                let operation = self.field_operation_type(field);
                let unqualified = ty.unqualified_type();
                let widened = if ptr::eq(operation, unqualified) {
                    old
                } else {
                    crate::compat::cpp_try!(self.convert(
                        &old,
                        unqualified,
                        operation,
                        ConversionContext::CompoundAssignment,
                        false,
                    ))
                };
                let next = crate::compat::cpp_try!(self.stepped(
                    &widened,
                    operation,
                    update.decrement,
                    update.location,
                ));
                let value = crate::compat::cpp_try!(self.to_unit(field, &next, operation));
                let written =
                    crate::compat::cpp_try!(self.write_bit_field(field, unit, &value, true));
                Ok(if update.prefix { written } else { old })
            }
        }
    }
    pub fn apply_object_update(
        &self,
        target: Node<'u, Expr>,
        update: &mut BitFieldUpdate<'u>,
        capture: Option<&mut AsmOutputCapture<'u>>,
    ) -> Result<RValue, EmissionFailure> {
        let ty = target.get().facts.get().must().r#type.get().must();
        let place = self.glvalue(target)?;
        self.apply_object_update_at(ty, &place, update, capture)
    }
    #[inline(never)]
    pub fn apply_object_update_at(
        &self,
        ty: &'u Type,
        place: &Place,
        update: &mut BitFieldUpdate<'u>,
        capture: Option<&mut AsmOutputCapture<'u>>,
    ) -> Result<RValue, EmissionFailure> {
        let storage = self.lowering_.storage_type(ty)?;
        update.r#type = Some(ty);
        match update.kind {
            BitFieldUpdateKind::Capture => AsmCaseCapture {
                lowering: *self,
                capture: capture.must(),
                field: None,
                place,
                ty,
            }
            .capture_asm_case(),
            BitFieldUpdateKind::Assign => {
                let operand =
                    crate::compat::cpp_try!(self.update_operand(update, capture.as_deref()));
                let value = crate::compat::cpp_try!(self.fit(&operand, ty));
                crate::compat::cpp_try!(self.store(storage, &value, place));
                Ok(value)
            }
            BitFieldUpdateKind::Compound => {
                let unqualified = ty.unqualified_type();
                let operation = update.operation.must();
                let old = crate::compat::cpp_try!(self.load(storage, place));
                let right =
                    crate::compat::cpp_try!(self.update_operand(update, capture.as_deref()));
                let converted = crate::compat::cpp_try!(self.convert(
                    &old,
                    unqualified,
                    operation,
                    ConversionContext::CompoundAssignment,
                    false,
                ));
                let mut result = crate::compat::cpp_try!(
                    self.arithmetic_op(update.op, operation, &converted, &right,)
                );
                let converted = crate::compat::cpp_try!(self.convert(
                    &result,
                    operation,
                    unqualified,
                    ConversionContext::CompoundAssignment,
                    false,
                ));
                result = crate::compat::cpp_try!(self.fit(&converted, unqualified));
                crate::compat::cpp_try!(self.store(storage, &result, place));
                Ok(result)
            }
            _ => {
                let old = crate::compat::cpp_try!(self.load(storage, place));
                let next = crate::compat::cpp_try!(self.stepped(
                    &old,
                    ty,
                    update.decrement,
                    update.location,
                ));
                crate::compat::cpp_try!(self.store(storage, &next, place));
                Ok(if update.prefix { next } else { old })
            }
        }
    }
    #[inline(never)]
    pub fn path_address(&self, path: &AddressPath) -> Result<Value, EmissionFailure> {
        let mut address = match path.root {
            AddressPathRoot::Storage => {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = path.base;
                crate::compat::cpp_try!(self.address_of(&place))
            }
            AddressPathRoot::This => crate::compat::cpp_try!(self.this_pointer(0)),
            _ => path.base,
        };
        let i64 = IrType::scalar(IrKind::I64);
        let mut i = path.first_step;
        while i < self.path_steps_.len() {
            let step = self.path_steps_.at(i);
            match step.kind {
                PathStepKind::Field => {
                    address = crate::compat::cpp_try!(self.field_address(address, step.amount));
                    if step.untyped {
                        crate::compat::cpp_try!(self.mark_untyped(address));
                    }
                }
                PathStepKind::Base => {
                    let offset = crate::compat::cpp_try!(self.integer(i64, step.amount));
                    address = crate::compat::cpp_try!(self.index(
                        IrType::scalar(IrKind::I8),
                        IPK_NONE.0,
                        address,
                        &offset,
                    ))
                    .value;
                }
                PathStepKind::Element => {
                    let offset = crate::compat::cpp_try!(self.integer(i64, step.amount));
                    address = crate::compat::cpp_try!(self.index(
                        step.element,
                        IPK_ARRAY_ELEMENT.0,
                        address,
                        &offset,
                    ))
                    .value;
                }
                PathStepKind::ScaledElement => {
                    address = crate::compat::cpp_try!(self.element_address(
                        address,
                        step.amount,
                        step.size,
                    ))
                }
            }
            i += 1;
        }
        Ok(address)
    }
    pub fn element_step(
        &self,
        element: &'u Type,
        location: u32,
    ) -> Result<PathStep, EmissionFailure> {
        if element.kind != SK::Array && ClassOfRef(element).is_some() {
            return Ok(PathStep {
                kind: PathStepKind::ScaledElement,
                amount: 0,
                element: IrType::scalar(IrKind::Void),
                size: crate::compat::cpp_try!(self.lowering_.size_of(element, location)),
                untyped: false,
            });
        }
        Ok(PathStep {
            kind: PathStepKind::Element,
            amount: 0,
            element: crate::compat::cpp_try!(self.lowering_.storage_type(element)),
            size: 0,
            untyped: false,
        })
    }
    pub fn member_operand(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        self.operand(expr, ConversionContext::MemberInitialization)
    }
    pub fn member_end_bits(
        &self,
        member: &'u DataMember,
        location: u32,
    ) -> Result<u64, EmissionFailure> {
        let variable = member.variable.get_as::<VariableEntity>().must();
        if member.bit_field.get() {
            return Ok(crate::compat::cpp_try!(
                self.lowering_.member_bit_offset(variable, location)
            )
            .wrapping_add(member.width.get()));
        }
        let ty = variable.base.r#type.get().must();
        let size = if ty.is_reference() {
            u64::from(self.program_.pointer_type().pointer_bytes())
        } else {
            crate::compat::cpp_try!(self.lowering_.size_of(ty, location))
        };
        let offset = crate::compat::cpp_try!(self.lowering_.member_offset(variable, location));
        Ok(offset.wrapping_add(size).wrapping_mul(8))
    }
    #[inline(never)]
    pub fn initialize_bit_field(
        &self,
        (member, variable): (&'u DataMember, &'u VariableEntity),
        path: &AddressPath,
        element: Option<Node<'u, Expr>>,
        value_first: bool,
        location: u32,
        cv: u8,
    ) -> Result<(), EmissionFailure> {
        let _ = member;
        let field = crate::compat::cpp_try!(self.bit_field(variable, location));
        let ty = variable.base.r#type.get().must();
        let mut value = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        if value_first {
            value = if let Some(element) = element {
                let operand = crate::compat::cpp_try!(self.member_operand(element));
                crate::compat::cpp_try!(self.fit(&operand, ty))
            } else {
                crate::compat::cpp_try!(self.zero_value(ty))
            };
        }
        let mut unit: Place = crate::compat::zeroed::zeroed();
        let whole = !field.shared
            && self.bit_unit_.get() != field.unit_offset.wrapping_add(1)
            && field.unit_offset.wrapping_mul(8) >= self.bit_high_.get()
            && field
                .unit_offset
                .wrapping_mul(8)
                .wrapping_add(integer_bits(field.unit.kind()) as u64)
                <= self.bit_limit_.get();
        crate::compat::cpp_try!(self.path_steps_.push(PathStep {
            kind: PathStepKind::Field,
            amount: field.unit_offset,
            element: IrType::scalar(IrKind::Void),
            size: 0,
            untyped: false,
        }));
        unit.storage = crate::compat::cpp_try!(self.path_address(path));
        self.path_steps_.pop();
        if !value_first {
            value = if let Some(element) = element {
                let operand = crate::compat::cpp_try!(self.member_operand(element));
                crate::compat::cpp_try!(self.fit(&operand, ty))
            } else {
                crate::compat::cpp_try!(self.zero_value(ty))
            };
        }
        let qualified = crate::compat::cpp_try!(
            self.lowering_
                .unit_graph()
                .types
                .qualified(ty, cv & kVolatile)
        );
        Self::qualify(&mut unit, qualified);
        unit.untyped = true;
        let mut storage = field.declared;
        if integer_bits(field.unit.kind()) != integer_bits(field.declared.kind()) {
            storage = field.unit;
            value = crate::compat::cpp_try!(self.to_unit(&field, &value, ty));
        }
        let mask = crate::compat::cpp_try!(
            self.integer_bits(storage, &FieldMask(storage, field.width, 0, false))
        );
        let masked = crate::compat::cpp_try!(self.binary(BinaryOp::And, storage, &mask, &value, 0));
        if whole {
            let mut positioned = masked;
            if field.shift != 0 {
                let shift = crate::compat::cpp_try!(self.integer(storage, field.shift as u64));
                positioned = crate::compat::cpp_try!(self.binary(
                    BinaryOp::Shl,
                    storage,
                    &masked,
                    &shift,
                    0
                ));
            }
            crate::compat::cpp_try!(self.store_unit(&field, storage, &positioned, &unit));
        } else {
            crate::compat::cpp_try!(self.merge_bit_field(&field, storage, &unit, &masked));
        }
        self.bit_unit_.set(field.unit_offset.wrapping_add(1));
        Ok(())
    }
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub(super) fn runs_no_constructor(
        &self,
        mut ty: &'u Type,
        depth: u32,
    ) -> Result<bool, SymbolFailure> {
        while let Some(element) = ty.array_element() {
            ty = element;
        }
        let entity = if ty.is_reference() {
            None
        } else {
            ty.unqualified_type().class_entity()
        };
        let Some(entity) = entity else {
            return Ok(true);
        };
        if !entity.bases.is_null() {
            return Ok(false);
        }
        let known = self.constructor_free_.find(ptr::from_ref(entity).cast());
        if known != PointerMap::kMissing {
            return Ok(known == 1);
        }
        if depth > 64 {
            return Ok(false);
        }
        let mut free = IsAggregateClass(entity);
        let mut cut = false;
        let mut next = entity.members.get();
        while let Some(member) = next
            && free
        {
            let variable = member.variable.get().must();
            if variable.name.is_null()
                || crate::compat::cpp_try!(
                    self.runs_no_constructor(variable.r#type.get().must(), depth.wrapping_add(1),)
                )
            {
                next = member.next.get();
                continue;
            }
            free = false;
            let inner = FunctionLowering::object_class(variable.r#type.get().must());
            cut = inner.is_some_and(|class| {
                self.constructor_free_.find(ptr::from_ref(class).cast()) == PointerMap::kMissing
            });
            next = member.next.get();
        }
        if !cut {
            crate::compat::cpp_try!(
                self.constructor_free_
                    .set(ptr::from_ref(entity).cast(), if free { 1 } else { 2 })
            );
        }
        Ok(free)
    }
    #[inline(never)]
    pub fn empty_list_constructs(
        &self,
        entity: &'u ClassEntity,
        depth: u32,
    ) -> Result<bool, SymbolFailure> {
        self.empty_aggregate_list_constructs(entity, depth)
    }
    pub(super) fn empty_aggregate_list_constructs(
        &self,
        entity: &'u ClassEntity,
        depth: u32,
    ) -> Result<bool, SymbolFailure> {
        if !entity.bases.is_null() {
            return Ok(true);
        }
        let known = self
            .empty_list_constructs_
            .find(ptr::from_ref(entity).cast());
        if known != PointerMap::kMissing {
            return Ok(known == 1);
        }
        if depth > 64 {
            return Ok(true);
        }
        let mut constructs = false;
        let mut cut = false;
        let mut next = entity.members.get();
        while let Some(member) = next
            && !constructs
        {
            let ty = member.variable.get().must().r#type.get().must();
            let cls = if ty.is_reference() {
                None
            } else {
                FunctionLowering::object_class(ty)
            };
            let Some(cls) = cls else {
                next = member.next.get();
                continue;
            };
            if !IsAggregateClass(cls) {
                constructs = cls
                    .default_constructor
                    .get()
                    .is_none_or(|ctor| !ctor.trivial.get());
            } else if crate::compat::cpp_try!(
                self.empty_aggregate_list_constructs(cls, depth.wrapping_add(1))
            ) {
                constructs = true;
                cut = self.empty_list_constructs_.find(ptr::from_ref(cls).cast())
                    == PointerMap::kMissing;
            }
            next = member.next.get();
        }
        if !cut {
            crate::compat::cpp_try!(
                self.empty_list_constructs_
                    .set(ptr::from_ref(entity).cast(), if constructs { 1 } else { 2 })
            );
        }
        Ok(constructs)
    }
    pub fn moved_fields(
        &self,
        ty: &'u Type,
        offset: u64,
        fields: &mut Vec<MovedField>,
    ) -> Result<bool, SymbolFailure> {
        if ty.cv & (kVolatile | kAtomic) != 0 {
            return Ok(false);
        }
        let ty = ty.unqualified_type();
        match ty.kind {
            SK::Fundamental
            | SK::Enum
            | SK::Pointer
            | SK::LValueReference
            | SK::RValueReference => {
                let stored = crate::compat::cpp_try!(self.storage_type(ty));
                let kind = stored.kind();
                if fields.len() == kMovedFields
                    || kind == IrKind::Void
                    || kind == IrKind::I1
                    || kind == IrKind::I128
                    || kind == IrKind::F80
                    || kind == IrKind::V128
                    || kind == IrKind::Obj
                {
                    return Ok(false);
                }
                let bytes = crate::compat::cpp_try!(self.size_of(ty, 0));
                crate::compat::cpp_try!(vector::push(
                    fields,
                    MovedField {
                        offset,
                        bytes,
                        r#type: stored,
                    },
                ));
                Ok(true)
            }
            SK::Complex => {
                let elem = ty.element_type().must();
                let part = crate::compat::cpp_try!(self.size_of(elem, 0));
                Ok(
                    crate::compat::cpp_try!(self.moved_fields(elem, offset, fields))
                        && crate::compat::cpp_try!(self.moved_fields(
                            elem,
                            offset.wrapping_add(part),
                            fields,
                        )),
                )
            }
            SK::Array => {
                if ty.bound == 0 || ty.bound > kMovedFields as u64 {
                    return Ok(false);
                }
                let elem = ty.element_type().must();
                let element = crate::compat::cpp_try!(self.size_of(elem, 0));
                for i in 0..ty.bound {
                    if !crate::compat::cpp_try!(self.moved_fields(
                        elem,
                        offset.wrapping_add(i.wrapping_mul(element)),
                        fields,
                    )) {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            SK::Class => {
                let entity = ty.class_entity().must();
                if entity.dynamic.get()
                    || entity.packed.get()
                    || entity.may_alias.get()
                    || entity.contains_volatile_or_union.get()
                {
                    return Ok(false);
                }
                let mut next = entity.bases.get();
                while let Some(base) = next {
                    if base.is_virtual.get()
                        || !crate::compat::cpp_try!(self.moved_fields(
                            base.entity().r#type.get().must(),
                            offset.wrapping_add(base.offset.get()),
                            fields,
                        ))
                    {
                        return Ok(false);
                    }
                    next = base.next.get();
                }
                let mut next = entity.members.get();
                while let Some(member) = next {
                    if member.bit_field.get()
                        || member.packed.get()
                        || member.overlapping.get()
                        || !crate::compat::cpp_try!(self.moved_fields(
                            member.variable.get().must().r#type.get().must(),
                            offset.wrapping_add(member.offset.get() / 8),
                            fields,
                        ))
                    {
                        return Ok(false);
                    }
                    next = member.next.get();
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}
