use super::*;
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn gnu_intrinsic(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: GnuBuiltin,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let count = expr.arguments.len();
        let int_type = self.types_.fundamental_ref(FundamentalType::Int).must();
        let void_type = self.types_.fundamental_ref(FundamentalType::Void).must();
        let size_type = self.types_.size_type_ref();
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);
        let facts;
        match builtin {
            GnuBuiltin::AddressOf => {
                return self.check_builtin_address_of(expr, scope, count);
            }
            GnuBuiltin::Carry => {
                return self.check_builtin_carry(expr, variant, scope, count);
            }
            GnuBuiltin::BitReverse | GnuBuiltin::BitCount => {
                return self
                    .check_builtin_bit_count(expr, builtin, variant, scope, count, int_type);
            }
            GnuBuiltin::GenericBitCount if variant >= 3 => {
                return self.check_builtin_generic_count(expr, variant, scope, count);
            }
            GnuBuiltin::GenericBitCount | GnuBuiltin::StdcBit => {
                return self.check_builtin_standard_bit_operation(
                    expr, builtin, variant, scope, count, int_type,
                );
            }
            GnuBuiltin::Alloca => {
                return self
                    .check_builtin_alloca(expr, variant, scope, count, void_type, size_type);
            }
            GnuBuiltin::C23VaStart | GnuBuiltin::VaList => {
                return self.check_builtin_variable_arguments(
                    expr, builtin, variant, scope, count, void_type,
                );
            }
            GnuBuiltin::Prefetch => {
                return self
                    .check_builtin_prefetch(expr, variant, scope, count, int_type, void_type);
            }
            GnuBuiltin::Launder => {
                return self.check_builtin_launder(expr, scope, count);
            }
            GnuBuiltin::NondeterministicValue => {
                return self.check_builtin_nondeterministic_value(expr, scope, count);
            }
            GnuBuiltin::AssumeAligned => {
                return self.check_builtin_assume_aligned(expr, scope, count, void_type, size_type);
            }
            GnuBuiltin::ExtractReturnAddress => {
                if count != 1 {
                    return Err(Self::error(
                        self,
                        expr.base_.location,
                        Message::new(c"__builtin_extract_return_addr takes one argument"),
                    ));
                }
                let argument = BuiltinArgument(expr, 0);
                if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                    return Ok(None);
                }
                let pointer = crate::compat::cpp_try!(self.types_.pointer(void_type));
                crate::compat::cpp_try!(self.convert_node(argument, pointer, false, false));
                facts = crate::compat::cpp_try!(new_result(pointer));
                facts.set_value(u64::from(Intrinsic::ExtractReturnAddress.0));
            }
            GnuBuiltin::Complex => {
                return self.check_builtin_complex(expr, scope, count);
            }
            GnuBuiltin::Reduce => {
                return self.check_builtin_vector_reduction(expr, variant, scope, count);
            }
            GnuBuiltin::Mxcsr
            | GnuBuiltin::FltRounds
            | GnuBuiltin::FrameAddress
            | GnuBuiltin::WasmMemory
            | GnuBuiltin::WasmMinMax => {
                return self.control_intrinsic(expr, builtin, variant, scope);
            }
            GnuBuiltin::VectorTruncate => {
                return self.check_builtin_vector_truncate(expr, scope, count, int_type);
            }
            GnuBuiltin::VectorSignMask => {
                return self.check_builtin_vector_sign_mask(expr, variant, scope, count, int_type);
            }
            GnuBuiltin::VectorByteMinMax => {
                return self.check_builtin_vector_byte_min_max(expr, variant, scope, count);
            }
            GnuBuiltin::ElementwiseMinMax => {
                return self.check_builtin_elementwise_min_max(expr, variant, scope, count);
            }
            GnuBuiltin::VectorPermute => {
                return self.vector_permute_builtin(expr, variant, scope);
            }
            GnuBuiltin::VectorPack => {
                return self.check_builtin_vector_pack(expr, variant, scope, count);
            }
            GnuBuiltin::VectorAndNot => {
                return self.check_builtin_vector_and_not(expr, scope, count);
            }
            GnuBuiltin::VectorUnpack => {
                return self.check_builtin_vector_unpack(expr, variant, scope, count);
            }
            GnuBuiltin::VectorShiftLanes => {
                return self
                    .check_builtin_vector_shift_lanes(expr, variant, scope, count, int_type);
            }
            GnuBuiltin::IsConstantEvaluated => {
                if count != 0 {
                    return Err(Self::error(
                        self,
                        expr.base_.location,
                        Message::new(c"__builtin_is_constant_evaluated takes no arguments"),
                    ));
                }
                let ty = self.types_.fundamental_ref(FundamentalType::Bool).must();
                facts = crate::compat::cpp_try!(new_result(ty));
                facts.set_value(Intrinsic::IsConstantEvaluated.0 as u64);
            }
            _ => {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(c"a builtin that is no function"),
                ));
            }
        }
        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_shift_lanes(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        int_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed lane shift"),
            ));
        }
        let lanes = [
            FundamentalType::ShortInt,
            FundamentalType::Int,
            FundamentalType::LongLongInt,
        ];
        let lane = self
            .types_
            .fundamental_ref(lanes[(variant / 3) as usize])
            .must();
        let ty =
            crate::compat::cpp_try!(self.types_.vector(lane, 8 >> (variant / 3), None, false,));
        for i in 0..count {
            if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, i)), scope))
                .is_none()
            {
                return Ok(None);
            }
        }
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 0), ty, false, false,));
        crate::compat::cpp_try!(self.convert_node(
            BuiltinArgument(expr, 1),
            int_type,
            false,
            false,
        ));
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::VectorShiftLanes.0 as u64 | (variant as u64) << 8);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_unpack(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed unpack operation"),
            ));
        }
        let lanes = [
            FundamentalType::Char,
            FundamentalType::ShortInt,
            FundamentalType::Int,
            FundamentalType::LongLongInt,
        ];
        let lane = self
            .types_
            .fundamental_ref(lanes[(variant / 2) as usize])
            .must();
        let ty =
            crate::compat::cpp_try!(self.types_.vector(lane, 16 >> (variant / 2), None, false,));
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_node(argument, ty, false, false));
        }
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::VectorUnpack.0 as u64 | (variant as u64) << 8);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_and_not(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed bitwise and-not"),
            ));
        }
        let lane = self
            .types_
            .fundamental_ref(FundamentalType::LongLongInt)
            .must();
        let ty = crate::compat::cpp_try!(self.types_.vector(lane, 2, None, false));
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_node(argument, ty, false, false));
        }
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::VectorAndNot.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_pack(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed saturating conversion"),
            ));
        }
        let words = variant >= 2;
        let lane = self
            .types_
            .fundamental_ref(if words {
                FundamentalType::Int
            } else {
                FundamentalType::ShortInt
            })
            .must();
        let input = crate::compat::cpp_try!(self.types_.vector(
            lane,
            if words { 4 } else { 8 },
            None,
            false,
        ));
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_node(argument, input, false, false));
        }
        let lane = self
            .types_
            .fundamental_ref(if words {
                FundamentalType::ShortInt
            } else {
                FundamentalType::Char
            })
            .must();
        let ty = crate::compat::cpp_try!(self.types_.vector(
            lane,
            if words { 8 } else { 16 },
            None,
            false,
        ));
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::VectorPack.0 as u64 | (variant as u64) << 8);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_elementwise_min_max(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to an elementwise minimum or maximum"),
            ));
        }
        let Some(left) =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
        else {
            return Ok(None);
        };
        let Some(right) =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 1)), scope))
        else {
            return Ok(None);
        };
        let ty = left.r#type.get().must().unqualified_type();
        let lane = if ty.kind == TypeKind::Vector {
            ty.element_type().must().unqualified_type()
        } else {
            ty
        };
        if !ptr::eq(right.r#type.get().must().unqualified_type(), ty)
            || lane.kind != TypeKind::Fundamental
            || lane.fundamental == FundamentalType::Bool
            || !IsArithmetic(lane)
            || (ty.kind == TypeKind::Vector && !ty.owner.is_null())
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(
                    c"an elementwise minimum or maximum requires matching arithmetic types",
                ),
            ));
        }
        for i in 0..count {
            crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, i), ty, false, false,));
        }
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::ElementwiseMinMax.0 as u64 | (variant as u64) << 8);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_byte_min_max(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed byte minimum or maximum"),
            ));
        }
        let lane = self.types_.fundamental_ref(FundamentalType::Char).must();
        let ty = crate::compat::cpp_try!(self.types_.vector(lane, 16, None, false));
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_node(argument, ty, false, false));
        }
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::VectorByteMinMax.0 as u64 | (variant as u64) << 8);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_sign_mask(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        int_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed sign mask"),
            ));
        }
        if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
            .is_none()
        {
            return Ok(None);
        }
        let lanes = [
            FundamentalType::Char,
            FundamentalType::Float,
            FundamentalType::Double,
        ];
        let counts = [16, 4, 2];
        let lane = self.types_.fundamental_ref(lanes[variant as usize]).must();
        let vector = crate::compat::cpp_try!(self.types_.vector(
            lane,
            counts[variant as usize],
            None,
            false,
        ));
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 0), vector, false, false,));
        let facts = crate::compat::cpp_try!(new_result(int_type));
        facts.set_value(Intrinsic::VectorSignMask.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_truncate(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        int_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a packed truncating conversion"),
            ));
        }
        if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
            .is_none()
        {
            return Ok(None);
        }
        let single = self.types_.fundamental_ref(FundamentalType::Float).must();
        let vector = crate::compat::cpp_try!(self.types_.vector(single, 4, None, false));
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 0), vector, false, false,));
        let vector = crate::compat::cpp_try!(self.types_.vector(int_type, 4, None, false));
        let facts = crate::compat::cpp_try!(new_result(vector));
        facts.set_value(Intrinsic::VectorTruncate.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_vector_reduction(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a vector reduction"),
            ));
        }
        let Some(vector) =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
        else {
            return Ok(None);
        };
        let ty = vector.r#type.get().must().unqualified_type();
        let lane = if ty.kind == TypeKind::Vector {
            Some(ty.element_type().must().unqualified_type())
        } else {
            None
        };
        let bitwise = variant < 3;
        let Some(lane) = lane.filter(|lane| {
            ty.owner.is_null()
                && !(variant < 5 && IsFloating(lane))
                && !(!bitwise && lane.fundamental == FundamentalType::Bool)
        }) else {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"a vector reduction of no vector of suitable lanes"),
            ));
        };
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 0), ty, false, false,));
        let facts = crate::compat::cpp_try!(new_result(lane));
        facts.set_value(Intrinsic::ReduceAnd.0 as u64 + variant as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_complex(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to __builtin_complex"),
            ));
        }
        let real = crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope));
        let imaginary =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 1)), scope));
        let (Some(real), Some(imaginary)) = (real, imaginary) else {
            return Ok(None);
        };
        let ty = real.r#type.get().must().unqualified_type();
        if !IsFloating(ty) || !ptr::eq(imaginary.r#type.get().must().unqualified_type(), ty) {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(
                    c"__builtin_complex of operands that are no two values of one floating type",
                ),
            ));
        }
        for i in 0..count {
            crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, i), ty, false, false,));
        }
        let complex = crate::compat::cpp_try!(self.types_.complex(ty));
        let facts = crate::compat::cpp_try!(new_result(complex));
        facts.set_value(Intrinsic::MakeComplex.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_assume_aligned(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        void_type: &'a Type,
        size_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if !(2..=3).contains(&count) {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to __builtin_assume_aligned"),
            ));
        }
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            let ty = if i == 0 {
                let qualified = crate::compat::cpp_try!(self.types_.qualified(void_type, kConst));
                crate::compat::cpp_try!(self.types_.pointer(qualified))
            } else {
                size_type
            };
            crate::compat::cpp_try!(self.convert_node(argument, ty, false, false));
        }
        let ty = crate::compat::cpp_try!(self.types_.pointer(void_type));
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::AssumeAligned.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_nondeterministic_value(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_nondeterministic_value takes one argument"),
            ));
        }
        let argument = BuiltinArgument(expr, 0);
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        let operand = crate::compat::cpp_try!(self.typed_value(Some(argument), scope));
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(1));
        let Some(operand) = operand else {
            return Ok(None);
        };
        let ty = operand.r#type.get().must().unqualified_type();
        if !self.dependent_type(ty)
            && (ty.kind != TypeKind::Fundamental || IsVoid(ty))
            && ty.kind != TypeKind::Vector
        {
            crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.base_.location,
                        Message::new(
                            c"__builtin_nondeterministic_value of a type that is no fundamental or vector type",
                        ),
                        false,
                    ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_node(argument, ty, false, false));
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(u64::from(Intrinsic::NondeterministicValue.0));

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_launder(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_launder takes one argument"),
            ));
        }
        let Some(operand) =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
        else {
            return Ok(None);
        };
        let ty = crate::compat::cpp_try!(self.decayed(operand));
        if !self.dependent_type(ty)
            && (ty.kind != TypeKind::Pointer
                || IsVoid(ty.element_type().must())
                || ty.element_type().must().unqualified_type().kind == TypeKind::Function)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_launder requires a pointer to an object type",),
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 0), ty, false, false,));
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::Launder.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_prefetch(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        int_type: &'a Type,
        void_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if if variant != 0 {
            count != 4
        } else {
            !(1..=3).contains(&count)
        } {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a prefetch builtin"),
            ));
        }
        let mut deferred = false;
        if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
            .is_none()
        {
            return Ok(None);
        }
        let qualified = crate::compat::cpp_try!(self.types_.qualified(void_type, kConst));
        let pointer = crate::compat::cpp_try!(self.types_.pointer(qualified));
        crate::compat::cpp_try!(
            self.convert_node(BuiltinArgument(expr, 0), pointer, false, false,)
        );
        for i in 1..count {
            let mut value = Constant::zero();
            let argument = BuiltinArgument(expr, i);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            let constant = crate::compat::cpp_try!(self.constant_value(
                Some(argument),
                Some(scope),
                &mut value,
                false,
            ));
            if !constant
                && !self
                    .body_field(|body| &body.function)
                    .flatten()
                    .is_some_and(|function| function.always_inline().get())
            {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"a prefetch control must be an integral constant"),
                ));
            }
            if variant == 0 && constant && value.bits > if i == 1 { 1 } else { 3 } {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"__builtin_prefetch control is outside its permitted range"),
                ));
            }
            deferred = deferred || !constant;
            crate::compat::cpp_try!(self.convert_node(argument, int_type, false, false));
        }
        let facts = crate::compat::cpp_try!(new_result(void_type));
        facts.set_value(u64::from(Intrinsic::Prefetch.0) | (u64::from(deferred) << 8));

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_variable_arguments(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: GnuBuiltin,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        void_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        let c23 = builtin == GnuBuiltin::C23VaStart;
        let kind = if variant == 0 {
            Intrinsic::VaStart
        } else if variant == 1 {
            Intrinsic::VaEnd
        } else {
            Intrinsic::VaCopy
        };
        if if c23 {
            count == 0
        } else {
            count != if kind == Intrinsic::VaEnd { 1 } else { 2 }
        } {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a variadic argument builtin"),
            ));
        }
        if kind == Intrinsic::VaStart
            && !self
                .body_field(|body| &body.function)
                .flatten()
                .is_some_and(|function| function.base.r#type.get().must().canonical_type().variadic)
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_va_start outside a variadic function"),
            ));
        }
        // C23 7.16.1.4: additional arguments are unevaluated.
        for i in 0..if c23 { 1 } else { count } {
            let argument = BuiltinArgument(expr, i);
            let Some(operand) = crate::compat::cpp_try!(self.typed_value(Some(argument), scope))
            else {
                return Ok(None);
            };
            if kind == Intrinsic::VaStart && i == 1 {
                continue;
            }
            if !super::super::variadic_h::IsVaList(operand.r#type.get().must()) {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"a variadic argument builtin's operand is no __builtin_va_list"),
                ));
            }
        }
        let facts = crate::compat::cpp_try!(new_result(void_type));
        facts.set_value(kind.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_alloca(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        void_type: &'a Type,
        size_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != if variant == 0 { 1 } else { 2 } {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a stack allocation builtin"),
            ));
        }
        if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
            .is_none()
        {
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_node(
            BuiltinArgument(expr, 0),
            size_type,
            false,
            false,
        ));
        let mut alignment = 16;
        if variant != 0 {
            let argument = BuiltinArgument(expr, 1);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            let mut bits = Constant::zero();
            let constant = if crate::compat::cpp_try!(self.constant_value(
                Some(argument),
                Some(scope),
                &mut bits,
                false,
            )) {
                Some(&bits)
            } else {
                None
            };
            let Some(constant) = constant.filter(|constant| {
                constant.r#type.is_some_and(IsIntegralType)
                    && constant.bits >= 8
                    && constant.bits < (1u64 << 32)
                    && (constant.bits & (constant.bits - 1)) == 0
            }) else {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(
                        c"stack alignment must be a power-of-two integral constant in bits",
                    ),
                ));
            };
            alignment = constant.bits / 8;
        }
        let ty = crate::compat::cpp_try!(self.types_.pointer(void_type));
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::Alloca.0 as u64 | (alignment << 8));

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_standard_bit_operation(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: GnuBuiltin,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        int_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let facts;
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        let stdc = builtin == GnuBuiltin::StdcBit;
        let fallback = !stdc && variant != 2 && count == 2;
        if count != 1 && !fallback {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a generic bit builtin"),
            ));
        }
        let Some(operand) =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
        else {
            return Ok(None);
        };
        let ty = operand.r#type.get().must().unqualified_type();
        let mut kind = IntegralKind::new(0, false, false, false);
        let fundamental = if ty.kind == TypeKind::Fundamental {
            ty.fundamental
        } else {
            FundamentalType::Void
        };
        if !IsIntegralType(ty)
            || !IntegralKindOf(ty, &mut kind)
            || kind.is_signed
            || fundamental == FundamentalType::Bool
            || fundamental == FundamentalType::Char8T
            || fundamental == FundamentalType::Char16T
            || fundamental == FundamentalType::Char32T
            || fundamental == FundamentalType::WcharT
            || (stdc && fundamental == FundamentalType::Char)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"a generic bit builtin of a type that is no unsigned integer type",),
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_operand(BuiltinArgument(expr, 0), ty));
        if stdc {
            let operation = StdcBitOp(variant);
            let mut width = kind.bits;
            if operand.flags() & kBitField != 0
                && let Some(variable) = operand.entity.get_as::<VariableEntity>()
                && let Some(field) = variable.data_member.get()
                && field.width.get() < u64::from(width)
            {
                width = field.width.get() as u32;
            }
            let result = if matches!(operation, StdcBitOp::BitCeil | StdcBitOp::BitFloor) {
                if kind.is_bit_precise && width != kind.bits {
                    crate::compat::cpp_try!(self.types_.bit_int(width, true))
                } else {
                    ty
                }
            } else {
                self.types_
                    .fundamental_ref(if operation == StdcBitOp::HasSingleBit {
                        FundamentalType::Bool
                    } else {
                        FundamentalType::UnsignedInt
                    })
                    .must()
            };
            facts = crate::compat::cpp_try!(new_result(result));
            facts.set_value(
                u64::from(Intrinsic::StdcBit.0)
                    | (u64::from(variant) << 8)
                    | (u64::from(width) << 16),
            );
        } else {
            if fallback {
                let argument = BuiltinArgument(expr, 1);
                let Some(zero) = crate::compat::cpp_try!(self.typed_value(Some(argument), scope))
                else {
                    return Ok(None);
                };
                let zero_type = zero.r#type.get().must().unqualified_type();
                if !IsIntegralOrUnscopedEnum(zero_type)
                    || !ptr::eq(self.promoted(zero_type), int_type)
                {
                    return Err(Self::error(
                        self,
                        argument.location,
                        Message::new(c"a generic bit builtin's second operand is no int"),
                    ));
                }
                crate::compat::cpp_try!(self.convert_node(argument, int_type, false, false));
            }
            facts = crate::compat::cpp_try!(new_result(int_type));
            facts.set_value(Intrinsic::GenericCountLeadingZeros.0 as u64 + variant as u64);
        }

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_generic_count(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        const WIDTHS: [FundamentalType; 3] = [
            FundamentalType::UnsignedShortInt,
            FundamentalType::UnsignedInt,
            FundamentalType::UnsignedLongLongInt,
        ];
        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a bit builtin"),
            ));
        }
        let argument = BuiltinArgument(expr, 0);
        if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
            return Ok(None);
        }
        let ty = self
            .types_
            .fundamental_ref(WIDTHS[((variant - 3) % 3) as usize])
            .must();
        crate::compat::cpp_try!(self.convert_node(argument, ty, false, false));
        let facts = crate::compat::cpp_try!(new_result(ty));
        let kind = if variant < 6 {
            Intrinsic::GenericCountLeadingZeros
        } else {
            Intrinsic::GenericCountTrailingZeros
        };
        facts.set_value(u64::from(kind.0) | (1 << 8));

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_bit_count(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: GnuBuiltin,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
        int_type: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a bit builtin"),
            ));
        }
        if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
            .is_none()
        {
            return Ok(None);
        }
        let operation = BitOperationOf(builtin, variant);
        let ty = self.types_.fundamental_ref(operation.argument).must();
        crate::compat::cpp_try!(self.convert_node(BuiltinArgument(expr, 0), ty, false, false,));
        let same_type =
            operation.kind == Intrinsic::BitReverse || operation.kind == Intrinsic::ByteSwap;
        let facts = crate::compat::cpp_try!(new_result(if same_type { ty } else { int_type }));
        facts.set_value(operation.kind.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_carry(
        &self,
        expr: Node<'a, CallExpr>,
        variant: u8,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 4 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"a carry or borrow builtin takes four arguments"),
            ));
        }
        let flag = self
            .types_
            .fundamental_ref(FundamentalType::UnsignedChar)
            .must();
        let word = self
            .types_
            .fundamental_ref(if variant & 1 != 0 {
                FundamentalType::UnsignedLongLongInt
            } else {
                FundamentalType::UnsignedInt
            })
            .must();
        let arguments = [
            flag,
            word,
            word,
            crate::compat::cpp_try!(self.types_.pointer(word)),
        ];
        for (i, parameter) in arguments.into_iter().enumerate() {
            let argument = BuiltinArgument(expr, i as u32);
            if crate::compat::cpp_try!(self.typed_value(Some(argument), scope)).is_none() {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_node(argument, parameter, false, false));
        }
        let facts = crate::compat::cpp_try!(new_result(flag));
        facts.set_value(u64::from(if variant < 2 {
            Intrinsic::AddCarry.0
        } else {
            Intrinsic::SubBorrow.0
        }));

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }

    fn check_builtin_address_of(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
        count: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let new_result =
            |ty: &'a Type| self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue);

        if count != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_addressof takes one argument"),
            ));
        }
        let Some(operand) =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
        else {
            return Ok(None);
        };
        if operand.category() != ValueCategory::LValue {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_addressof of something that is no lvalue"),
                false,
            ));
            return Ok(None);
        }
        let ty = crate::compat::cpp_try!(self.types_.pointer(operand.r#type.get().must()));
        let facts = crate::compat::cpp_try!(new_result(ty));
        facts.set_value(Intrinsic::AddressOf.0 as u64);

        facts.or_flags(kIntrinsic);
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn constant_p_call(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if expr.arguments.len() != 1 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_constant_p takes one argument"),
            ));
        }
        let operand = BuiltinArgument(expr, 0);
        let probe = super::super::analyzer_h::kConstantProbeOperand;
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(probe));
        let typed_operand = crate::compat::cpp_try!(self.typed_value(Some(operand), scope));
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(probe));
        let Some(typed_operand) = typed_operand else {
            return Ok(None);
        };
        let mut value = Constant::zero();
        let mut constant = crate::compat::cpp_try!(self.constant_value(
            Some(operand),
            Some(scope),
            &mut value,
            false,
        ));
        let ty = typed_operand.r#type.get().must().unqualified_type();
        if !constant
            && self.semantic()
            && self.template_depth_.get() == 0
            && (IsFloating(ty)
                || ty.kind == TypeKind::Pointer
                || ty.kind == TypeKind::Array
                || (ty.kind == TypeKind::Fundamental
                    && ty.fundamental == FundamentalType::NullptrT))
        {
            let mut interpreter = crate::compat::cpp_try!(
                super::super::constant_interpreter_h::ConstantInterpreter::new(self)
            );
            let mut result = ConstValueDraft::zero();
            constant = crate::compat::cpp_try!(interpreter.evaluate(operand, false, &mut result))
                && (result.kind == ValueKind::Floating
                    || result.kind == ValueKind::Binary128
                    || (result.kind == ValueKind::Pointer
                        && (result.root == RootKind::Null || result.root == RootKind::Literal)));
        }
        let ty = self.types_.fundamental_ref(FundamentalType::Int).must();
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kFolded);
        facts.set_value(u64::from(constant));
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn object_size_call(
        &self,
        expr: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if expr.arguments.len() != 2 {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"__builtin_object_size takes two arguments"),
            ));
        }
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        let pointer =
            crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope));
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(1));
        let Some(pointer) = pointer else {
            return Ok(None);
        };
        if crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 1)), scope))
            .is_none()
        {
            return Ok(None);
        }
        let ty = pointer.r#type.get().must().unqualified_type();
        if !self.dependent(ty)
            && ty.kind != TypeKind::Pointer
            && ty.kind != TypeKind::Array
            && !(ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT)
        {
            return Err(Self::error(
                self,
                BuiltinArgument(expr, 0).location,
                Message::new(c"the first argument of __builtin_object_size is no pointer"),
            ));
        }
        let mut kind = Constant::zero();
        let argument = BuiltinArgument(expr, 1);
        let constant = crate::compat::cpp_try!(self.constant_value(
            Some(argument),
            Some(scope),
            &mut kind,
            false,
        ));
        if constant && kind.bits > 3 {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(c"the second argument of __builtin_object_size is not from 0 to 3"),
            ));
        }
        if !constant && self.template_depth_.get() == 0 {
            return Err(Self::error(
                self,
                argument.location,
                Message::new(
                    c"the second argument of __builtin_object_size is no integral constant expression",
                ),
            ));
        }
        let ty = self.types_.size_type_ref();
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(Intrinsic::ObjectSize.0 as u64 | (kind.bits << 8));
        Ok(Some(facts.as_ref()))
    }
    pub(in super::super) fn floating_builtin(
        &self,
        expr: Node<'a, CallExpr>,
        builtin: &'a FunctionEntity,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let variant = builtin.builtin_variant.get();
        let count = expr.arguments.len();
        let integer = self.types_.fundamental_ref(FundamentalType::Int).must();
        if builtin.gnu_builtin.get() == GnuBuiltin::FloatConstant {
            let kind = variant as u32 / 3;
            let arguments = if kind == 2 { 0 } else { 1 };
            if count != arguments {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(c"wrong number of arguments to a floating constant builtin"),
                ));
            }
            if arguments == 1 {
                let character = self.types_.fundamental_ref(FundamentalType::Char).must();
                let qualified = crate::compat::cpp_try!(self.types_.qualified(character, kConst));
                let text = crate::compat::cpp_try!(self.types_.pointer(qualified));
                let arg0 = BuiltinArgument(expr, 0);
                if crate::compat::cpp_try!(self.typed_value(Some(arg0), scope)).is_none() {
                    return Ok(None);
                }
                let mut operand = arg0;
                while let Some(paren) = operand.downcast::<ParenExpr>() {
                    operand = paren.get().inner.get();
                }
                let mut payload = 0;
                let folded = operand.kind == ExprKind::Literal
                    && operand.get().facts.get().must().r#type.get().must().kind == TypeKind::Array
                    && operand.get().facts.get().must().flags() & kUserLiteral == 0
                    && crate::compat::cpp_try!(BuiltinNanText(Some(operand), &mut payload));
                if kind == 0 && !folded {
                    return self.library_nan_call(expr, variant % 3, scope);
                }
                if kind == 1 && !folded {
                    return Err(Self::error(
                        self,
                        arg0.location,
                        Message::new(c"__builtin_nans of no string literal spelling a payload"),
                    ));
                }
                crate::compat::cpp_try!(self.convert_node(arg0, text, false, false));
            }
            let ty = self
                .types_
                .fundamental_ref(FloatingOf((variant % 3) as u32))
                .must();
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ));
            facts.or_flags(kIntrinsic);
            facts.set_value(
                if kind == 0 {
                    Intrinsic::Nan
                } else if kind == 1 {
                    Intrinsic::NanSignaling
                } else {
                    Intrinsic::Inf
                }
                .0 as u64,
            );
            return Ok(Some(facts.as_ref()));
        }
        if builtin.gnu_builtin.get() == GnuBuiltin::FloatCompare {
            if count != 2 {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(c"wrong number of arguments to a floating comparison builtin"),
                ));
            }
            let Some(left) =
                crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 0)), scope))
            else {
                return Ok(None);
            };
            let Some(right) =
                crate::compat::cpp_try!(self.typed_value(Some(BuiltinArgument(expr, 1)), scope))
            else {
                return Ok(None);
            };
            let common = if IsArithmetic(left.r#type.get().must())
                && IsArithmetic(right.r#type.get().must())
            {
                Some(crate::compat::cpp_try!(self.usual_arithmetic(
                    left.r#type.get().must().unqualified_type(),
                    right.r#type.get().must().unqualified_type(),
                )))
            } else {
                None
            };
            let Some(common) = common.filter(|ty| IsFloating(ty)) else {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(c"a floating comparison of operands of no floating common type"),
                ));
            };
            crate::compat::cpp_try!(self.convert_operand(BuiltinArgument(expr, 0), common));
            crate::compat::cpp_try!(self.convert_operand(BuiltinArgument(expr, 1), common));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(integer),
                ValueCategory::PRValue,
            ));
            facts.or_flags(kIntrinsic);
            facts.set_value(Intrinsic::IsGreater.0 as u64 + variant as u64);
            return Ok(Some(facts.as_ref()));
        }
        const CLASSIFICATIONS: [Intrinsic; 8] = [
            Intrinsic::IsFinite,
            Intrinsic::IsInf,
            Intrinsic::IsNan,
            Intrinsic::IsNormal,
            Intrinsic::FpClassify,
            Intrinsic::SignBit,
            Intrinsic::IsInfSign,
            Intrinsic::IsSignaling,
        ];
        let kind = CLASSIFICATIONS[variant as usize];
        if count != if kind == Intrinsic::FpClassify { 6 } else { 1 } {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to a floating classification builtin"),
            ));
        }
        for i in 0..count {
            let argument = BuiltinArgument(expr, i);
            let Some(facts) = crate::compat::cpp_try!(self.typed_value(Some(argument), scope))
            else {
                return Ok(None);
            };
            let signature = builtin.base.r#type.get().must();
            if signature.param_count() != 0 {
                if crate::compat::cpp_try!(self.convert_node(
                    argument,
                    signature.param_list()[i as usize],
                    false,
                    false,
                ))
                .is_none()
                {
                    return Ok(None);
                }
            } else if i.wrapping_add(1) < count {
                crate::compat::cpp_try!(self.convert_node(argument, integer, false, false));
            } else if !IsFloating(facts.r#type.get().must()) {
                return Err(Self::error(
                    self,
                    argument.location,
                    Message::new(c"a floating classification of a non-floating operand"),
                ));
            } else {
                crate::compat::cpp_try!(
                    self.convert_operand(argument, facts.r#type.get().must().unqualified_type())
                );
            }
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(integer),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kIntrinsic);
        facts.set_value(kind.0 as u64);
        Ok(Some(facts.as_ref()))
    }
    pub(super) fn atomic_pointer_alignment(
        &self,
        argument: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<u64, AnalyzerFailure> {
        use super::super::target_model_h::inline_atomic_max_bytes;

        let mut expression = argument;
        loop {
            if let Some(paren) = expression.downcast::<ParenExpr>() {
                expression = paren.get().inner.get();
            } else if let Some(cast) = expression.downcast::<CastExpr>()
                && expression.get().facts.get().must().r#type.get().must().kind == TypeKind::Pointer
            {
                let source = cast
                    .get()
                    .operand
                    .get()
                    .must()
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type();
                if !self.c_source_.get()
                    && source.kind == TypeKind::Pointer
                    && cast.cast != TokenKind::KW_REINTERPET_CAST
                    && !IsVoid(
                        expression
                            .get()
                            .facts
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must()
                            .element_type()
                            .must(),
                    )
                {
                    break;
                }
                expression = cast.get().operand.get().must();
            } else {
                break;
            }
        }
        let ty = expression
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        if ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT {
            return Ok(u64::from(inline_atomic_max_bytes));
        }
        if IsIntegralOrUnscopedEnum(ty) {
            let mut address = Constant::zero();
            if !self.integral_constant(expression, Some(scope), &mut address)? {
                return Ok(1);
            }
            let bits = address.bits;
            return Ok(if bits == 0 {
                u64::from(inline_atomic_max_bytes)
            } else {
                bits.isolate_lowest_one()
            });
        }
        if let Some(unary) = expression.downcast::<UnaryExpr>()
            && unary.op == TokenKind::OP_AMP
        {
            let operand = unary.get().operand.get();
            let declared = if self.c_source_.get() {
                self.c_expression_alignment(operand.must())?
            } else {
                self.alias_alignment_of(operand, false)
            };
            if declared != 0 {
                return Ok(u64::from(declared));
            }
        }
        if ty.kind != TypeKind::Pointer && ty.kind != TypeKind::Array {
            return Ok(1);
        }
        let element = ty.element_type().must();
        let object = Self::alignment_element_ref(element, false).must();
        let incomplete = IsVoid(object)
            || object.kind == TypeKind::Function
            || object
                .class_entity()
                .is_some_and(|entity| !entity.complete.get())
            || object
                .enum_entity()
                .is_some_and(|entity| entity.underlying.is_null());
        if incomplete {
            return Ok(1);
        }
        let mut size = 0;
        let mut alignment = 0;
        Ok(
            if self.type_size(object, &mut size, &mut alignment, argument.location)? {
                alignment
            } else {
                1
            },
        )
    }
    pub(super) fn atomic_lock_free(
        &self,
        expr: Node<'a, CallExpr>,
        compile_time: bool,
        pointer_operand: bool,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::super::semantic_types_h::kVolatile;
        use super::super::target_model_h::{is_inline_atomic_size, is_wasm};

        if expr.arguments.len() != if pointer_operand { 2 } else { 1 } {
            Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"wrong number of arguments to an atomic lock-free query"),
                false,
            )?;
            return Ok(None);
        }
        let size_type = self.types_.size_type_ref();
        let size_expr = BuiltinArgument(expr, 0);
        if self.typed_value(Some(size_expr), scope)?.is_none()
            || self
                .convert_node(size_expr, size_type, false, false)?
                .is_none()
        {
            return Ok(None);
        }
        let mut size = Constant::zero();
        let constant_size = self.integral_constant(size_expr, Some(scope), &mut size)?;
        if compile_time && !constant_size {
            Self::substitution_error(
                self,
                size_expr.location,
                Message::new(c"__atomic_always_lock_free of a size that is no constant"),
                false,
            )?;
            return Ok(None);
        }
        let bytes = if is_wasm(self.types_.target()) {
            u64::from(size.bits as u32)
        } else {
            size.bits
        };
        let mut proven =
            self.atomics_enabled_.get() && constant_size && is_inline_atomic_size(bytes);
        if pointer_operand {
            let pointer = BuiltinArgument(expr, 1);
            let Some(address) = self.typed_value(Some(pointer), scope)? else {
                return Ok(None);
            };
            let mut argument_type = self.decayed(address)?;
            if argument_type.kind != TypeKind::Pointer
                || argument_type.element_type().must().kind == TypeKind::Function
            {
                let void = self.types_.fundamental_ref(FundamentalType::Void).must();
                let opaque = self.types_.qualified(void, kConst | kVolatile)?;
                argument_type = self.types_.pointer(opaque)?;
            }
            if self
                .convert_node(pointer, argument_type, false, false)?
                .is_none()
            {
                return Ok(None);
            }
            if proven {
                proven = bytes <= self.atomic_pointer_alignment(pointer, scope)?;
            }
        }
        let facts = self.new_facts_node(
            expr.upcast(),
            Some(self.types_.fundamental_ref(FundamentalType::Bool).must()),
            ValueCategory::PRValue,
        )?;
        if compile_time || proven {
            facts.or_flags(kFolded);
            facts.set_value(u64::from(proven));
        } else {
            facts.or_flags(kIntrinsic);
            facts.set_value(
                u64::from(Intrinsic::AtomicIsLockFree.0)
                    | (u64::from(!self.atomics_enabled_.get()) << 8),
            );
        }
        Ok(Some(facts.as_ref()))
    }
}
