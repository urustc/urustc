use super::*;
impl<'a> Analyzer<'a> {
    pub(in super::super) fn vector_lanewise_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: &'a FunctionEntity,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let operation = VectorLanewiseOp(builtin.builtin_variant.get());
        let immediate = builtin.gnu_builtin.get() == GnuBuiltin::VectorImmediate;
        let reads = !immediate
            && (operation == VectorLanewiseOp::Load
                || operation == VectorLanewiseOp::MaskedLoad
                || operation == VectorLanewiseOp::LoadHigh
                || operation == VectorLanewiseOp::LoadLow
                || operation == VectorLanewiseOp::Hint);
        let mut shape = builtin.builtin_shapes.as_bytes().must();
        let result = crate::compat::cpp_try!(self.vector_shape(&mut shape, false));
        for i in 0..expr.arguments.len() {
            let argument = BuiltinArgument(expr, i);
            if shape.is_empty() {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(c"too many arguments to a packed operation"),
                ));
            }
            let width = if shape[0] == b'2' || shape[0] == b'4' {
                shape[0]
            } else {
                b'1'
            };
            let whole = shape.get(usize::from(width != b'1')) == Some(&b'R');
            let bytes = (width - b'0') as u64 * 16;
            let parameter = crate::compat::cpp_try!(self.vector_shape(&mut shape, reads));
            let Some(operand) = crate::compat::cpp_try!(self.typed_value(Some(argument), scope))
            else {
                return Ok(None);
            };
            let operand_type = operand.r#type.get().must();
            let same_lanes = crate::compat::cpp_try!(self.integer_register(parameter, bytes))
                && operand_type.unqualified_type().kind == TypeKind::Vector
                && operand_type.unqualified_type().bound == parameter.bound;
            let kept = (whole || same_lanes)
                && crate::compat::cpp_try!(self.integer_register(operand_type, bytes));
            crate::compat::cpp_try!(self.convert_node(
                argument,
                if kept { operand_type } else { parameter },
                false,
                false,
            ));
        }
        if !shape.is_empty() {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"too few arguments to a packed operation"),
            ));
        }
        if immediate {
            let argument = BuiltinArgument(expr, expr.arguments.len() - 1);
            let mut selector = Constant::zero();
            let constant = crate::compat::cpp_try!(self.constant_value(
                Some(argument),
                Some(scope),
                &mut selector,
                false,
            ));
            if !constant
                && self.template_depth_.get() == 0
                && !self
                    .body_field(|body| &body.function)
                    .flatten()
                    .is_some_and(|function| function.always_inline().get())
            {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"a vector selector that is no integral constant expression"),
                ));
            }
            let mut kind = IntegralKind::new(0, false, false, false);
            let byte = IntegralKindOf(
                argument.get().facts.get().must().r#type.get().must(),
                &mut kind,
            ) && kind.bits == 8;
            if constant && selector.bits > 255 && !byte {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"a vector selector outside the unsigned-byte range"),
                ));
            }
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(result),
                ValueCategory::PRValue,
            ));
            facts.or_flags(kIntrinsic);
            facts.set_value(
                Intrinsic::VectorImmediate.0 as u64
                    | (builtin.builtin_variant.get() as u64) << 8
                    | if constant {
                        (selector.bits & 255) << 16
                    } else {
                        1 << 24
                    }
                    | if byte { 1 << 25 } else { 0 },
            );
            return Ok(Some(facts.as_ref()));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(result),
            ValueCategory::PRValue,
        ));
        facts.set_value(
            Intrinsic::VectorLanewise.0 as u64
                | (operation.0 as u64) << 8
                | if builtin.builtin_scalar.get() {
                    1u64 << 16
                } else {
                    0
                }
                | if builtin.builtin_masked.get() {
                    1 << 17
                } else {
                    0
                },
        );
        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_elementwise_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let mut operation = VectorLanewiseOp(variant);
        let saturates = operation == VectorLanewiseOp::AddSaturate
            || operation == VectorLanewiseOp::SubSaturate;
        let store = operation == VectorLanewiseOp::StoreValue;
        if expr.arguments.len() != if saturates || store { 2 } else { 1 } {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed operation"),
            ));
        }
        for i in 0..expr.arguments.len() {
            if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, i)), scope))
                .is_none()
            {
                return Ok(None);
            }
        }
        let first = BuiltinArgumentType(BuiltinArgument(expr, 0));
        let last = BuiltinArgumentType(BuiltinArgument(expr, expr.arguments.len().wrapping_sub(1)));
        let mut result = first;
        let mut typed = first.kind == TypeKind::Vector;
        let mut lane = IntegralKind::new(0, false, false, false);
        if operation == VectorLanewiseOp::Load {
            typed = first.kind == TypeKind::Pointer;
            result = if typed {
                first.pointee().must().unqualified_type()
            } else {
                first
            };
        } else if store {
            typed = typed && last.kind == TypeKind::Pointer;
            result = self.types_.fundamental_ref(FundamentalType::Void).must();
        } else if operation == VectorLanewiseOp::Sqrt {
            let float_ty = self.types_.fundamental_ref(FundamentalType::Float).must();
            let double_ty = self.types_.fundamental_ref(FundamentalType::Double).must();
            typed = if typed {
                IsFloating(first.element_type().must().unqualified_type())
            } else {
                ptr::eq(first, float_ty) || ptr::eq(first, double_ty)
            };
        } else {
            typed = typed
                && ptr::eq(first, last)
                && IntegralKindOf(first.element_type().must().unqualified_type(), &mut lane)
                && (!saturates || lane.bits <= 16);
        }
        if !typed {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"invalid operands to a packed operation"),
            ));
        }
        for i in 0..expr.arguments.len() {
            let argument = BuiltinArgument(expr, i);
            crate::compat::cpp_try!(self.convert_node(
                argument,
                BuiltinArgumentType(argument),
                false,
                false,
            ));
        }
        if saturates && !lane.is_signed {
            operation = if operation == VectorLanewiseOp::AddSaturate {
                VectorLanewiseOp::AddSaturateUnsigned
            } else {
                VectorLanewiseOp::SubSaturateUnsigned
            };
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(result),
            ValueCategory::PRValue,
        ));
        facts.set_value(Intrinsic::VectorLanewise.0 as u64 | (operation.0 as u64) << 8);
        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_lane_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let operation = &kGnuVectorLaneOperations[variant as usize];
        let fundamental = match operation.lane as u8 {
            b'a' => FundamentalType::SignedChar,
            b'c' => FundamentalType::Char,
            b's' => FundamentalType::ShortInt,
            b'x' => FundamentalType::LongLongInt,
            b'f' => FundamentalType::Float,
            b'd' => FundamentalType::Double,
            _ => FundamentalType::Int,
        };
        let lane = self.types_.fundamental_ref(fundamental).must();
        let vector =
            crate::compat::cpp_try!(
                self.types_
                    .vector(lane, operation.lanes as u64, None, false)
            );
        let count = expr.arguments.len();
        let wanted = if operation.kind as u8 == b'i' {
            operation.lanes as u32
        } else if operation.kind as u8 == b'e' {
            2
        } else {
            3
        };
        if count != wanted {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a vector lane builtin"),
            ));
        }
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            let selector = operation.kind as u8 != b'i' && i == count.wrapping_sub(1);
            let parameter = if selector {
                self.types_.fundamental_ref(FundamentalType::Int).must()
            } else if operation.kind as u8 != b'i' && i == 0 {
                vector
            } else {
                lane
            };
            crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
        }
        let mut selected = 0;
        let mut run_time = false;
        if operation.kind as u8 != b'i' {
            let mut value = Constant::zero();
            let selector = BuiltinArgument(expr, count.wrapping_sub(1));
            if crate::compat::cpp_try!(self.constant_value(
                Some(selector),
                Some(scope),
                &mut value,
                false,
            )) {
                if (value.bits as i64) < 0 || value.bits >= operation.lanes as u64 {
                    return Err(Self::error(
                        self,
                        selector.location,
                        Message::new(c"a vector lane selector outside the vector"),
                    ));
                }
                selected = value.bits;
            } else if self.template_depth_.get() == 0 {
                if !self
                    .body_field(|body| &body.function)
                    .flatten()
                    .is_some_and(|function| function.always_inline().get())
                {
                    return Err(Self::error(
                        self,
                        selector.location,
                        Message::new(
                            c"a vector lane selector that is no integral constant expression",
                        ),
                    ));
                }
                run_time = true;
            }
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(if operation.kind as u8 == b'e' {
                lane
            } else {
                vector
            }),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        let kind = if operation.kind as u8 == b'i' {
            Intrinsic::VectorInit
        } else if operation.kind as u8 == b'e' {
            Intrinsic::VectorExtract
        } else {
            Intrinsic::VectorInsert
        };
        facts.set_value(kind.0 as u64 | selected << 8 | if run_time { 1u64 << 16 } else { 0 });
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_shift_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if expr.arguments.len() != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a whole-register byte shift"),
            ));
        }
        let lane = self
            .types_
            .fundamental_ref(FundamentalType::LongLongInt)
            .must();
        let vector = crate::compat::cpp_try!(self.types_.vector(lane, 2, None, false));
        for i in 0..2 {
            let argument = BuiltinArgument(expr, i);
            let Some(operand) = crate::compat::cpp_try!(self.typed_value(Some(argument), scope))
            else {
                return Ok(None);
            };
            let operand_type = operand.r#type.get().must();
            let parameter = if i != 0 {
                self.types_.fundamental_ref(FundamentalType::Int).must()
            } else if crate::compat::cpp_try!(self.integer_register(operand_type, 16)) {
                operand_type
            } else {
                vector
            };
            crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
        }
        let mut count = Constant::zero();
        let argument = BuiltinArgument(expr, 1);
        let constant = crate::compat::cpp_try!(self.constant_value(
            Some(argument),
            Some(scope),
            &mut count,
            false,
        ));
        let byte_count = variant & 2 != 0;
        if constant
            && (count.bits > if byte_count { 255 } else { 2040 }
                || (!byte_count && !count.bits.is_multiple_of(8)))
        {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(if byte_count {
                    c"a byte-shift count must be an 8-bit immediate"
                } else {
                    c"a byte-shift bit count must be eight times an 8-bit immediate"
                }),
            ));
        }
        if !constant
            && self.template_depth_.get() == 0
            && (byte_count
                || !self
                    .body_field(|body| &body.function)
                    .flatten()
                    .is_some_and(|function| function.always_inline().get()))
        {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(c"a byte-shift count that is no integral constant expression"),
            ));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(vector),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        let kind = if variant & 1 == 0 {
            Intrinsic::VectorShiftLeftBytes
        } else {
            Intrinsic::VectorShiftRightBytes
        };
        facts.set_value(
            kind.0 as u64
                | if constant {
                    (if byte_count {
                        count.bits
                    } else {
                        count.bits / 8
                    }) << 8
                } else {
                    1u64 << 16
                },
        );
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_shuffle_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let doubles = variant == 1;
        let words = variant == 2 || variant == 3;
        let floats = variant == 4;
        let masked = variant == 6;
        let count = if masked {
            4
        } else if doubles || floats {
            3
        } else {
            2
        };
        let selector_index = if doubles || floats { 2 } else { 1 };
        if expr.arguments.len() != count {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed lane shuffle"),
            ));
        }
        let lane = self
            .types_
            .fundamental_ref(if words {
                FundamentalType::ShortInt
            } else if doubles {
                FundamentalType::Double
            } else if floats {
                FundamentalType::Float
            } else {
                FundamentalType::Int
            })
            .must();
        let vector = crate::compat::cpp_try!(self.types_.vector(
            lane,
            if masked {
                16
            } else if words || variant == 5 {
                8
            } else if doubles {
                2
            } else {
                4
            },
            None,
            false,
        ));
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            let parameter = if i == selector_index {
                self.types_.fundamental_ref(FundamentalType::Int).must()
            } else if masked && i == 3 {
                self.types_
                    .fundamental_ref(FundamentalType::UnsignedShortInt)
                    .must()
            } else {
                vector
            };
            crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
        }
        let argument = BuiltinArgument(expr, selector_index);
        let mut selector = Constant::zero();
        let constant = crate::compat::cpp_try!(self.constant_value(
            Some(argument),
            Some(scope),
            &mut selector,
            false,
        ));
        if !constant
            && self.template_depth_.get() == 0
            && !self
                .body_field(|body| &body.function)
                .flatten()
                .is_some_and(|function| function.always_inline().get())
        {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(
                    c"a packed lane shuffle selector that is no integral constant expression",
                ),
            ));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(vector),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(
            Intrinsic::VectorShuffle.0 as u64
                | if constant {
                    (selector.bits & if doubles { 3 } else { 255 }) << 8
                } else {
                    1u64 << 16
                }
                | if variant == 3 { 1u64 << 17 } else { 0 }
                | if masked { 1u64 << 18 } else { 0 },
        );
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_ternary_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if expr.arguments.len() != 5 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a masked ternary logic operation"),
            ));
        }
        let lane = self.types_.fundamental_ref(FundamentalType::Int).must();
        let vector = crate::compat::cpp_try!(self.types_.vector(lane, 16, None, false));
        let integer = lane;
        let mask = self
            .types_
            .fundamental_ref(FundamentalType::UnsignedShortInt)
            .must();
        let args = [vector, vector, vector, integer, mask];
        for (i, parameter) in args.into_iter().enumerate() {
            let argument = BuiltinArgument(expr, i as u32);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
        }
        let argument = BuiltinArgument(expr, 3);
        let mut selector = Constant::zero();
        let constant = crate::compat::cpp_try!(self.constant_value(
            Some(argument),
            Some(scope),
            &mut selector,
            false,
        ));
        if !constant
            && self.template_depth_.get() == 0
            && !self
                .body_field(|body| &body.function)
                .flatten()
                .is_some_and(|function| function.always_inline().get())
        {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(c"a ternary logic selector that is no integral constant expression"),
            ));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(vector),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(
            Intrinsic::VectorTernary.0 as u64
                | if constant {
                    (selector.bits & 255) << 8
                } else {
                    1 << 16
                },
        );
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_binary_immediate_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if expr.arguments.len() != 3 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to an immediate vector operation"),
            ));
        }
        let lane = self
            .types_
            .fundamental_ref(FundamentalType::LongLongInt)
            .must();
        let vector = crate::compat::cpp_try!(self.types_.vector(
            lane,
            if variant == 0 { 2 } else { 4 },
            None,
            false,
        ));
        for i in 0..3 {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            let parameter = if i == 2 {
                self.types_.fundamental_ref(FundamentalType::Int).must()
            } else if variant == 2 && i == 1 {
                crate::compat::cpp_try!(self.types_.vector(
                    vector.element_type().must(),
                    2,
                    None,
                    false,
                ))
            } else {
                vector
            };
            crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
            if self.failed() {
                return Ok(None);
            }
        }
        let argument = BuiltinArgument(expr, 2);
        let mut selector = Constant::zero();
        let constant = crate::compat::cpp_try!(self.constant_value(
            Some(argument),
            Some(scope),
            &mut selector,
            false,
        ));
        if !constant
            && self.template_depth_.get() == 0
            && !self
                .body_field(|body| &body.function)
                .flatten()
                .is_some_and(|function| function.always_inline().get())
        {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(c"a vector selector that is no integral constant expression"),
            ));
        }
        let mut kind = IntegralKind::new(0, false, false, false);
        let byte_selector = variant == 0
            && IntegralKindOf(
                argument.get().facts.get().must().r#type.get().must(),
                &mut kind,
            )
            && kind.bits == 8;
        if constant && selector.bits > 255 && !byte_selector {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(c"a vector selector outside the unsigned-byte range"),
            ));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(vector),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(
            (if variant == 0 {
                Intrinsic::VectorCarrylessMultiply
            } else {
                Intrinsic::VectorPermuteHalves
            })
            .0 as u64
                | if constant {
                    (selector.bits & 255) << 8
                } else {
                    1 << 16
                }
                | if variant == 2 { 1 << 17 } else { 0 },
        );
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_permute_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if variant != 0 {
            return self.vector_index_shuffle_builtin(expr, scope);
        }
        let count = expr.arguments.len();
        if count != 2 && count != 3 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"a vector permutation takes one or two vectors and a mask"),
            ));
        }
        let mut arguments: [Option<&'a Type>; 3] = [None; 3];
        for i in 0..count {
            let Some(value) =
                crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, i)), scope))
            else {
                return Ok(None);
            };
            arguments[i as usize] = Some(value.r#type.get().must().unqualified_type());
        }
        let vector = arguments[0].must();
        let mask = arguments[(count - 1) as usize].must();
        let invalid = vector.kind != TypeKind::Vector
            || vector.element_type().must().unqualified_type().fundamental == FundamentalType::Bool
            || (vector.bound & vector.bound.wrapping_sub(1)) != 0
            || (count == 3
                && !ptr::eq(
                    vector.canonical_type(),
                    arguments[1].must().canonical_type(),
                ))
            || mask.kind != TypeKind::Vector
            || mask.bound != vector.bound
            || !IsIntegralOrUnscopedEnum(mask.element_type().must());
        if invalid {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(
                    c"a vector permutation requires matching vectors and an integral lane mask",
                ),
            ));
        }
        let mut bytes = 0;
        let mut mask_bytes = 0;
        let mut alignment = 0;
        if !crate::compat::cpp_try!(self.type_size(
            vector,
            &mut bytes,
            &mut alignment,
            expr.base_.location,
        )) || !crate::compat::cpp_try!(self.type_size(
            mask,
            &mut mask_bytes,
            &mut alignment,
            expr.base_.location,
        )) || bytes != mask_bytes
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"a vector permutation mask has another width than its input"),
            ));
        }
        for i in 0..count {
            crate::compat::cpp_try!(self.convert_node(
                BuiltinArgument(expr, i),
                arguments[i as usize].must(),
                false,
                false,
            ));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(vector),
            ValueCategory::PRValue,
        ));
        facts.set_value(Intrinsic::VectorPermute.0 as u64);
        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn vector_index_shuffle_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if expr.arguments.len() < 3 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"an indexed vector shuffle takes two vectors and constant indexes"),
            ));
        }
        let first =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope));
        let second =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 1)), scope));
        let (Some(first), Some(second)) = (first, second) else {
            return Ok(None);
        };
        let input = first.r#type.get().must().unqualified_type();
        if input.kind != TypeKind::Vector
            || !ptr::eq(
                input.canonical_type(),
                second
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .canonical_type(),
            )
            || input.element_type().must().unqualified_type().fundamental == FundamentalType::Bool
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"an indexed vector shuffle requires two matching vectors"),
            ));
        }
        for i in 2..expr.arguments.len() {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            let mut index = Constant::zero();
            if !crate::compat::cpp_try!(self.integral_constant(argument, Some(scope), &mut index))
                || (index.bits >= 2u64.wrapping_mul(input.bound)
                    && !(IsSignedConstant(&index) && index.bits == u64::MAX))
            {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"an indexed vector shuffle selector is no constant index or -1"),
                ));
            }
            let selected = Self::facts_of_ref(argument.get()).must();
            selected.or_flags(kFolded);
            selected.set_value(index.bits);
        }
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 0), input, false, false));
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 1), input, false, false));
        let lanes = u64::from(expr.arguments.len() - 2);
        let mut output = if lanes == input.bound {
            Some(input)
        } else {
            self.checked_vector(
                input.element_type().must(),
                lanes,
                false,
                expr.base_.location,
            )?
        };
        let Some(mut out_ty) = output else {
            return Ok(None);
        };
        if !ptr::eq(out_ty, input) && !input.extended_vector() {
            out_ty = self
                .types_
                .vector(out_ty.element_type().must(), lanes, None, false)?;
            output = Some(out_ty);
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            output,
            ValueCategory::PRValue
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(Intrinsic::VectorPermute.0 as u64 | 1u64 << 8);
        Ok(Some(facts.as_ref()))
    }
}
