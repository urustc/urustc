use super::*;
impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(in super::super) fn arithmetic(
        &mut self,
        e: Node<'a, BinaryExpr>,
        lv: &ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let loc = e.base_.location;
        let op = e.op;
        let left_expr = e.get().left.get().must();
        let right_expr = e.get().right.get().must();
        let rf = WithoutParentheses(right_expr).get().facts.get().must();
        let additive = matches!(op, TokenKind::OP_PLUS | TokenKind::OP_MINUS);
        let pr = additive && IsPointer(Decayed(self.analyzer_.types_, rf.r#type.get().must())?);
        let result_ty = e.get().base_.facts.get().must().r#type.get().must();
        let relocation =
            self.c_static_initializer_ && additive && IsIntegralOrUnscopedEnum(result_ty);
        if (lv.kind == ValueKind::Pointer && !relocation) || pr {
            return Ok(self.fail(
                loc,
                Message::new(c"pointer arithmetic outside constant evaluation"),
            ));
        }
        let mut left = *lv;
        let mut right = ConstValueDraft::zero();
        if !cpp_try!(
            self.apply_standard_ref(
                left_expr,
                WithoutParentheses(left_expr)
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow(),
                &mut left,
            )
        ) || !cpp_try!(self.operand(right_expr, &mut right))
        {
            return Ok(false);
        }
        let ty = result_ty.unqualified_type();
        if relocation && (left.kind == ValueKind::Pointer || right.kind == ValueKind::Pointer) {
            let left_address = left.kind == ValueKind::Pointer;
            let subtract = op == TokenKind::OP_MINUS;
            let addend = if left_address { right } else { left };
            if addend.kind != ValueKind::Integer
                || (subtract && !left_address)
                || IsWideIntegral(addend.r#type().must())
            {
                return Ok(self.fail(
                    loc,
                    Message::new(
                        c"an integer address initializer requires one symbol and a numeric addend",
                    ),
                ));
            }
            *out = if left_address { left } else { right };
            let base = out.address_offset() as u64;
            out.set_address_offset(if subtract {
                base.wrapping_sub(addend.bits())
            } else {
                base.wrapping_add(addend.bits())
            } as i64);
            return Ok(true);
        }
        if IsComplex(ty) {
            return self.complex_operation(op, ty, &left, &right, out, loc);
        }
        if IsFloating(ty) {
            if !cpp_try!(self.convert_scalar(&mut left, ty, loc))
                || !cpp_try!(self.convert_scalar(&mut right, ty, loc))
            {
                return Ok(false);
            }
            if self.c_static_initializer_
                && op == TokenKind::OP_DIV
                && CStaticFloatingZeroDivision(&left, &right, out)?
            {
                return Ok(true);
            }
            if left.kind == ValueKind::Binary128 {
                return Ok(
                    cpp_try!(Binary128Operation(op, Some(ty), &left, &right, out))
                        || self.fail(
                            loc,
                            Message::new(c"a binary128 operation with an undefined result"),
                        ),
                );
            }
            let mut r = LongDouble::from_words(0, 0);
            if !cpp_try!(self.floating_operation(
                op,
                ty,
                left.floating().value,
                right.floating().value,
                &mut r,
                loc,
            )) {
                return Ok(false);
            }
            *out = cpp_try!(FloatingValue(ty, r));
            return Ok(true);
        }
        if left.kind != ValueKind::Integer || right.kind != ValueKind::Integer {
            return Ok(self.fail(
                loc,
                Message::new(c"an arithmetic operand that is not an integer"),
            ));
        }
        let right_ty = right.r#type().must();
        if IsWideIntegral(ty) {
            let mut r = 0;
            let shift = op == TokenKind::OP_LSHIFT || op == TokenKind::OP_RSHIFT;
            let defined = if shift {
                WideShift(
                    op,
                    KindOf(ty),
                    WideInteger(&left),
                    KindOf(right_ty),
                    right.bits(),
                    &mut r,
                    self.analyzer_.c_before_c99_.get(),
                )
            } else {
                WideOperation(
                    op,
                    KindOf(ty),
                    WideInteger(&left),
                    WideInteger(&right),
                    &mut r,
                )
            };
            if shift && IsWideIntegral(right_ty) && right.high_bits() != 0 && defined {
                return Ok(self.fail(loc, Message::new(c"a shift outside its defined range")));
            }
            if !defined {
                return Ok(self.fail(
                    loc,
                    Message::new(if shift {
                        c"a shift outside its defined range"
                    } else {
                        c"an arithmetic operation with an undefined result"
                    }),
                ));
            }
            *out = WideValue(ty, r);
            return Ok(true);
        }
        let mut bits = 0u64;
        if op == TokenKind::OP_LSHIFT || op == TokenKind::OP_RSHIFT {
            let ok = IntegralShift(
                op,
                KindOf(ty),
                left.bits(),
                KindOf(right_ty),
                right.bits(),
                &mut bits,
                self.analyzer_.c_before_c99_.get(),
            );
            *out = IntegerValue(Some(ty), bits);
            if !ok {
                return Ok(self.fail(loc, Message::new(c"a shift outside its defined range")));
            }
            return Ok(true);
        }
        let ok = IntegralOperation(op, KindOf(ty), left.bits(), right.bits(), &mut bits);
        *out = IntegerValue(Some(ty), bits);
        if !ok {
            return Ok(self.fail(
                loc,
                Message::new(c"an arithmetic operation with an undefined result"),
            ));
        }
        Ok(true)
    }
    pub(in super::super) fn pointer_arithmetic(
        &mut self,
        e: Node<'a, BinaryExpr>,
        lv: Option<&ConstValueDraft<'a>>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let loc = e.base_.location;
        let types = self.analyzer_.types_;
        let left_expr = e.get().left.get().must();
        let right_expr = e.get().right.get().must();
        let lt = cpp_try!(Decayed(
            types,
            WithoutParentheses(left_expr)
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must(),
        ));
        let rt = cpp_try!(Decayed(
            types,
            WithoutParentheses(right_expr)
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must(),
        ));
        let left_pointer = IsPointer(lt);
        let right_pointer = IsPointer(rt);
        if self.c_static_initializer_
            && left_pointer != right_pointer
            && !self.analyzer_.c_integer_constant_operands(
                if left_pointer { right_expr } else { left_expr },
                false,
                None,
            )?
        {
            return Ok(self.fail(
                loc,
                Message::new(
                    c"an offset in a C address constant must be an integer constant expression",
                ),
            ));
        }
        let mut l = ConstValueDraft::zero();
        let mut r = ConstValueDraft::zero();
        if let Some(lv) = lv {
            l = *lv;
        } else if !cpp_try!(self.rvalue(left_expr, &mut l)) {
            return Ok(false);
        }
        if !cpp_try!(self.rvalue(right_expr, &mut r)) {
            return Ok(false);
        }
        let result_ty = e
            .get()
            .base_
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        if left_pointer && right_pointer {
            if l.root != r.root
                || l.count() != r.count()
                || l.extra() != r.extra()
                || (l.address_entity().raw_addr() != r.address_entity().raw_addr()
                    && !cpp_try!(self.same_literal(&l, &r)))
            {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a difference of pointers into different objects"),
                ));
            }
            let lt_elem = lt.element_type().must();
            if self.analyzer_.c_source() && (IsVoid(lt_elem) || lt_elem.kind == TypeKind::Function)
            {
                *out = IntegerValue(
                    Some(result_ty),
                    (l.address_offset() as u64).wrapping_sub(r.address_offset() as u64),
                );
                return Ok(true);
            }
            let size = cpp_try!(self.size_of(lt_elem, loc)) as i64;
            if size == 0 {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a difference of pointers to an incomplete type"),
                ));
            }
            let (mut lf, mut lb, mut rf, mut rb) = (0, 0, 0, 0);
            if l.root == RootKind::Null {
                lf = 0;
                rf = 0;
            } else if !cpp_try!(self.array_of(
                &PlaceOf(&l, Some(lt_elem)),
                size,
                &mut lf,
                &mut lb,
                loc,
            )) || !cpp_try!(self.array_of(
                &PlaceOf(&r, rt.element_type()),
                size,
                &mut rf,
                &mut rb,
                loc,
            )) {
                return Ok(false);
            }
            if lf != rf || lb != rb {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a difference of pointers into different arrays"),
                ));
            }
            *out = IntegerValue(
                Some(result_ty),
                (l.address_offset().wrapping_sub(r.address_offset()) / size) as u64,
            );
            return Ok(true);
        }
        let mut pointer = if left_pointer { l } else { r };
        let count = if left_pointer { r } else { l };
        if pointer.kind != ValueKind::Pointer || count.kind != ValueKind::Integer {
            return Ok(self.fail(
                loc,
                Message::new(c"pointer arithmetic outside constant evaluation"),
            ));
        }
        // Retain the original signedness query and identical source casts.
        let mut steps = {
            let _ = KindOf(count.r#type().must()).is_signed;
            count.bits() as i64
        };
        if e.op == TokenKind::OP_MINUS {
            steps = steps.wrapping_neg();
        }
        pointer.set_type(Some(result_ty));
        if !cpp_try!(self.advance(&mut pointer, steps, loc)) {
            return Ok(false);
        }
        *out = pointer;
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn comparison(
        &mut self,
        e: Node<'a, BinaryExpr>,
        lv: &ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let loc = e.base_.location;
        let op = e.op;
        let left_expr = e.get().left.get().must();
        let right_expr = e.get().right.get().must();
        let mut l = *lv;
        let mut r = ConstValueDraft::zero();
        if !cpp_try!(
            self.apply_standard_ref(
                left_expr,
                WithoutParentheses(left_expr)
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow(),
                &mut l,
            )
        ) || !cpp_try!(self.operand(right_expr, &mut r))
        {
            return Ok(false);
        }
        self.scalar_comparison(op, l, r, out, loc)
    }
    #[inline(never)]
    pub(in super::super) fn scalar_comparison(
        &mut self,
        op: TokenKind,
        mut l: ConstValueDraft<'a>,
        mut r: ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
        loc: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let boolean = self.analyzer_.types_.fundamental_ref(FundamentalType::Bool);
        if l.kind == ValueKind::Array || r.kind == ValueKind::Array {
            let mut result = false;
            if !cpp_try!(self.complex_equal(op == TokenKind::OP_EQ, &l, &r, &mut result, loc)) {
                return Ok(false);
            }
            *out = IntegerValue(boolean, u64::from(result));
            return Ok(true);
        }
        if l.kind == ValueKind::MemberPointer || r.kind == ValueKind::MemberPointer {
            let common = if l.kind == ValueKind::MemberPointer {
                l.r#type().must()
            } else {
                r.r#type().must()
            };
            if !cpp_try!(self.convert_scalar(&mut l, common, loc))
                || !cpp_try!(self.convert_scalar(&mut r, common, loc))
            {
                return Ok(false);
            }
            let a = l.address_entity().as_entity();
            let b = r.address_entity().as_entity();
            let virt = a
                .and_then(|ent| ent.downcast::<FunctionEntity>())
                .is_some_and(|f| f.is_virtual.get())
                || b.and_then(|ent| ent.downcast::<FunctionEntity>())
                    .is_some_and(|f| f.is_virtual.get());
            if virt && a.is_some() && b.is_some() {
                return Ok(self.fail(
                    loc,
                    Message::new(
                        c"an unspecified comparison of pointers to virtual member functions",
                    ),
                ));
            }
            let same_entity = a.map(GraphRef::as_ptr) == b.map(GraphRef::as_ptr);
            let equal = same_entity && (a.is_none() || l.address_offset() == r.address_offset());
            *out = IntegerValue(boolean, u64::from((op == TokenKind::OP_EQ) == equal));
            return Ok(true);
        }
        if l.kind == ValueKind::Pointer || r.kind == ValueKind::Pointer {
            if l.kind == ValueKind::Integer && l.bits() == 0 {
                cpp_try!(self.convert_scalar(&mut l, r.r#type().must(), loc));
            }
            if r.kind == ValueKind::Integer && r.bits() == 0 {
                cpp_try!(self.convert_scalar(&mut r, l.r#type().must(), loc));
            }
            if l.kind != ValueKind::Pointer || r.kind != ValueKind::Pointer {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a comparison of a pointer with a non-pointer"),
                ));
            }
            if (l.root == RootKind::Unknown || r.root == RootKind::Unknown)
                && l.root != RootKind::Null
                && r.root != RootKind::Null
                && (l.root != r.root
                    || l.address_entity().raw_addr() != r.address_entity().raw_addr())
            {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a comparison of unspecified object identities"),
                ));
            }
            let same = l.root == r.root
                && l.count() == r.count()
                && l.extra() == r.extra()
                && (l.address_entity().raw_addr() == r.address_entity().raw_addr()
                    || cpp_try!(self.same_literal(&l, &r)));
            if op == TokenKind::OP_EQ || op == TokenKind::OP_NE {
                let equal = same && l.address_offset() == r.address_offset();
                *out = IntegerValue(boolean, u64::from((op == TokenKind::OP_EQ) == equal));
                return Ok(true);
            }
            if self.c_static_initializer_
                && self.analyzer_.hosted_.get()
                && matches!(l.root, RootKind::AbsoluteAddress | RootKind::Null)
                && matches!(r.root, RootKind::AbsoluteAddress | RootKind::Null)
            {
                *out = IntegerValue(
                    boolean,
                    u64::from(IntegralCompare(
                        op,
                        false,
                        l.address_offset() as u64,
                        r.address_offset() as u64,
                    )),
                );
                return Ok(true);
            }
            if !same || l.root == RootKind::Null || l.root == RootKind::Function {
                return Ok(self.fail(loc, Message::new(c"an unspecified pointer comparison")));
            }
            let Some(root) = cpp_try!(
                self.root_type(&PlaceOf(&l, l.r#type().and_then(Type::element_type)), loc,)
            ) else {
                return Ok(self.fail(loc, Message::new(c"an unspecified pointer comparison")));
            };
            if !cpp_try!(self.ordered(root, l.address_offset(), r.address_offset(), 0)) {
                return Ok(self.fail(loc, Message::new(c"an unspecified pointer comparison")));
            }
            *out = IntegerValue(
                boolean,
                u64::from(IntegralCompare(
                    op,
                    true,
                    l.address_offset() as u64,
                    r.address_offset() as u64,
                )),
            );
            return Ok(true);
        }
        if l.kind == ValueKind::Binary128 || r.kind == ValueKind::Binary128 {
            let common = if l.kind == ValueKind::Binary128 {
                l.r#type().must()
            } else {
                r.r#type().must()
            };
            if !cpp_try!(self.convert_scalar(&mut l, common, loc))
                || !cpp_try!(self.convert_scalar(&mut r, common, loc))
            {
                return Ok(false);
            }
            *out = IntegerValue(boolean, u64::from(Binary128Comparison(op, &l, &r)));
            return Ok(true);
        }
        if l.kind == ValueKind::Floating || r.kind == ValueKind::Floating {
            let common = if l.kind == ValueKind::Floating {
                l.r#type().must()
            } else {
                r.r#type().must()
            };
            if !cpp_try!(self.convert_scalar(&mut l, common, loc))
                || !cpp_try!(self.convert_scalar(&mut r, common, loc))
            {
                return Ok(false);
            }
            let cmp = l.floating().value.compare(r.floating().value);
            let result = match op {
                TokenKind::OP_EQ => cmp == Some(Ordering::Equal),
                TokenKind::OP_NE => cmp != Some(Ordering::Equal),
                TokenKind::OP_LT => cmp == Some(Ordering::Less),
                TokenKind::OP_GT => cmp == Some(Ordering::Greater),
                TokenKind::OP_LE => cmp.is_some_and(|c| c != Ordering::Greater),
                _ => cmp.is_some_and(|c| c != Ordering::Less),
            };
            *out = IntegerValue(boolean, u64::from(result));
            return Ok(true);
        }
        if l.kind != ValueKind::Integer || r.kind != ValueKind::Integer {
            return Ok(self.fail(
                loc,
                Message::new(c"a comparison of values that are not scalars"),
            ));
        }
        let l_ty = l.r#type().must();
        let r_ty = r.r#type().must();
        let signed = KindOf(l_ty).is_signed;
        let result = if IsWideIntegral(l_ty) || IsWideIntegral(r_ty) {
            WideCompare(op, signed, WideInteger(&l), WideInteger(&r))
        } else {
            IntegralCompare(op, signed, l.bits(), r.bits())
        };
        *out = IntegerValue(boolean, u64::from(result));
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn logical(
        &mut self,
        e: Node<'a, BinaryExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut left = false;
        if !cpp_try!(self.truth(e.get().left.get().must(), &mut left)) {
            return Ok(false);
        }
        let decided = if e.op == TokenKind::OP_LOR {
            left
        } else {
            !left
        };
        let mut result = left;
        if !decided && !cpp_try!(self.truth(e.get().right.get().must(), &mut result)) {
            return Ok(false);
        }
        *out = IntegerValue(
            self.analyzer_.types_.fundamental_ref(FundamentalType::Bool),
            u64::from(result),
        );
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn assignment(
        &mut self,
        e: Node<'a, BinaryExpr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if self.c_constant_expression_ {
            return Ok(self.fail(
                e.base_.location,
                Message::new(c"an evaluated assignment in a C constant expression"),
            ));
        }
        let loc = e.base_.location;
        if e.get().base_.facts.get().must().flags() & kOperatorCall != 0 {
            return self.call_place(e.upcast(), out);
        }
        let left_expr = e.get().left.get().must();
        let right_expr = e.get().right.get().must();
        let ty = WithoutParentheses(left_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let mut v = ConstValueDraft::zero();
        if let Some(list) = right_expr.downcast::<BracedInitList>() {
            let elements = list.get().elements.as_slice();
            if elements.is_empty() {
                v.set_type(Some(ty.unqualified_type()));
                cpp_try!(self.zero_draft(&mut v));
                v.flags = 0;
            } else if !cpp_try!(self.operand(elements[0].get().must(), &mut v)) {
                return Ok(false);
            }
        } else if !cpp_try!(self.operand(right_expr, &mut v)) {
            return Ok(false);
        }
        if !cpp_try!(self.convert_scalar(&mut v, ty, loc))
            || !cpp_try!(self.glvalue(left_expr, out))
        {
            return Ok(false);
        }
        v.flags &= !kValueZeroed;
        self.write(out, &v, loc)
    }
    #[inline(never)]
    pub(in super::super) fn compound_assignment(
        &mut self,
        e: Node<'a, BinaryExpr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if self.c_constant_expression_ {
            return Ok(self.fail(
                e.base_.location,
                Message::new(c"an evaluated assignment in a C constant expression"),
            ));
        }
        let loc = e.base_.location;
        let f = e.get().base_.facts.get().must();
        if f.flags() & kOperatorCall != 0 {
            return self.call_place(e.upcast(), out);
        }
        let op = match e.op {
            TokenKind::OP_PLUSASS => TokenKind::OP_PLUS,
            TokenKind::OP_MINUSASS => TokenKind::OP_MINUS,
            TokenKind::OP_STARASS => TokenKind::OP_STAR,
            TokenKind::OP_DIVASS => TokenKind::OP_DIV,
            TokenKind::OP_MODASS => TokenKind::OP_MOD,
            TokenKind::OP_BANDASS => TokenKind::OP_AMP,
            TokenKind::OP_BORASS => TokenKind::OP_BOR,
            TokenKind::OP_XORASS => TokenKind::OP_XOR,
            TokenKind::OP_LSHIFTASS => TokenKind::OP_LSHIFT,
            TokenKind::OP_RSHIFTASS => TokenKind::OP_RSHIFT,
            _ => {
                return Ok(self.fail(
                    loc,
                    Message::new(c"an assignment outside constant evaluation"),
                ));
            }
        };
        let left_expr = e.get().left.get().must();
        let right_expr = e.get().right.get().must();
        let lt = WithoutParentheses(left_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let mut old = ConstValueDraft::zero();
        let mut right = ConstValueDraft::zero();
        if !cpp_try!(self.glvalue(left_expr, out)) || !cpp_try!(self.read(out, &mut old, loc)) {
            return Ok(false);
        }
        if IsPointer(lt) {
            if !cpp_try!(self.rvalue(right_expr, &mut right)) || right.kind != ValueKind::Integer {
                return Ok(false);
            }
            let steps = right.bits() as i64;
            if !cpp_try!(self.advance(
                &mut old,
                if op == TokenKind::OP_MINUS {
                    steps.wrapping_neg()
                } else {
                    steps
                },
                loc,
            )) {
                return Ok(false);
            }
            return self.write(out, &old, loc);
        }
        let operation = f.target().map_or(lt, Type::unqualified_type);
        if !cpp_try!(self.operand(right_expr, &mut right))
            || !cpp_try!(self.convert_scalar(&mut old, operation, loc))
        {
            return Ok(false);
        }
        let mut result = ConstValueDraft::zero();
        if IsComplex(operation) {
            if !cpp_try!(self.complex_operation(op, operation, &old, &right, &mut result, loc)) {
                return Ok(false);
            }
        } else if old.kind == ValueKind::Binary128 {
            if !cpp_try!(ConvertBinary128(&mut right, operation))
                || !cpp_try!(Binary128Operation(
                    op,
                    Some(operation),
                    &old,
                    &right,
                    &mut result,
                ))
            {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a binary128 assignment outside its range"),
                ));
            }
        } else if IsFloating(operation) {
            let mut value = LongDouble::from_words(0, 0);
            if !cpp_try!(self.convert_scalar(&mut right, operation, loc))
                || !cpp_try!(self.floating_operation(
                    op,
                    operation,
                    old.floating().value,
                    right.floating().value,
                    &mut value,
                    loc,
                ))
            {
                return Ok(false);
            }
            result = cpp_try!(FloatingValue(operation, value));
        } else {
            if old.kind != ValueKind::Integer || right.kind != ValueKind::Integer {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a compound assignment of values that are not integers"),
                ));
            }
            let shift = op == TokenKind::OP_LSHIFT || op == TokenKind::OP_RSHIFT;
            let defined = if IsWideIntegral(operation) {
                let mut wide = 0;
                let kind = KindOf(operation);
                if !shift && !cpp_try!(self.convert_scalar(&mut right, operation, loc)) {
                    return Ok(false);
                }
                let right_ty = right.r#type().must();
                let d = if shift {
                    WideShift(
                        op,
                        kind,
                        WideInteger(&old),
                        KindOf(right_ty),
                        right.bits(),
                        &mut wide,
                        self.analyzer_.c_before_c99_.get(),
                    ) && !(IsWideIntegral(right_ty) && right.high_bits() != 0)
                } else {
                    WideOperation(op, kind, WideInteger(&old), WideInteger(&right), &mut wide)
                };
                result = WideValue(operation, wide);
                d
            } else if shift {
                let mut bits = 0u64;
                let d = IntegralShift(
                    op,
                    KindOf(operation),
                    old.bits(),
                    KindOf(right.r#type().must()),
                    right.bits(),
                    &mut bits,
                    self.analyzer_.c_before_c99_.get(),
                );
                result = IntegerValue(Some(operation), bits);
                d
            } else {
                let mut bits = 0u64;
                let d =
                    IntegralOperation(op, KindOf(operation), old.bits(), right.bits(), &mut bits);
                result = IntegerValue(Some(operation), bits);
                d
            };
            if !defined {
                return Ok(self.fail(
                    loc,
                    Message::new(c"an arithmetic operation with an undefined result"),
                ));
            }
        }
        Ok(cpp_try!(self.convert_scalar(&mut result, lt, loc))
            && cpp_try!(self.write(out, &result, loc)))
    }
    #[inline(never)]
    pub(in super::super) fn unary(
        &mut self,
        e: Node<'a, UnaryExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let loc = e.base_.location;
        let f = e.get().base_.facts.get().must();
        let op = e.op;
        if f.flags() & kOperatorCall != 0 {
            return self.call_value(e.upcast(), out);
        }
        let operand = e.get().operand.get().must();
        match op {
            TokenKind::OP_AMP => {
                // C 6.5.3.2p3 cancels &* before designating an object.
                if self.analyzer_.c_source_.get() {
                    let inner = WithoutParentheses(operand);
                    if let Some(indirection) = inner.downcast::<UnaryExpr>()
                        && indirection.op == TokenKind::OP_STAR
                    {
                        return self.operand(indirection.get().operand.get().must(), out);
                    }
                }
                let ty = f.r#type.get().must().unqualified_type();
                if ty.kind == TypeKind::MemberPointer {
                    let Some(member) = WithoutParentheses(operand)
                        .get()
                        .facts
                        .get()
                        .must()
                        .entity
                        .handle()
                    else {
                        return Ok(
                            self.fail(loc, Message::new(c"a pointer to member of no member"))
                        );
                    };
                    *out = NullMemberPointer(Some(ty));
                    out.set_address_entity(ConstEntityRef::Entity(member));
                    return Ok(true);
                }
                let mut p = ConstPlace::zero();
                if !cpp_try!(self.glvalue(operand, &mut p)) {
                    return Ok(false);
                }
                if p.bit_field().is_some() {
                    return Ok(self.fail(loc, Message::new(c"the address of a bit-field")));
                }
                *out = PointerTo(&p, Some(ty));
                Ok(true)
            }
            TokenKind::OP_LNOT => {
                let mut v = false;
                if !cpp_try!(self.truth(operand, &mut v)) {
                    return Ok(false);
                }
                *out = IntegerValue(
                    self.analyzer_.types_.fundamental_ref(FundamentalType::Bool),
                    u64::from(!v),
                );
                Ok(true)
            }
            TokenKind::OP_PLUS => self.operand(operand, out),
            TokenKind::OP_MINUS | TokenKind::OP_COMPL => {
                let mut v = ConstValueDraft::zero();
                if !cpp_try!(self.operand(operand, &mut v)) {
                    return Ok(false);
                }
                let ty = f.r#type.get().must().unqualified_type();
                if IsComplex(ty) {
                    return self.complex_unary(op, ty, &v, out, loc);
                }
                if v.kind == ValueKind::Binary128 && op == TokenKind::OP_MINUS {
                    *out = v;
                    out.set_type(Some(ty));
                    out.set_high_bits(out.high_bits() ^ (1u64 << 63));
                    return Ok(true);
                }
                if v.kind == ValueKind::Floating && op == TokenKind::OP_MINUS {
                    *out = cpp_try!(FloatingValue(ty, v.floating().value.negated()));
                    return Ok(true);
                }
                if v.kind != ValueKind::Integer {
                    return Ok(
                        self.fail(loc, Message::new(c"a unary operand that is not an integer"))
                    );
                }
                if IsWideIntegral(ty) {
                    let mut r = !WideInteger(&v);
                    if op == TokenKind::OP_MINUS
                        && !WideOperation(
                            TokenKind::OP_MINUS,
                            KindOf(ty),
                            0,
                            WideInteger(&v),
                            &mut r,
                        )
                    {
                        return Ok(self.fail(loc, Message::new(c"a negation that overflows")));
                    }
                    *out = WideValue(ty, r);
                    return Ok(true);
                }
                if op == TokenKind::OP_COMPL {
                    *out = IntegerValue(Some(ty), ConvertIntegral(!v.bits(), KindOf(ty)));
                    return Ok(true);
                }
                let mut bits = 0u64;
                let ok = IntegralOperation(TokenKind::OP_MINUS, KindOf(ty), 0, v.bits(), &mut bits);
                *out = IntegerValue(Some(ty), bits);
                if !ok {
                    return Ok(self.fail(loc, Message::new(c"a negation that overflows")));
                }
                Ok(true)
            }
            _ => {
                let mut p = ConstPlace::zero();
                Ok(cpp_try!(self.glvalue(e.upcast(), &mut p)) && cpp_try!(self.read(&p, out, loc)))
            }
        }
    }
    #[inline(never)]
    pub(in super::super) fn increment(
        &mut self,
        e: Node<'a, UnaryExpr>,
        postfix: bool,
        place: &mut ConstPlace<'a>,
        old: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if self.c_constant_expression_ {
            return Ok(self.fail(
                e.base_.location,
                Message::new(c"an evaluated increment or decrement in a C constant expression"),
            ));
        }
        let loc = e.base_.location;
        if e.get().base_.facts.get().must().flags() & kOperatorCall != 0 {
            return if postfix {
                self.call_value(e.upcast(), old)
            } else {
                self.call_place(e.upcast(), place)
            };
        }
        let operand = e.get().operand.get().must();
        if !cpp_try!(self.glvalue(operand, place)) || !cpp_try!(self.read(place, old, loc)) {
            return Ok(false);
        }
        let dec = e.op == TokenKind::OP_DEC;
        let ty = WithoutParentheses(operand)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let mut stepped = *old;
        if IsComplex(ty) {
            let real = self.element_draft(old, 0);
            let imag = self.element_draft(old, 1);
            cpp_try!(self.complex_value(ty, &real, &imag, old));
            if !cpp_try!(self.complex_step(ty, old, dec, &mut stepped, loc)) {
                return Ok(false);
            }
        } else if old.kind == ValueKind::Pointer {
            if !cpp_try!(self.advance(&mut stepped, if dec { -1 } else { 1 }, loc)) {
                return Ok(false);
            }
        } else if old.kind == ValueKind::Binary128 {
            let mut one = IntegerValue(
                self.analyzer_.types_.fundamental_ref(FundamentalType::Int),
                1,
            );
            if !cpp_try!(ConvertBinary128(&mut one, ty))
                || !cpp_try!(Binary128Operation(
                    if dec {
                        TokenKind::OP_MINUS
                    } else {
                        TokenKind::OP_PLUS
                    },
                    Some(ty),
                    old,
                    &one,
                    &mut stepped,
                ))
            {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a binary128 increment outside its range"),
                ));
            }
        } else if old.kind == ValueKind::Floating {
            let mut r = LongDouble::from_words(0, 0);
            if !cpp_try!(self.floating_operation(
                if dec {
                    TokenKind::OP_MINUS
                } else {
                    TokenKind::OP_PLUS
                },
                ty,
                old.floating().value,
                LongDouble::from_unsigned(1),
                &mut r,
                loc,
            )) {
                return Ok(false);
            }
            stepped = cpp_try!(FloatingValue(ty, r));
        } else if IsBool(ty) {
            stepped = IntegerValue(Some(ty), 1);
        } else if old.kind == ValueKind::Integer && IsWideIntegral(ty) {
            let mut r = 0;
            if !WideOperation(
                if dec {
                    TokenKind::OP_MINUS
                } else {
                    TokenKind::OP_PLUS
                },
                KindOf(ty),
                WideInteger(old),
                1,
                &mut r,
            ) {
                return Ok(self.fail(loc, Message::new(c"an increment that overflows")));
            }
            stepped = WideValue(ty, r);
        } else if old.kind == ValueKind::Integer {
            let promoted = PromotedIntegralType(self.analyzer_.types_, ty);
            let mut bits = 0;
            if !IntegralOperation(
                if dec {
                    TokenKind::OP_MINUS
                } else {
                    TokenKind::OP_PLUS
                },
                KindOf(promoted),
                old.bits(),
                1,
                &mut bits,
            ) {
                return Ok(self.fail(loc, Message::new(c"an increment that overflows")));
            }
            stepped = IntegerValue(Some(ty), ConvertIntegral(bits, KindOf(ty)));
        } else {
            return Ok(self.fail(
                loc,
                Message::new(c"an increment outside constant evaluation"),
            ));
        }
        self.write(place, &stepped, loc)
    }
    #[inline(never)]
    pub(in super::super) fn conditional_value(
        &mut self,
        e: Node<'a, ConditionalExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut selected = false;
        let condition = e.get().condition.get().must();
        if e.then_expr.is_null() {
            if !cpp_try!(self.operand(condition, out))
                || !cpp_try!(self.truth_of(out, &mut selected, condition.location))
            {
                return Ok(false);
            }
            if selected {
                let ty = e.get().base_.facts.get().must().r#type.get().must();
                if IsVoid(ty) {
                    *out = ConstValueDraft::zero();
                    out.set_type(Some(ty));
                }
                return Ok(true);
            }
        } else if !cpp_try!(self.truth(condition, &mut selected)) {
            return Ok(false);
        }
        let chosen = if selected {
            e.get().then_expr.get().must()
        } else {
            e.get().else_expr.get().must()
        };
        let evaluate =
            |this: &mut Self, out: &mut ConstValueDraft<'a>| -> Result<bool, AnalyzerFailure> {
                let ty = e.get().base_.facts.get().must().r#type.get().must();
                if IsVoid(ty) {
                    *out = ConstValueDraft::zero();
                    out.set_type(Some(ty));
                    return this.discard(Some(chosen));
                }
                Ok(cpp_try!(this.operand(chosen, out))
                    && cpp_try!(this.convert_scalar(out, ty, e.base_.location)))
            };
        if e.get().base_.facts.get().must().value() != 0 {
            let mut fold = FoldingScope::new(self, true);
            return evaluate(&mut fold, out);
        }
        evaluate(self, out)
    }
    #[inline(never)]
    pub(in super::super) fn cast(
        &mut self,
        e: Node<'a, Expr>,
        operand: Node<'a, Expr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let f = e.get().facts.get().must();
        let ty = f.r#type.get().must();
        let loc = e.location;
        if let Some(cast_expr) = e.downcast::<CastExpr>() {
            if f.flags() & kRuntimeTypeEvaluation != 0
                && (!self.c_static_initializer_ || !self.c_static_initializer_operands(e, false)?)
            {
                return Ok(self.fail(
                    loc,
                    Message::new(c"cast with an evaluated variably modified type name"),
                ));
            }
            let form = cast_expr.cast;
            if form == TokenKind::KW_REINTERPET_CAST || form == TokenKind::KW_DYNAMIC_CAST {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a reinterpret_cast or dynamic_cast in a constant expression"),
                ));
            }
        }
        if IsVoid(ty) {
            *out = ConstValueDraft::zero();
            out.set_type(Some(ty));
            return self.discard(Some(operand));
        }
        let written = WithoutParentheses(operand);
        let operand_facts = written.get().facts.get();
        if self.c_static_initializer_
            && IsPointer(ty)
            && IsIntegralOrUnscopedEnum(operand_facts.must().r#type.get().must())
            && !self
                .analyzer_
                .c_integer_constant_operands(operand, false, None)?
        {
            let facts = operand_facts.must();
            if let Some(nested) = written.downcast::<CastExpr>()
                && facts.flags() & kRuntimeTypeEvaluation == 0
            {
                let original = nested.get().operand.get().must();
                let source = original.get().facts.get().must().r#type.get().must();
                let pointer_bits = u32::from(self.analyzer_.types_.layout().pointer_bytes) * 8;
                let mut kind = IntegralKind::new(0, false, false, false);
                if IntegralKindOf(facts.r#type.get().must(), &mut kind)
                    && kind.bits == pointer_bits
                    && (IsPointer(source)
                        || matches!(source.kind, TypeKind::Array | TypeKind::Function))
                {
                    if !self.rvalue(original, out)? || out.kind != ValueKind::Pointer {
                        return Ok(false);
                    }
                    out.set_type(Some(ty.unqualified_type()));
                    return Ok(true);
                }
            }
            return Ok(self.fail(
                loc,
                Message::new(
                    c"an integer cast to a C address constant must be an integer constant expression",
                ),
            ));
        }
        let c = operand_facts.must().conversion.borrow();
        if ConversionFunction(c) {
            let view = c.map(Conversion::as_view);
            return Ok(cpp_try!(self.converted(operand, view, out))
                && cpp_try!(self.convert_scalar(out, ty, loc)));
        }
        let mut v = ConstValueDraft::zero();
        if !cpp_try!(self.rvalue(operand, &mut v)) {
            return Ok(false);
        }
        if self.c_static_initializer_ && v.kind == ValueKind::Pointer && IsPointer(ty) {
            *out = v;
            out.set_type(Some(ty.unqualified_type()));
            return Ok(true);
        }
        if v.kind == ValueKind::Pointer
            && let Some(v_ty) = v.r#type()
            && IsPointer(v_ty)
            && IsPointer(ty)
            && (v_ty.element_type().must().kind == TypeKind::Function)
                != (ty.unqualified_type().element_type().must().kind == TypeKind::Function)
        {
            return Ok(self.fail(
                loc,
                Message::new(
                    c"a function/object pointer reinterpretation in a constant expression",
                ),
            ));
        }
        if f.flags() & kBaseCast != 0 && v.kind == ValueKind::MemberPointer {
            if !cpp_try!(self.member_adjusted(&mut v, ty, true, loc)) {
                return Ok(false);
            }
            *out = v;
            return Ok(true);
        }
        if let Some(conversion) = c
            && (conversion.second == ValueConversion::NullPointer
                || conversion.second == ValueConversion::DerivedToBase
                || conversion.second == ValueConversion::MemberToDerived)
        {
            if !cpp_try!(self.apply_standard_ref(operand, Some(conversion), &mut v))
                || !cpp_try!(self.convert_scalar(&mut v, ty, loc))
            {
                return Ok(false);
            }
            *out = v;
            return Ok(true);
        }
        if f.flags() & (kDerivedCast | kBaseCast) != 0
            && v.kind == ValueKind::Pointer
            && IsPointer(ty)
        {
            if v.root != RootKind::Null {
                let mut p = PlaceOf(&v, v.r#type().and_then(Type::element_type));
                let target_elem = ty.unqualified_type().element_type().must();
                let to = target_elem.unqualified_type().class_entity().must();
                if if f.flags() & kDerivedCast != 0 {
                    !cpp_try!(self.adjust_to_derived(&mut p, to, target_elem, loc))
                } else {
                    !cpp_try!(self.adjust_to_base(&mut p, to, loc))
                } {
                    return Ok(false);
                }
                v = PointerTo(&p, Some(ty.unqualified_type()));
            }
            v.set_type(Some(ty.unqualified_type()));
            *out = v;
            return Ok(true);
        }
        if v.kind == ValueKind::Pointer
            && IsPointer(ty)
            && IsVoid(v.r#type().must().element_type().must())
            && !IsVoid(ty.unqualified_type().element_type().must())
            && ty.unqualified_type().element_type().must().kind != TypeKind::Function
        {
            if !self.allocator_cast(&v, ty.unqualified_type(), loc) {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a cast from void* in a constant expression"),
                ));
            }
            v.set_type(Some(ty.unqualified_type()));
            *out = v;
            return Ok(true);
        }
        if v.kind == ValueKind::Pointer
            && IsPointer(ty)
            && v.root != RootKind::Null
            && !IsVoid(ty.unqualified_type().element_type().must())
            && !ptr::eq(
                cpp_try!(
                    self.analyzer_
                        .conversions()
                        .without_cv(ty.unqualified_type().element_type().must(),)
                ),
                cpp_try!(
                    self.analyzer_
                        .conversions()
                        .without_cv(v.r#type().must().element_type().must(),)
                ),
            )
        {
            return Ok(self.fail(
                loc,
                Message::new(c"a pointer cast between unrelated types in a constant expression"),
            ));
        }
        if !cpp_try!(self.convert_scalar(&mut v, ty, loc)) {
            return Ok(false);
        }
        *out = v;
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn subscript(
        &mut self,
        e: Node<'a, SubscriptExpr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let f = e.get().base_.facts.get().must();
        let loc = e.base_.location;
        if f.flags() & kOperatorCall != 0 {
            return self.call_place(e.upcast(), out);
        }
        let base_expr = e.get().base.get().must();
        let index_expr = e.get().index.get().must();
        if WithoutParentheses(base_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == TypeKind::Vector
        {
            return self.vector_lane(e, Some(out), None);
        }
        let commuted = f.flags() & kCommuted != 0;
        let base = if commuted { index_expr } else { base_expr };
        let index = if commuted { base_expr } else { index_expr };
        if self.c_static_initializer_
            && !self
                .analyzer_
                .c_integer_constant_operands(index, false, None)?
        {
            return Ok(self.fail(
                index.location,
                Message::new(
                    c"a subscript in a C address constant must be an integer constant expression",
                ),
            ));
        }
        let mut pointer = ConstValueDraft::zero();
        let mut position = ConstValueDraft::zero();
        let array = WithoutParentheses(base);
        let af = array.get().facts.get().must();
        let af_type = af.r#type.get().must();
        if af.category() == ValueCategory::PRValue && af_type.kind == TypeKind::Array {
            let mut p = ConstPlace::zero();
            if !cpp_try!(self.temporary(array, &mut p)) {
                return Ok(false);
            }
            p.set_type(af_type.element_type());
            pointer = PointerTo(&p, Some(cpp_try!(Decayed(self.analyzer_.types_, af_type))));
        } else if !cpp_try!(self.rvalue(base, &mut pointer)) {
            return Ok(false);
        }
        if !cpp_try!(self.operand(index, &mut position)) {
            return Ok(false);
        }
        if pointer.kind != ValueKind::Pointer || position.kind != ValueKind::Integer {
            return Ok(self.fail(
                loc,
                Message::new(c"a subscript outside constant evaluation"),
            ));
        }
        // Retain the original signedness query and identical source casts.
        let steps = {
            let _ = KindOf(position.r#type().must()).is_signed;
            position.bits() as i64
        };
        if pointer.root == RootKind::Null {
            return Ok(self.fail(loc, Message::new(c"a subscript of a null pointer")));
        }
        if !cpp_try!(self.advance(&mut pointer, steps, loc)) {
            return Ok(false);
        }
        *out = PlaceOf(&pointer, f.r#type.get());
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn vector_lane(
        &mut self,
        e: Node<'a, SubscriptExpr>,
        place: Option<&mut ConstPlace<'a>>,
        value: Option<&mut ConstValueDraft<'a>>,
    ) -> Result<bool, AnalyzerFailure> {
        let loc = e.base_.location;
        let base = e.get().base.get().must();
        let vector = WithoutParentheses(base)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let mut p = ConstPlace::zero();
        let mut whole = ConstValueDraft::zero();
        let mut position = ConstValueDraft::zero();
        if !LaneVector(Some(vector)) {
            return Ok(self.fail(
                loc,
                Message::new(c"a lane of a vector of packed lanes in a constant expression"),
            ));
        }
        if if place.is_some() {
            !cpp_try!(self.glvalue(base, &mut p))
        } else {
            !cpp_try!(self.rvalue(base, &mut whole))
        } {
            return Ok(false);
        }
        if !cpp_try!(self.operand(e.get().index.get().must(), &mut position)) {
            return Ok(false);
        }
        let bound = vector.unqualified_type().bound;
        let negative = position.kind == ValueKind::Integer
            && KindOf(position.r#type().must()).is_signed
            && (position.bits() as i64) < 0;
        if position.kind != ValueKind::Integer || negative || position.bits() >= bound {
            return Ok(self.fail(loc, Message::new(c"a vector lane outside the vector")));
        }
        if let Some(place) = place {
            let elem_size =
                cpp_try!(self.size_of(vector.unqualified_type().element_type().must(), loc,));
            p.offset = p
                .offset
                .wrapping_add(position.bits().wrapping_mul(elem_size) as i64);
            p.set_type(e.get().base_.facts.get().must().r#type.get());
            *place = p;
            return Ok(true);
        }
        if whole.kind != ValueKind::Array || u64::from(whole.count()) != bound {
            return Ok(self.fail(
                loc,
                Message::new(c"a vector lane outside constant evaluation"),
            ));
        }
        *value.must() = self.element_draft(&whole, position.bits() as usize);
        Ok(true)
    }
    pub(in super::super) fn member_object(
        &mut self,
        e: Node<'a, MemberExpr>,
    ) -> Result<bool, AnalyzerFailure> {
        self.member_base(e, None)
    }
}
