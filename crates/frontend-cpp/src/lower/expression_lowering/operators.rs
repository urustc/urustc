use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn keyword_literal(
        &self,
        expr: Node<'u, KeywordLiteralExpr>,
    ) -> Result<RValue, EmissionFailure> {
        match expr.keyword {
            TokenKind::KW_TRUE => Ok(crate::compat::cpp_try!(
                self.integer(Type::scalar(TypeKind::U8), 1)
            )),
            TokenKind::KW_FALSE => Ok(crate::compat::cpp_try!(
                self.integer(Type::scalar(TypeKind::U8), 0)
            )),
            TokenKind::KW_NULLPTR => Ok(crate::compat::cpp_try!(
                self.integer(self.program_.pointer_type(), 0)
            )),
            _ => {
                let ty = expr
                    .get()
                    .base_
                    .facts
                    .get()
                    .and_then(|facts| facts.r#type.get());
                let value = if let Some(ty) = ty
                    && ty.kind == SK::Pointer
                {
                    crate::compat::cpp_try!(
                        self.object_pointer_as(
                            ty.element_type()
                                .must()
                                .unqualified_type()
                                .class_entity()
                                .must(),
                            expr.base_.location,
                        )
                    )
                } else {
                    crate::compat::cpp_try!(self.object_pointer(expr.base_.location))
                };
                Ok(RValue {
                    value,
                    r#type: self.program_.pointer_type(),
                })
            }
        }
    }
    #[inline(never)]
    pub fn size_query(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().facts.get().must();
        if expr.kind == ExprKind::Sizeof && facts.flags() & kRuntimeSize != 0 {
            let target = facts.target().must();
            let location = expr.location;
            if facts.flags() & kRuntimeSizeOperand != 0 {
                crate::compat::cpp_try!(
                    self.glvalue(expr.cast::<SizeofExpr>().get().operand.get().must())
                );
                return self.runtime_array_size(target, location);
            }
            let bounds = self
                .lowering_
                .unit_graph()
                .runtime_bounds_ref(expr.as_ptr().cast());
            return self.evaluate_runtime_bounds(bounds, Some(target), location);
        }
        let storage =
            crate::compat::cpp_try!(self.lowering_.storage_type(facts.r#type.get().must()));
        self.constant(storage, facts.value())
    }
}
pub(super) fn contraction_product<'u>(
    sum: Node<'u, BinaryExpr>,
    operand: Node<'u, Expr>,
) -> Option<Node<'u, BinaryExpr>> {
    let ty = sum
        .get()
        .base_
        .facts
        .get()
        .must()
        .r#type
        .get()
        .must()
        .unqualified_type();
    if sum.op != TokenKind::OP_PLUS
        || ty.kind != SK::Fundamental
        || (ty.fundamental != FundamentalType::Float && ty.fundamental != FundamentalType::Double)
    {
        return None;
    }
    let product = WithoutParentheses(operand);
    if product.kind != ExprKind::Binary
        || !ptr::eq(
            product
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type(),
            ty,
        )
    {
        return None;
    }
    let binary = product.cast::<BinaryExpr>();
    if binary.op == TokenKind::OP_STAR {
        Some(binary)
    } else {
        None
    }
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn binary_expression(&self, expr: Node<'u, BinaryExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        if facts.flags() & super::super::expression_facts_h::kTypeIdentity != 0 {
            return self.type_identity(expr);
        }
        if facts.flags() & kOperatorCall != 0 {
            return self.operator_call(expr.upcast(), Value::none());
        }
        if expr.op == TokenKind::OP_COMMA {
            crate::compat::cpp_try!(self.discard(expr.get().left.get().must()));
            return self.rvalue(expr.get().right.get().must());
        }
        if expr.op == TokenKind::OP_LAND || expr.op == TokenKind::OP_LOR {
            return self.logical_value(expr);
        }
        if expr.op == TokenKind::OP_DOTSTAR || expr.op == TokenKind::OP_ARROWSTAR {
            let place = crate::compat::cpp_try!(self.member_pointer_place(expr));
            let storage =
                crate::compat::cpp_try!(self.lowering_.storage_type(facts.r#type.get().must()));
            return self.load(storage, &place);
        }
        if self.bfloat_operation(expr.upcast()) {
            return self.bfloat_arithmetic(expr.upcast());
        }
        let base = self.spine_.len();
        let mut node = expr;
        loop {
            crate::compat::cpp_try!(self.spine_.push(node));
            let left = WithoutParentheses(node.get().left.get().must());
            if left.kind != ExprKind::Binary
                || !IsChainable(left.cast::<BinaryExpr>().op)
                || left.get().facts.get().must().flags()
                    & (kOperatorCall
                        | super::super::expression_facts_h::kTypeIdentity
                        | kUserConverted
                        | super::super::expression_facts_h::kRewrittenComparison)
                    != 0
                || self.bfloat_operation(left)
            {
                break;
            }
            node = left.cast();
        }
        let mut value: RValue = crate::compat::zeroed::zeroed();
        let mut known = false;
        let mut i = self.spine_.len();
        while i > base {
            i -= 1;
            let current = self.spine_.at(i);
            let left = if known { Some(&value) } else { None };
            let parent = if self.float_contract() && current.op == TokenKind::OP_STAR && i > base {
                Some(self.spine_.at(i - 1))
            } else {
                None
            };
            value = if let Some(parent) = parent
                && contraction_product(parent, parent.get().left.get().must()) == Some(current)
            {
                let result =
                    crate::compat::cpp_try!(self.contracted_sum(parent, current, left, false));
                i -= 1;
                result
            } else if IsComparisonOperator(current.op) {
                crate::compat::cpp_try!(self.comparison(current, left))
            } else {
                crate::compat::cpp_try!(self.arithmetic(current, left))
            };
            known = true;
        }
        self.spine_.truncate(base);
        Ok(value)
    }
    pub(super) fn contracted_sum(
        &self,
        sum: Node<'u, BinaryExpr>,
        product: Node<'u, BinaryExpr>,
        left: Option<&RValue>,
        product_on_right: bool,
    ) -> Result<RValue, EmissionFailure> {
        let addend = if product_on_right {
            sum.get().left.get().must()
        } else {
            sum.get().right.get().must()
        };
        let mut third;
        if product_on_right {
            let value = if let Some(left) = left {
                *left
            } else {
                crate::compat::cpp_try!(self.rvalue(addend))
            };
            third = crate::compat::cpp_try!(self.apply_conversion(
                addend,
                &value,
                ConversionContext::Additive,
            ));
        } else {
            third = RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            };
        }
        let product_left = product.get().left.get().must();
        let first = if let Some(left) = left.filter(|_| !product_on_right) {
            *left
        } else {
            crate::compat::cpp_try!(self.rvalue(product_left))
        };
        let first = crate::compat::cpp_try!(self.apply_conversion(
            product_left,
            &first,
            ConversionContext::Operand,
        ));
        let product_right = product.get().right.get().must();
        let second = crate::compat::cpp_try!(self.rvalue(product_right));
        let second = crate::compat::cpp_try!(self.apply_conversion(
            product_right,
            &second,
            ConversionContext::Operand,
        ));
        if !product_on_right {
            let value = crate::compat::cpp_try!(self.rvalue(addend));
            third = crate::compat::cpp_try!(self.apply_conversion(
                addend,
                &value,
                ConversionContext::Additive,
            ));
        }
        let ty = crate::compat::cpp_try!(
            self.lowering_
                .storage_type(sum.get().base_.facts.get().must().r#type.get().must())
        );
        let mut inst = super::super::lowir_builder_cpp::make_instruction(
            super::super::lowir_types_h::Opcode::FusedMultiplyAdd,
            ty,
        );
        inst.ops[0] = first.value;
        inst.ops[1] = second.value;
        inst.ops[2] = third.value;
        Ok(RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, ty)),
            r#type: ty,
        })
    }
    #[inline(never)]
    pub fn arithmetic(
        &self,
        expr: Node<'u, BinaryExpr>,
        left_value: Option<&RValue>,
    ) -> Result<RValue, EmissionFailure> {
        let left_expr = expr.get().left.get().must();
        let right_expr = expr.get().right.get().must();
        if self.float_contract()
            && let Some(product) = contraction_product(expr, right_expr)
        {
            return self.contracted_sum(expr, product, left_value, true);
        }
        let ty = expr.get().base_.facts.get().must().r#type.get().must();
        let left_facts = WithoutParentheses(left_expr).get().facts.get().must();
        let right_facts = WithoutParentheses(right_expr).get().facts.get().must();
        let types = &self.lowering_.unit_graph().types;
        let left_type = crate::compat::cpp_try!(DecayedType(types, left_facts.r#type.get().must()));
        let right_type =
            crate::compat::cpp_try!(DecayedType(types, right_facts.r#type.get().must()));
        if expr.op == TokenKind::OP_PLUS || expr.op == TokenKind::OP_MINUS {
            let left_pointer = IsPointerType(left_type);
            let right_pointer = IsPointerType(right_type);
            if left_pointer && right_pointer {
                let left = if let Some(v) = left_value {
                    *v
                } else {
                    crate::compat::cpp_try!(self.rvalue(left_expr))
                };
                let right = crate::compat::cpp_try!(self.rvalue(right_expr));
                return self.pointer_difference(&left, &right, left_type, expr.base_.location);
            }
            if left_pointer || right_pointer {
                let left = if let Some(v) = left_value {
                    *v
                } else {
                    crate::compat::cpp_try!(self.rvalue(left_expr))
                };
                let right = crate::compat::cpp_try!(self.rvalue(right_expr));
                if left_pointer {
                    return self.pointer_offset(
                        (&left, &right),
                        right_type,
                        left_type,
                        expr.op == TokenKind::OP_MINUS,
                        IsLiteralExpression(right_expr),
                        expr.base_.location,
                    );
                }
                return self.pointer_offset(
                    (&right, &left),
                    left_type,
                    right_type,
                    false,
                    IsLiteralExpression(left_expr),
                    expr.base_.location,
                );
            }
        }
        let additive = expr.op == TokenKind::OP_PLUS || expr.op == TokenKind::OP_MINUS;
        let context = if additive {
            ConversionContext::Additive
        } else {
            ConversionContext::Operand
        };
        let mut left = if let Some(v) = left_value {
            *v
        } else {
            crate::compat::cpp_try!(self.rvalue(left_expr))
        };
        let mut right = crate::compat::cpp_try!(self.rvalue(right_expr));
        left = crate::compat::cpp_try!(self.apply_conversion(
            left_expr,
            &left,
            if additive && IsSizeQuery(right_expr) {
                ConversionContext::BesideSize
            } else {
                context
            },
        ));
        right = crate::compat::cpp_try!(self.apply_conversion(
            right_expr,
            &right,
            if additive && IsSizeQuery(left_expr) {
                ConversionContext::BesideSize
            } else {
                context
            },
        ));
        if ty.unqualified_type().kind == SK::Complex {
            let right_complex =
                crate::compat::cpp_try!(ConvertedType(types, right_facts)).kind == SK::Complex;
            let left_complex =
                crate::compat::cpp_try!(ConvertedType(types, left_facts)).kind == SK::Complex;
            return self.complex_arithmetic(
                expr.op,
                ty,
                &left,
                left_complex,
                &right,
                right_complex,
            );
        }
        if ty.unqualified_type().kind == SK::Vector {
            return self.vector_arithmetic(expr, &left, &right);
        }
        if expr.op == TokenKind::OP_LSHIFT || expr.op == TokenKind::OP_RSHIFT {
            let count = right_facts
                .conversion
                .borrow()
                .and_then(|c| c.result.borrow())
                .unwrap_or(right_type);
            let literal = IsLiteralExpression(right_expr);
            let signed = IsSigned(ty);
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            right = crate::compat::cpp_try!(self.convert_integer(
                &right,
                Some(count),
                storage,
                ConversionContext::Operand,
                signed,
                literal,
            ));
        }
        self.arithmetic_op(expr.op.0 as u32, ty, &left, &right)
    }
    pub fn pointer_offset(
        &self,
        (pointer, offset): (&RValue, &RValue),
        index_type: &'u SemanticType,
        pointer_type: &'u SemanticType,
        subtract: bool,
        literal: bool,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        use super::super::lowir_types_h::BinaryOp;
        let i64 = Type::scalar(TypeKind::I64);
        let mut count = crate::compat::cpp_try!(self.convert_integer(
            offset,
            Some(index_type),
            i64,
            ConversionContext::Additive,
            true,
            literal,
        ));
        let pointee = pointer_type.unqualified_type().element_type().must();
        let byte_stride =
            super::super::conversions_h::IsVoid(pointee) || pointee.kind == SK::Function;
        let size = if pointee.runtime_array() {
            0
        } else if byte_stride {
            1
        } else {
            crate::compat::cpp_try!(self.lowering_.size_of(pointee, location))
        };
        if pointee.runtime_array() {
            let extent = crate::compat::cpp_try!(self.runtime_array_size(pointee, location));
            let size_type = self
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::UnsignedLongInt);
            let factor = crate::compat::cpp_try!(self.convert_integer(
                &extent,
                size_type,
                i64,
                ConversionContext::Operand,
                true,
                false,
            ));
            count = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &count, &factor, 0));
        } else if size != 1 {
            let factor = crate::compat::cpp_try!(self.integer(i64, size));
            count = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &count, &factor, 0));
        }
        if subtract {
            let mut bits = 0;
            if size == 1 && self.is_integer_literal(&count, &mut bits) {
                count = crate::compat::cpp_try!(self.integer(i64, 0u64.wrapping_sub(bits)));
            } else {
                let zero = crate::compat::cpp_try!(self.integer(i64, 0));
                count = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &zero, &count, 0));
            }
        }
        let bounds = if byte_stride {
            super::super::lowir_model_h::IndexBounds::None
        } else {
            super::super::lowir_model_h::IndexBounds::InBounds
        };
        self.index_with_bounds(
            Type::scalar(TypeKind::I8),
            super::super::ir_symbol_model_h::IPK_NONE.0,
            pointer.value,
            &count,
            bounds,
        )
    }
    pub fn pointer_difference(
        &self,
        left: &RValue,
        right: &RValue,
        pointer_type: &'u SemanticType,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        use super::super::lowir_types_h::{BinaryOp, IF_EXACT, Opcode};
        let pointer = self.program_.pointer_type();
        let i64 = Type::scalar(if pointer.pointer_bytes() == 4 {
            TypeKind::I32
        } else {
            TypeKind::I64
        });
        let mut bytes =
            crate::compat::cpp_try!(self.binary(BinaryOp::Sub, pointer, left, right, 0));
        bytes.r#type = i64;
        let pointee = pointer_type.unqualified_type().element_type().must();
        if pointee.runtime_array() {
            let mut size = crate::compat::cpp_try!(self.runtime_array_size(pointee, location));
            size.r#type = i64;
            return self.binary(BinaryOp::Div, i64, &bytes, &size, IF_EXACT.0);
        }
        let size = if super::super::conversions_h::IsVoid(pointee) || pointee.kind == SK::Function {
            1
        } else {
            crate::compat::cpp_try!(self.lowering_.size_of(pointee, location))
        };
        if size == 1 {
            return Ok(bytes);
        }
        if size & size.wrapping_sub(1) == 0 {
            let mut shift = 0;
            while (1u64 << shift) < size {
                shift += 1;
            }
            let count = crate::compat::cpp_try!(self.integer(i64, shift));
            return self.binary(BinaryOp::Shr, i64, &bytes, &count, IF_EXACT.0);
        }
        let mut inst = super::super::lowir_builder_cpp::make_instruction(Opcode::Binary, i64);
        inst.sub = BinaryOp::Div.0;
        inst.flags = IF_EXACT.0;
        inst.ops[0] = bytes.value;
        inst.ops[1] = crate::compat::cpp_try!(self.integer(i64, size)).value;
        Ok(RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, i64)),
            r#type: i64,
        })
    }
    #[inline(never)]
    pub fn comparison(
        &self,
        expr: Node<'u, BinaryExpr>,
        left_value: Option<&RValue>,
    ) -> Result<RValue, EmissionFailure> {
        let left_expr = expr.get().left.get().must();
        let right_expr = expr.get().right.get().must();
        let left_facts = WithoutParentheses(left_expr).get().facts.get().must();
        let conversion = left_facts.conversion.borrow();
        let base_pointer = conversion.is_some_and(|conversion| {
            conversion.second == ValueConversion::DerivedToBase
                && conversion.form != ConversionForm::Reference
                && conversion.result.borrow().is_some_and(IsPointerType)
        });
        let mut left = if let Some(v) = left_value {
            *v
        } else {
            crate::compat::cpp_try!(self.rvalue(left_expr))
        };
        if base_pointer {
            left = crate::compat::cpp_try!(self.apply_conversion(
                left_expr,
                &left,
                ConversionContext::Comparison,
            ));
        }
        let mut right = crate::compat::cpp_try!(self.rvalue(right_expr));
        if !base_pointer {
            left = crate::compat::cpp_try!(self.apply_conversion(
                left_expr,
                &left,
                ConversionContext::Comparison,
            ));
        }
        right = crate::compat::cpp_try!(self.apply_conversion(
            right_expr,
            &right,
            ConversionContext::Comparison,
        ));
        let ty = if let Some(result) = conversion.and_then(|c| c.result.borrow()) {
            result
        } else {
            crate::compat::cpp_try!(DecayedType(
                &self.lowering_.unit_graph().types,
                left_facts.r#type.get().must(),
            ))
        };
        let result = expr.get().base_.facts.get().must().r#type.get().must();
        if result.unqualified_type().kind == SK::Vector {
            return self.vector_compare(expr, &left, &right);
        }
        if ty.unqualified_type().kind == SK::Complex {
            let equal = crate::compat::cpp_try!(self.complex_equal(
                expr.op == TokenKind::OP_EQ,
                ty,
                &left,
                &right,
            ));
            return self.logical_result(&equal, result);
        }
        self.scalar_comparison(expr.op, ty, &left, &right, result)
    }
    #[inline(never)]
    pub fn scalar_comparison(
        &self,
        op: TokenKind,
        ty: &'u SemanticType,
        left: &RValue,
        right: &RValue,
        result: &'u SemanticType,
    ) -> Result<RValue, EmissionFailure> {
        use super::super::lowir_types_h::ComparePredicate as P;
        let pointer = IsPointerType(ty) || IsNullptrType(ty);
        let is_unsigned =
            pointer || (!super::super::conversions_h::IsFloating(ty) && !IsSigned(ty));
        let predicate = match op {
            TokenKind::OP_EQ => P::Eq,
            TokenKind::OP_NE => P::Ne,
            TokenKind::OP_LT => {
                if is_unsigned {
                    P::Ult
                } else {
                    P::Lt
                }
            }
            TokenKind::OP_LE => {
                if is_unsigned {
                    P::Ule
                } else {
                    P::Le
                }
            }
            TokenKind::OP_GT => {
                if is_unsigned {
                    P::Ugt
                } else {
                    P::Gt
                }
            }
            _ => {
                if is_unsigned {
                    P::Uge
                } else {
                    P::Ge
                }
            }
        };
        if (left.r#type.is_object()
            || (self.lowering_.host_objects() && left.r#type.kind() == TypeKind::I128))
            && ty.unqualified_type().kind == SK::MemberPointer
        {
            return self.member_pointer_equal(left, right, predicate == P::Eq);
        }
        let relational = op != TokenKind::OP_EQ && op != TokenKind::OP_NE;
        if left.r#type.is_object()
            && super::super::program_lowering_h::SoftFloatOf(ty)
                != super::super::program_lowering_h::SoftFloat::None
        {
            return self.soft_compare_signaling(
                predicate,
                super::super::program_lowering_h::SoftFloatOf(ty),
                left,
                right,
                relational,
            );
        }
        let storage = if pointer {
            left.r#type
        } else {
            ComparisonType(
                left.r#type,
                crate::compat::cpp_try!(self.lowering_.storage_type(ty)),
            )
        };
        let value = crate::compat::cpp_try!(
            self.compare_signaling(predicate, storage, left, right, relational)
        );
        self.logical_result(&value, result)
    }
    #[inline(never)]
    pub fn assignment(&self, expr: Node<'u, BinaryExpr>) -> Result<Place, EmissionFailure> {
        let left_expr = expr.get().left.get().must();
        let right_expr = expr.get().right.get().must();
        let left_facts = WithoutParentheses(left_expr).get().facts.get().must();
        let ty = left_facts.r#type.get().must();
        let location = expr.base_.location;
        if ty.kind == SK::Class
            && self.lowering_.analyzer().c_source()
            && crate::compat::cpp_try!(self.lowering_.size_of(ty, location)) == 0
        {
            // The LowIR value has a scratch span. The empty record owns
            // no bytes in memory, even when it overlaps the next field.
            crate::compat::cpp_try!(self.discard(right_expr));
            let mut place = crate::compat::cpp_try!(self.glvalue(left_expr));
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            place.known = crate::compat::cpp_try!(self.zero_object_value(storage));
            place.has_known = true;
            return Ok(place);
        }
        let atomic_record =
            ty.cv & kAtomic != 0 && ty.kind == SK::Class && self.lowering_.analyzer().c_source();
        if !atomic_record
            && ty.cv & kVolatile != 0
            && ty.kind == SK::Class
            && self.lowering_.analyzer().c_source()
        {
            let source = WithoutParentheses(right_expr);
            let storage = self.lowering_.storage_type(ty)?;
            let mut snapshot: Place = crate::compat::zeroed::zeroed();
            snapshot.storage = Value::slot(self.generated_slot(SlotKind::Tmpobj, storage)?);
            let value = self.address_of(&snapshot)?;
            self.initialize_from(
                source,
                source.get().facts.get().must().conversion.borrow(),
                value,
                location,
            )?;
            let mut place = self.glvalue(left_expr)?;
            let destination = self.address_of(&place)?;
            self.copy_volatile_record(ty, value, destination, false, true, location)?;
            place.known = self.load(storage, &snapshot)?;
            return Ok(place);
        }
        let mut value;
        if right_expr.kind == ExprKind::BracedInit {
            let list = right_expr.cast::<BracedInitList>();
            value = if super::super::aggregates_h::LaneList(ty, Some(list)) {
                crate::compat::cpp_try!(self.vector_list(ty, list))
            } else if list.elements.is_empty() {
                crate::compat::cpp_try!(self.zero_value(ty))
            } else {
                crate::compat::cpp_try!(self.operand(
                    list.get().elements.get(0).must().get().must(),
                    ConversionContext::Assignment,
                ))
            };
        } else if ty.unqualified_type().class_entity().is_some() {
            let source = WithoutParentheses(right_expr);
            value = if source.get().facts.get().must().category() == ValueCategory::PRValue
                && source.kind != ExprKind::Assign
            {
                let mut temporary: Place = crate::compat::zeroed::zeroed();
                temporary.storage = self.temporary_object(source, false, SlotKind::Tmpobj)?;
                let storage = self.lowering_.storage_type(if atomic_record {
                    ty.unqualified_type()
                } else {
                    ty
                })?;
                self.load(storage, &temporary)?
            } else {
                self.rvalue(source)?
            };
        } else {
            let home = left_facts
                .entity
                .get_as::<VariableEntity>()
                .filter(|member| {
                    member.member.get() && member.base.owner.get().must().kind == ScopeKind::Class
                })
                .and_then(|member| {
                    member
                        .base
                        .owner
                        .get()
                        .must()
                        .entity
                        .get_as::<ClassEntity>()
                });
            let variant = home.is_some_and(|home| home.key.get() == TokenKind::KW_UNION);
            let instance = home.and_then(|home| home.templ.get()).is_some_and(|templ| {
                templ.role.get() == super::super::template_records_h::TemplateRole::Specialization
            });
            value = crate::compat::cpp_try!(self.operand(
                right_expr,
                if variant || instance {
                    ConversionContext::Initialization
                } else {
                    ConversionContext::Assignment
                },
            ));
        }
        value = crate::compat::cpp_try!(self.fit(&value, ty));
        let mut place = crate::compat::cpp_try!(self.glvalue(left_expr));
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        if place.is_atomic
            && Self::uses_atomic_buffer(storage)
            && self.lowering_.analyzer().c_source()
        {
            self.write_c_atomic_value(storage, &value, &place, location)?;
        } else {
            self.store(storage, &value, &place)?;
        }
        place.has_known = !place.is_volatile || place.is_atomic;
        place.known = value;
        Ok(place)
    }
    pub fn unary_expression(&self, expr: Node<'u, UnaryExpr>) -> Result<RValue, EmissionFailure> {
        use super::super::lowir_types_h::{ComparePredicate, UnaryOp};
        let facts = expr.get().base_.facts.get().must();
        let operand = expr.get().operand.get().must();
        match expr.op {
            TokenKind::OP_INC | TokenKind::OP_DEC => {
                if WithoutParentheses(operand).get().facts.get().must().flags() & kBitField != 0 {
                    return self.bit_field_increment(expr, true);
                }
                Ok(crate::compat::cpp_try!(self.prefix_increment(expr)).known)
            }
            TokenKind::OP_AMP => {
                if facts
                    .r#type
                    .get()
                    .is_some_and(|ty| ty.unqualified_type().kind == SK::MemberPointer)
                {
                    return self.member_pointer_value(expr, 0);
                }
                let value = crate::compat::cpp_try!(self.address(operand));
                Ok(RValue {
                    value,
                    r#type: self.program_.pointer_type(),
                })
            }
            TokenKind::OP_LNOT => {
                let value = crate::compat::cpp_try!(self.truth_operand(operand));
                if WithoutParentheses(operand)
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .kind
                    == SK::MemberPointer
                {
                    return self.member_pointer_null(&value, true);
                }
                let zero = if value.r#type.is_float() {
                    let bits =
                        crate::compat::cpp_try!(super::super::lowir_literals_cpp::float_literal(
                            value.r#type.kind(),
                            crate::compat::long_double::LongDouble::from_double(0.0),
                        ));
                    crate::compat::cpp_try!(self.floating(value.r#type, &bits))
                } else {
                    crate::compat::cpp_try!(self.integer(value.r#type, 0))
                };
                let truth = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Eq,
                    value.r#type,
                    &value,
                    &zero,
                ));
                self.logical_result(&truth, facts.r#type.get().must())
            }
            TokenKind::OP_PLUS => {
                if self.bfloat_operation(expr.upcast()) {
                    return self.bfloat_arithmetic(expr.upcast());
                }
                self.operand(operand, ConversionContext::Unary)
            }
            TokenKind::OP_MINUS => {
                if self.bfloat_operation(expr.upcast()) {
                    return self.bfloat_arithmetic(expr.upcast());
                }
                let value =
                    crate::compat::cpp_try!(self.operand(operand, ConversionContext::Unary));
                let ty = facts.r#type.get().must();
                if ty.unqualified_type().kind == SK::Complex {
                    return self.complex_unary(expr.op, ty, &value);
                }
                if ty.unqualified_type().kind == SK::Vector {
                    return self.vector_unary(expr.op, ty, &value);
                }
                if value.r#type.is_object()
                    && super::super::program_lowering_h::SoftFloatOf(ty)
                        != super::super::program_lowering_h::SoftFloat::None
                {
                    return self
                        .soft_negate(super::super::program_lowering_h::SoftFloatOf(ty), &value);
                }
                let result = crate::compat::cpp_try!(self.unary(UnaryOp::Neg, &value));
                self.normalize_bit_int(&result, ty)
            }
            TokenKind::OP_COMPL => {
                let ty = facts.r#type.get().must();
                if ty.unqualified_type().kind == SK::Complex {
                    let value =
                        crate::compat::cpp_try!(self.operand(operand, ConversionContext::Unary));
                    return self.complex_unary(expr.op, ty, &value);
                }
                if ty.unqualified_type().kind == SK::Vector {
                    let value =
                        crate::compat::cpp_try!(self.operand(operand, ConversionContext::Unary));
                    return self.vector_unary(expr.op, ty, &value);
                }
                let value =
                    crate::compat::cpp_try!(self.operand(operand, ConversionContext::Unary));
                let result = crate::compat::cpp_try!(self.unary(UnaryOp::BitNot, &value));
                self.normalize_bit_int(&result, ty)
            }
            _ => Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"a unary operator outside the procedural lowering slice",
            ))
            .into()),
        }
    }
    #[inline(never)]
    pub fn stepped(
        &self,
        value: &RValue,
        mut ty: &'u SemanticType,
        decrement: bool,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        use super::super::lowir_types_h::{BinaryOp, ComparePredicate, ConvertOp};
        use super::super::program_lowering_h::{SoftFloat, SoftFloatOf};
        ty = ty.unqualified_type();
        if IsPointerType(ty) {
            let index_type = self
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::LongInt)
                .must();
            let one = crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), 1));
            return self.pointer_offset((value, &one), index_type, ty, decrement, true, location);
        }
        if IsBoolType(ty)
            || (super::super::integral_arithmetic_h::IsBooleanEnumeration(ty)
                && self.lowering_.analyzer().c_source())
        {
            if decrement {
                let zero = crate::compat::cpp_try!(self.integer(value.r#type, 0));
                let equal = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Eq,
                    value.r#type,
                    value,
                    &zero,
                ));
                return self.convert_op(ConvertOp::Trunc, value.r#type, &equal);
            }
            return Ok(crate::compat::cpp_try!(self.integer(value.r#type, 1)));
        }
        if ty.kind == SK::Complex {
            let mut real: RValue = crate::compat::zeroed::zeroed();
            let mut imaginary: RValue = crate::compat::zeroed::zeroed();
            crate::compat::cpp_try!(self.complex_parts(value, ty, &mut real, &mut imaginary));
            let real = crate::compat::cpp_try!(self.stepped(
                &real,
                ty.element_type().must(),
                decrement,
                location,
            ));
            return self.complex_value(ty, &real, &imaginary);
        }
        let soft = if value.r#type.is_object() {
            SoftFloatOf(ty)
        } else {
            SoftFloat::None
        };
        if soft != SoftFloat::None {
            let one = crate::compat::cpp_try!(self.soft_constant(
                soft,
                if soft == SoftFloat::Half {
                    0x3c00
                } else if soft == SoftFloat::BFloat {
                    0x3f80
                } else {
                    0
                },
                if soft == SoftFloat::Quad {
                    0x3fff000000000000
                } else {
                    0
                },
            ));
            return self.soft_arithmetic(
                if decrement {
                    BinaryOp::Sub
                } else {
                    BinaryOp::Add
                },
                soft,
                value,
                &one,
            );
        }
        let one = if value.r#type.is_float() {
            let bits = crate::compat::cpp_try!(super::super::lowir_literals_cpp::float_literal(
                value.r#type.kind(),
                crate::compat::long_double::LongDouble::from_double(1.0),
            ));
            crate::compat::cpp_try!(self.floating(value.r#type, &bits))
        } else {
            crate::compat::cpp_try!(self.integer(value.r#type, 1))
        };
        let code = if decrement {
            BinaryOp::Sub
        } else {
            BinaryOp::Add
        };
        let result = self.binary(
            code,
            value.r#type,
            value,
            &one,
            if value.r#type.is_float() {
                0
            } else {
                signed_no_wrap(code, value.r#type, !IsSigned(ty))
            },
        )?;
        self.normalize_bit_int(&result, ty)
    }
    #[inline(never)]
    pub fn compound_assignment(
        &self,
        expr: Node<'u, BinaryExpr>,
    ) -> Result<Place, EmissionFailure> {
        use super::super::function_lowering_h::AtomicLoop;
        use super::super::function_records_h::Intrinsic;
        use super::super::lowir_types_h::MemoryOrder;
        use super::super::program_lowering_h::{SoftFloat, SoftFloatOf};
        let left_expr = expr.get().left.get().must();
        let right_expr = expr.get().right.get().must();
        let left_facts = WithoutParentheses(left_expr).get().facts.get().must();
        let right_facts = WithoutParentheses(right_expr).get().facts.get().must();
        let left_type = left_facts.r#type.get().must().unqualified_type();
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(left_type));
        let op = super::super::token_kind_h::compound_operator(expr.op);
        let pointer = IsPointerType(left_type);
        let operation = expr.get().base_.facts.get().must().target();
        let bool_pointer = !pointer && operation.is_some_and(IsPointerType);
        let bfloat = operation.is_some_and(|op_ty| SoftFloatOf(op_ty) == SoftFloat::BFloat)
            && (op == TokenKind::OP_PLUS
                || op == TokenKind::OP_MINUS
                || op == TokenKind::OP_STAR
                || op == TokenKind::OP_DIV);
        let mut right: RValue = crate::compat::zeroed::zeroed();
        let evaluate_right = |this: &Self, right: &mut RValue| -> Result<(), EmissionFailure> {
            if bfloat {
                *right = crate::compat::cpp_try!(this.bfloat_promoted(right_expr));
                return Ok(());
            }
            if pointer {
                *right = crate::compat::cpp_try!(this.rvalue(right_expr));
                return Ok(());
            }
            *right = crate::compat::cpp_try!(this.rvalue(right_expr));
            if bool_pointer {
                *right = crate::compat::cpp_try!(this.apply_conversion(
                    right_expr,
                    right,
                    ConversionContext::CompoundAssignment,
                ));
                return Ok(());
            }
            let common = if let Some(result) = right_facts
                .conversion
                .borrow()
                .and_then(|c| c.result.borrow())
            {
                result
            } else {
                crate::compat::cpp_try!(DecayedType(
                    &this.lowering_.unit_graph().types,
                    right_facts.r#type.get().must(),
                ))
            };
            *right = crate::compat::cpp_try!(this.apply_conversion(
                right_expr,
                right,
                ConversionContext::CompoundAssignment,
            ));
            let operation = operation.must();
            if (op == TokenKind::OP_LSHIFT || op == TokenKind::OP_RSHIFT)
                && operation.unqualified_type().kind != SK::Vector
            {
                let literal = IsLiteralExpression(right_expr);
                let signed = IsSigned(operation);
                let storage = crate::compat::cpp_try!(this.lowering_.storage_type(operation));
                *right = crate::compat::cpp_try!(this.convert_integer(
                    right,
                    Some(common),
                    storage,
                    ConversionContext::CompoundAssignment,
                    signed,
                    literal,
                ));
            }
            Ok(())
        };
        crate::compat::cpp_try!(evaluate_right(self, &mut right));
        let mut place = crate::compat::cpp_try!(self.glvalue(left_expr));
        if place.is_atomic
            && operation.is_some_and(|op_ty| ptr::eq(op_ty, left_type))
            && self.atomic_step(&place, left_type, storage)
            && (op == TokenKind::OP_PLUS
                || op == TokenKind::OP_MINUS
                || op == TokenKind::OP_AMP
                || op == TokenKind::OP_BOR
                || op == TokenKind::OP_XOR)
        {
            let update = if op == TokenKind::OP_PLUS {
                Intrinsic::AtomicAddFetch
            } else if op == TokenKind::OP_MINUS {
                Intrinsic::AtomicSubFetch
            } else if op == TokenKind::OP_AMP {
                Intrinsic::AtomicAndFetch
            } else if op == TokenKind::OP_BOR {
                Intrinsic::AtomicOrFetch
            } else {
                Intrinsic::AtomicXorFetch
            };
            place.known = crate::compat::cpp_try!(self.atomic_update(
                update,
                storage,
                (place.storage, &right),
                MemoryOrder::SeqCst,
                0,
                None,
            ));
            place.has_known = true;
            return Ok(place);
        }
        let combined = |this: &Self, old: &RValue| -> Result<RValue, EmissionFailure> {
            if pointer {
                let index_type = crate::compat::cpp_try!(DecayedType(
                    &this.lowering_.unit_graph().types,
                    right_facts.r#type.get().must(),
                ));
                return this.pointer_offset(
                    (old, &right),
                    index_type,
                    left_type,
                    op == TokenKind::OP_MINUS,
                    IsLiteralExpression(right_expr),
                    expr.base_.location,
                );
            }
            let operation = operation.must();
            if bool_pointer {
                let sum = crate::compat::cpp_try!(this.pointer_offset(
                    (&right, old),
                    left_type,
                    operation,
                    false,
                    false,
                    expr.base_.location,
                ));
                return this.convert(
                    &sum,
                    operation,
                    left_type,
                    ConversionContext::CompoundAssignment,
                    false,
                );
            }
            let left = crate::compat::cpp_try!(this.convert(
                old,
                left_type,
                operation,
                ConversionContext::CompoundAssignment,
                false,
            ));
            let result = if operation.unqualified_type().kind == SK::Complex {
                let right_complex = crate::compat::cpp_try!(ConvertedType(
                    &this.lowering_.unit_graph().types,
                    right_facts,
                ))
                .kind
                    == SK::Complex;
                crate::compat::cpp_try!(this.complex_arithmetic(
                    op,
                    operation,
                    &left,
                    true,
                    &right,
                    right_complex,
                ))
            } else if operation.unqualified_type().kind == SK::Vector {
                let right_vector = crate::compat::cpp_try!(ConvertedType(
                    &this.lowering_.unit_graph().types,
                    right_facts,
                ))
                .kind
                    == SK::Vector;
                crate::compat::cpp_try!(this.vector_operation(
                    op,
                    operation,
                    &left,
                    true,
                    &right,
                    right_vector,
                ))
            } else {
                crate::compat::cpp_try!(this.arithmetic_op(op.0 as u32, operation, &left, &right))
            };
            let converted = crate::compat::cpp_try!(this.convert(
                &result,
                operation,
                left_type,
                ConversionContext::CompoundAssignment,
                false,
            ));
            this.fit(&converted, left_type)
        };
        let mut atom = AtomicLoop {
            bits: crate::compat::zeroed::zeroed(),
            expected: 0,
            retry: 0,
            runtime: false,
            object_address: crate::compat::zeroed::zeroed(),
            expected_address: crate::compat::zeroed::zeroed(),
            desired_address: crate::compat::zeroed::zeroed(),
        };
        if place.is_atomic && self.prepare_atomic_loop(storage, &mut atom) {
            let old = crate::compat::cpp_try!(self.begin_atomic_loop(
                &place,
                storage,
                &mut atom,
                expr.base_.location,
            ));
            place.known = crate::compat::cpp_try!(combined(self, &old));
            crate::compat::cpp_try!(self.end_atomic_loop(
                &place,
                storage,
                &atom,
                &place.known,
                expr.base_.location,
                MemoryOrder::SeqCst,
            ));
            place.has_known = true;
            return Ok(place);
        }
        let old = crate::compat::cpp_try!(self.load(storage, &place));
        let result = if bfloat {
            crate::compat::cpp_try!(self.bfloat_compound(expr, op, left_type, &old, &right))
        } else {
            crate::compat::cpp_try!(combined(self, &old))
        };
        crate::compat::cpp_try!(self.store(storage, &result, &place));
        place.has_known = !place.is_volatile && !place.is_atomic;
        place.known = result;
        Ok(place)
    }
    pub fn prefix_increment(&self, expr: Node<'u, UnaryExpr>) -> Result<Place, EmissionFailure> {
        use super::super::function_lowering_h::AtomicLoop;
        use super::super::function_records_h::Intrinsic;
        use super::super::lowir_types_h::MemoryOrder;
        let operand = expr.get().operand.get().must();
        let ty = WithoutParentheses(operand)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let mut place = crate::compat::cpp_try!(self.glvalue(operand));
        if self.atomic_step(&place, ty, storage) {
            let one = crate::compat::cpp_try!(self.integer(storage, 1));
            place.known = crate::compat::cpp_try!(self.atomic_update(
                if expr.op == TokenKind::OP_DEC {
                    Intrinsic::AtomicSubFetch
                } else {
                    Intrinsic::AtomicAddFetch
                },
                storage,
                (place.storage, &one),
                MemoryOrder::SeqCst,
                0,
                None,
            ));
            place.has_known = true;
            return Ok(place);
        }
        let mut atom = AtomicLoop {
            bits: crate::compat::zeroed::zeroed(),
            expected: 0,
            retry: 0,
            runtime: false,
            object_address: crate::compat::zeroed::zeroed(),
            expected_address: crate::compat::zeroed::zeroed(),
            desired_address: crate::compat::zeroed::zeroed(),
        };
        if place.is_atomic && self.prepare_atomic_loop(storage, &mut atom) {
            let old = crate::compat::cpp_try!(self.begin_atomic_loop(
                &place,
                storage,
                &mut atom,
                expr.base_.location,
            ));
            place.known = crate::compat::cpp_try!(self.stepped(
                &old,
                ty,
                expr.op == TokenKind::OP_DEC,
                expr.base_.location,
            ));
            crate::compat::cpp_try!(self.end_atomic_loop(
                &place,
                storage,
                &atom,
                &place.known,
                expr.base_.location,
                MemoryOrder::SeqCst,
            ));
            place.has_known = true;
            return Ok(place);
        }
        let old = crate::compat::cpp_try!(self.load(storage, &place));
        let result = crate::compat::cpp_try!(self.stepped(
            &old,
            ty,
            expr.op == TokenKind::OP_DEC,
            expr.base_.location,
        ));
        crate::compat::cpp_try!(self.store(storage, &result, &place));
        place.has_known = !place.is_volatile && !place.is_atomic;
        place.known = result;
        Ok(place)
    }
    pub fn postfix_increment(&self, expr: Node<'u, UnaryExpr>) -> Result<RValue, EmissionFailure> {
        use super::super::function_lowering_h::AtomicLoop;
        use super::super::function_records_h::Intrinsic;
        use super::super::lowir_types_h::MemoryOrder;
        let operand_expr = expr.get().operand.get().must();
        let operand = WithoutParentheses(operand_expr).get().facts.get();
        if operand.is_some_and(|f| f.flags() & kBitField != 0) {
            return self.bit_field_increment(expr, false);
        }
        let ty = operand.must().r#type.get().must();
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let place = crate::compat::cpp_try!(self.glvalue(operand_expr));
        if self.atomic_step(&place, ty, storage) {
            let one = crate::compat::cpp_try!(self.integer(storage, 1));
            return self.atomic_update(
                if expr.op == TokenKind::OP_DEC {
                    Intrinsic::AtomicFetchSub
                } else {
                    Intrinsic::AtomicFetchAdd
                },
                storage,
                (place.storage, &one),
                MemoryOrder::SeqCst,
                0,
                None,
            );
        }
        let mut atom = AtomicLoop {
            bits: crate::compat::zeroed::zeroed(),
            expected: 0,
            retry: 0,
            runtime: false,
            object_address: crate::compat::zeroed::zeroed(),
            expected_address: crate::compat::zeroed::zeroed(),
            desired_address: crate::compat::zeroed::zeroed(),
        };
        if place.is_atomic && self.prepare_atomic_loop(storage, &mut atom) {
            let old = crate::compat::cpp_try!(self.begin_atomic_loop(
                &place,
                storage,
                &mut atom,
                expr.base_.location,
            ));
            let result = crate::compat::cpp_try!(self.stepped(
                &old,
                ty,
                expr.op == TokenKind::OP_DEC,
                expr.base_.location,
            ));
            crate::compat::cpp_try!(self.end_atomic_loop(
                &place,
                storage,
                &atom,
                &result,
                expr.base_.location,
                MemoryOrder::SeqCst,
            ));
            return Ok(old);
        }
        let old = crate::compat::cpp_try!(self.load(storage, &place));
        let result = crate::compat::cpp_try!(self.stepped(
            &old,
            ty,
            expr.op == TokenKind::OP_DEC,
            expr.base_.location,
        ));
        crate::compat::cpp_try!(self.store(storage, &result, &place));
        Ok(old)
    }
    #[inline(never)]
    pub fn subscript(&self, expr: Node<'u, SubscriptExpr>) -> Result<Place, EmissionFailure> {
        use super::super::lowir_types_h::BinaryOp;
        let raw_base = expr.get().base.get().must();
        let raw_index = expr.get().index.get().must();
        if WithoutParentheses(raw_base)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == SK::Vector
        {
            return self.vector_lane_place(expr);
        }
        let facts = expr.get().base_.facts.get().must();
        let commuted = facts.flags() & super::super::expression_facts_h::kCommuted != 0;
        let base = if commuted { raw_index } else { raw_base };
        let position = if commuted { raw_base } else { raw_index };
        let pointer = crate::compat::cpp_try!(self.rvalue(base));
        let offset = crate::compat::cpp_try!(self.rvalue(position));
        let mut place: Place = crate::compat::zeroed::zeroed();
        let ty = facts.r#type.get().must();
        if ty.unqualified_type().kind == SK::Class || ty.kind == SK::Array {
            let i64 = Type::scalar(TypeKind::I64);
            let index_type = crate::compat::cpp_try!(DecayedType(
                &self.lowering_.unit_graph().types,
                WithoutParentheses(position)
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            ));
            let mut scaled = crate::compat::cpp_try!(self.convert_integer(
                &offset,
                Some(index_type),
                i64,
                ConversionContext::Additive,
                IsSigned(index_type),
                IsLiteralExpression(position),
            ));
            let location = expr.base_.location;
            let scale = if ty.runtime_array() {
                let extent = crate::compat::cpp_try!(self.runtime_array_size(ty, location));
                let size_type = self
                    .lowering_
                    .unit_graph()
                    .types
                    .fundamental_ref(FundamentalType::UnsignedLongInt);
                crate::compat::cpp_try!(self.convert_integer(
                    &extent,
                    size_type,
                    i64,
                    ConversionContext::Operand,
                    true,
                    false,
                ))
            } else {
                let size = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
                crate::compat::cpp_try!(self.integer(i64, size))
            };
            scaled = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &scaled, &scale, 0));
            place.storage = crate::compat::cpp_try!(self.index_with_bounds(
                Type::scalar(TypeKind::I8),
                super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                pointer.value,
                &scaled,
                super::super::lowir_model_h::IndexBounds::InBounds,
            ))
            .value;
            Self::qualify(&mut place, ty);
            return Ok(place);
        }
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        place.storage = crate::compat::cpp_try!(self.index_with_bounds(
            storage,
            super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            pointer.value,
            &offset,
            super::super::lowir_model_h::IndexBounds::InBounds,
        ))
        .value;
        Self::qualify(&mut place, ty);
        Ok(place)
    }
}
