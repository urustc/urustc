use super::*;
impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(in super::super) fn literal(
        &mut self,
        expr: Node<'a, LiteralExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let f = expr.get().base_.facts.get().must();
        if f.flags() & kUserLiteral != 0 {
            return self.call_value(expr.upcast(), out);
        }
        let ty = f.r#type.get().must().unqualified_type();
        if !expr.imaginary {
            return self.scalar_literal(expr, ty, out);
        }
        let element = ty.element_type().must();
        let mut imaginary = ConstValueDraft::zero();
        if !cpp_try!(self.scalar_literal(expr, element, &mut imaginary)) {
            return Ok(false);
        }
        let real = if imaginary.kind == ValueKind::Binary128 {
            Binary128Value(Some(element), 0, 0)
        } else if imaginary.kind == ValueKind::Floating {
            cpp_try!(FloatingValue(element, LongDouble::ZERO))
        } else {
            IntegerValue(Some(element), 0)
        };
        cpp_try!(self.complex_value(ty, &real, &imaginary, out));
        Ok(true)
    }
    pub(super) fn scalar_literal(
        &mut self,
        expr: Node<'a, LiteralExpr>,
        ty: &'a Type,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().base_.facts.get().must();
        if !IsFloating(ty) {
            *out = IntegerValue(Some(ty), facts.value());
            if expr.bit_int {
                out.set_high_bits(LiteralExpr::integer_high_bits(expr));
            }
            return Ok(true);
        }
        let mut scanned = [0u8; 16];
        let bytes = if expr.floating {
            expr.cast::<FloatingLiteralExpr>().get().bits_bytes()
        } else {
            let text = expr.spelling.bytes();
            let mut scratch = ByteString::new();
            if !cpp_try!(ScanFloatingValueForTarget(
                text,
                facts.value() as u32,
                ty.fundamental,
                &mut scratch,
                &mut scanned,
                ty.layout_flags.target(),
            )) && !expr.imaginary
            {
                return Ok(self.fail(
                    expr.base_.location,
                    Message::new(c"a floating literal outside constant evaluation"),
                ));
            }
            scanned
        };
        if Binary128Type(ty) {
            let low = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
            let high = u64::from_ne_bytes(bytes[8..].try_into().unwrap());
            *out = Binary128Value(Some(ty), low, high);
            return Ok(true);
        }
        if let Some(diagnostic) = UnsupportedFloatingConstant(ty) {
            return Ok(self.fail(expr.base_.location, Message::new(diagnostic)));
        }
        let repr = FloatingRepresentationForTarget(ty.fundamental, ty.layout_flags.target());
        let v = if repr == FundamentalType::Float {
            LongDouble::from_float(f32::from_ne_bytes(bytes[..4].try_into().unwrap()))
        } else if repr == FundamentalType::Double {
            LongDouble::from_double(f64::from_ne_bytes(bytes[..8].try_into().unwrap()))
        } else {
            cpp_try!(crate::compat::load_extended80(
                u64::from_ne_bytes(bytes[..8].try_into().unwrap()),
                u16::from_ne_bytes(bytes[8..10].try_into().unwrap()),
            ))
        };
        *out = cpp_try!(FloatingValue(ty, v));
        Ok(true)
    }
    pub(in super::super) fn operand(
        &mut self,
        e: Node<'a, Expr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let conv = Conversion::recorded_on(e).map(Conversion::as_view);
        self.converted(e, conv, out)
    }
    #[inline(never)]
    pub(in super::super) fn converted(
        &mut self,
        expr: Node<'a, Expr>,
        c: Option<ConversionView<'a>>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let Some(facts) = e.get().facts.get() else {
            return Ok(self.fail(
                e.location,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        if self.c_constexpr_initializer_
            && let Some(checked) = self.analyzer_.checked_c_static_value(e)
        {
            *out = checked.to_draft();
            return self.apply_standard(e, c, out);
        }
        if DraftConversionFunction(c) {
            let conversion = c.must();
            let mut r = ConstEvalResult::zero();
            let function = conversion.constructor.must();
            if !cpp_try!(self.conversion_call(e, facts, function, &mut r)) {
                return Ok(false);
            }
            let returned = function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            *out = r.value;
            if returned.is_reference() {
                let decays = conversion.after.is_some_and(|after| {
                    after.first == LvalueTransform::ArrayToPointer
                        || after.first == LvalueTransform::FunctionToPointer
                });
                if if decays {
                    !cpp_try!(self.decay_reference(
                        r.place,
                        returned.element_type().must(),
                        out,
                        e.location,
                    ))
                } else {
                    !cpp_try!(self.read(&r.place, out, e.location))
                } {
                    return Ok(false);
                }
            }
            return self.apply_standard_ref(e, conversion.after, out);
        }
        if c.is_some_and(|conversion| conversion.constructor.is_some()) {
            return Ok(self.fail(
                e.location,
                Message::new(c"a class object where a scalar is needed"),
            ));
        }
        Ok(cpp_try!(self.rvalue(e, out)) && cpp_try!(self.apply_standard(e, c, out)))
    }
    pub(in super::super) fn apply_standard(
        &mut self,
        e: Node<'a, Expr>,
        c: Option<ConversionView<'a>>,
        v: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(c) = c else {
            return Ok(true);
        };
        self.apply_standard_parts(e, c.form, c.second, c.result, v)
    }
    #[inline(always)]
    pub(super) fn apply_standard_ref(
        &mut self,
        e: Node<'a, Expr>,
        c: Option<&'a Conversion>,
        v: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(c) = c else {
            return Ok(true);
        };
        self.apply_standard_parts(e, c.form, c.second, c.result.borrow(), v)
    }
    pub(super) fn apply_standard_parts(
        &mut self,
        e: Node<'a, Expr>,
        form: ConversionForm,
        second: ValueConversion,
        result: Option<&'a Type>,
        v: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if form == ConversionForm::Reference {
            return Ok(true);
        }
        let Some(result) = result else {
            return Ok(true);
        };
        let result = result.unqualified_type();
        match second {
            ValueConversion::NullPointer => {
                if result.kind == TypeKind::MemberPointer {
                    *v = NullMemberPointer(Some(result));
                    return Ok(true);
                }
                *v = ConstValueDraft::zero();
                v.kind = ValueKind::Pointer;
                v.root = RootKind::Null;
                v.set_type(Some(result));
                Ok(true)
            }
            ValueConversion::DerivedToBase => {
                if v.kind == ValueKind::Pointer && IsPointer(result) {
                    if v.root != RootKind::Null {
                        let mut p = PlaceOf(v, v.r#type().and_then(Type::element_type));
                        let base = result
                            .element_type()
                            .must()
                            .unqualified_type()
                            .class_entity()
                            .must();
                        if !cpp_try!(self.adjust_to_base(&mut p, base, e.location)) {
                            return Ok(false);
                        }
                        *v = PointerTo(&p, Some(result));
                    }
                    v.set_type(Some(result));
                    return Ok(true);
                }
                self.convert_scalar(v, result, e.location)
            }
            ValueConversion::MemberToDerived => self.member_adjusted(v, result, false, e.location),
            _ => self.convert_scalar(v, result, e.location),
        }
    }
    pub(in super::super) fn truth(
        &mut self,
        e: Node<'a, Expr>,
        out: &mut bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut v = ConstValueDraft::zero();
        Ok(cpp_try!(self.operand(e, &mut v)) && cpp_try!(self.truth_of(&v, out, e.location)))
    }
    #[inline(never)]
    pub(in super::super) fn glvalue(
        &mut self,
        expr: Node<'a, Expr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let loc = e.location;
        let Some(f) = e.get().facts.get() else {
            return Ok(self.fail(
                loc,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        let Some(f_type) = f.r#type.get() else {
            return Ok(self.fail(
                loc,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        if !cpp_try!(self.step(loc)) {
            return Ok(false);
        }
        if f.flags() & kImmediateValue != 0 {
            let Some(value) = cpp_try!(self.immediate_result(e)) else {
                return Ok(false);
            };
            *out = PlaceOf(&value.to_draft(), Some(f_type));
            return Ok(true);
        }
        if e.kind == ExprKind::Binary
            && f.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                == kRewrittenComparison
        {
            return self.glvalue(f.replacement().must(), out);
        }
        if f.flags() & kUserConverted != 0 {
            let mut r = ConstEvalResult::zero();
            let function = f.entity.get_as::<FunctionEntity>().must();
            if !cpp_try!(self.conversion_call(e, f.original().must(), function, &mut r,)) {
                return Ok(false);
            }
            *out = r.place;
            return Ok(true);
        }
        if f.flags() & kOperatorCall != 0 && e.kind != ExprKind::Call {
            return self.call_place(e, out);
        }
        match e.kind {
            ExprKind::Selection => {
                return self.glvalue(e.cast::<SelectionExpr>().get().selected.node().must(), out);
            }
            ExprKind::Id => {
                if f.flags() & kImplicitThis != 0
                    && let Some(variable) = f
                        .entity
                        .handle()
                        .and_then(|entity| entity.downcast::<VariableEntity>())
                    && variable.member.get()
                {
                    let mut p = ConstPlace::zero();
                    return Ok(cpp_try!(self.this_place(&mut p, loc))
                        && cpp_try!(self.through_naming(
                            &mut p,
                            self.analyzer_.member_naming_class(e.as_ptr()),
                            loc,
                        ))
                        && cpp_try!(self.member_place(&p, variable, out, loc)));
                }
                if f.non_odr_value()
                    && let Some(variable) = f
                        .entity
                        .handle()
                        .and_then(|entity| entity.downcast::<VariableEntity>())
                {
                    // A non-odr-use can read the original constant without
                    // consulting the closure's capture storage.
                    if let Some(value) = cpp_try!(self.analyzer_.variable_value(variable.get())) {
                        if variable.get().base.r#type.get().must().is_reference() {
                            *out = PlaceOf(&value.to_draft(), Some(f_type));
                        } else {
                            *out = ConstPlace::zero();
                            out.root = RootKind::Variable;
                            out.set_entity(ConstEntityRef::Entity(variable.upcast()));
                            out.set_type(Some(f_type));
                        }
                        return Ok(true);
                    }
                }
                let Some(entity) = f.entity.handle() else {
                    return Ok(self.fail(loc, Message::new(c"a name outside constant evaluation")));
                };
                return self.entity_place(entity, f_type, out, loc);
            }
            ExprKind::Literal => {
                if f_type.kind == TypeKind::Array && f.flags() & kUserLiteral == 0 {
                    *out = ConstPlace::zero();
                    out.root = RootKind::Literal;
                    out.set_entity(ConstEntityRef::Expr(e));
                    out.set_type(Some(f_type));
                    return Ok(true);
                }
            }
            ExprKind::Unary => {
                let u = e.cast::<UnaryExpr>();
                if u.op == TokenKind::OP_INC || u.op == TokenKind::OP_DEC {
                    let mut old = ConstValueDraft::zero();
                    return self.increment(u, false, out, &mut old);
                }
                if u.op == TokenKind::OP_STAR {
                    let operand = u.get().operand.get().must();
                    if WithoutParentheses(operand)
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .kind
                        == TypeKind::Function
                    {
                        return self.glvalue(operand, out);
                    }
                    let mut v = ConstValueDraft::zero();
                    if !cpp_try!(self.operand(operand, &mut v)) {
                        return Ok(false);
                    }
                    if v.kind != ValueKind::Pointer || v.root == RootKind::Null {
                        return Ok(
                            self.fail(loc, Message::new(c"an indirection through a null pointer"))
                        );
                    }
                    *out = PlaceOf(&v, Some(f_type));
                    return Ok(true);
                }
            }
            ExprKind::Assign => {
                let b = e.cast::<BinaryExpr>();
                return if b.op == TokenKind::OP_ASS {
                    self.assignment(b, out)
                } else {
                    self.compound_assignment(b, out)
                };
            }
            ExprKind::Binary => {
                let b = e.cast::<BinaryExpr>();
                if b.op == TokenKind::OP_DOTSTAR || b.op == TokenKind::OP_ARROWSTAR {
                    let mut v = ConstValueDraft::zero();
                    let mut p = ConstPlace::zero();
                    if !cpp_try!(self.member_pointer_object(b, &mut v, &mut p)) {
                        return Ok(false);
                    }
                    let member = v
                        .address_entity()
                        .as_entity()
                        .must()
                        .cast::<VariableEntity>();
                    return self.member_place(&p, member, out, loc);
                }
                if b.op == TokenKind::OP_COMMA {
                    if self.c_constant_expression_ {
                        return Ok(self.fail(
                            loc,
                            Message::new(c"an evaluated comma operator in a C constant expression"),
                        ));
                    }
                    return Ok(cpp_try!(self.discard(b.get().left.get()))
                        && cpp_try!(self.glvalue(b.get().right.get().must(), out)));
                }
            }
            ExprKind::Subscript => return self.subscript(e.cast::<SubscriptExpr>(), out),
            ExprKind::Member => return self.member(e.cast::<MemberExpr>(), out),
            ExprKind::BuiltinTrait => {
                let t = e.cast::<BuiltinTraitExpr>();
                if t.r#trait == GnuTrait::RealPart || t.r#trait == GnuTrait::ImagPart {
                    return self.complex_part_place(t, out);
                }
            }
            ExprKind::Conditional => {
                let c = e.cast::<ConditionalExpr>();
                let mut selected = false;
                if !cpp_try!(self.truth(c.get().condition.get().must(), &mut selected)) {
                    return Ok(false);
                }
                let chosen = if selected {
                    c.get().then_expr.get().must()
                } else {
                    c.get().else_expr.get().must()
                };
                if f.value() != 0 {
                    let mut fold = FoldingScope::new(self, true);
                    return fold.glvalue(chosen, out);
                }
                return self.glvalue(chosen, out);
            }
            ExprKind::Call => {
                let c = e.cast::<CallExpr>();
                if c.get().callee.get().must().facts.is_null() && c.arguments.len() == 1 {
                    return self.reference_cast(
                        e,
                        c.get().arguments.as_slice()[0].get().must(),
                        out,
                    );
                }
                return self.call_place(e, out);
            }
            ExprKind::Cast => {
                return self.reference_cast(
                    e,
                    e.cast::<CastExpr>().get().operand.get().must(),
                    out,
                );
            }
            ExprKind::FunctionalCast => {
                let c = e.cast::<FunctionalCastExpr>();
                if (self.c_static_initializer_ && c.compound_static.get())
                    || c.compound_has(FunctionalCastExpr::Constexpr)
                {
                    *out = ConstPlace::zero();
                    out.root = RootKind::CompoundLiteral;
                    out.set_entity(ConstEntityRef::Expr(e));
                    out.set_type(Some(f_type));
                    return Ok(true);
                }
                if let Some(braced) = c.get().braced.get()
                    && f.flags() & kReferenceCast != 0
                {
                    return self.reference_cast(e, braced.upcast(), out);
                }
                if c.arguments.len() == 1 {
                    return self.reference_cast(
                        e,
                        c.get().arguments.as_slice()[0].get().must(),
                        out,
                    );
                }
            }
            ExprKind::TypeTrait => {
                if e.cast::<TypeTraitExpr>().keyword == TokenKind::KW_TYPEID
                    && f.flags() & kDynamicType == 0
                    && let Some(target) = f.target()
                {
                    *out = ConstPlace::zero();
                    out.root = RootKind::TypeInfo;
                    out.set_entity(ConstEntityRef::Type(
                        target.canonical_type().unqualified_type(),
                    ));
                    out.set_type(Some(f_type));
                    return Ok(true);
                }
            }
            _ => {}
        }
        if f.category() == ValueCategory::PRValue
            && f_type.unqualified_type().class_entity().is_some()
        {
            return self.temporary(e, out);
        }
        Ok(self.fail(loc, Message::new(c"a glvalue outside constant evaluation")))
    }
    pub(in super::super) fn object_place(
        &mut self,
        expr: Node<'a, Expr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        if let Some(f) = e.get().facts.get()
            && f.category() == ValueCategory::PRValue
            && f.flags() & kUserConverted == 0
        {
            return self.temporary(e, out);
        }
        self.glvalue(e, out)
    }
    #[inline(never)]
    pub(in super::super) fn entity_place(
        &mut self,
        entity: GraphRef<'a, Entity>,
        _ty: &'a Type,
        out: &mut ConstPlace<'a>,
        loc: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if self.local(entity, out) {
            return Ok(true);
        }
        match entity.kind() {
            EntityKind::Function => {
                let function = entity.cast::<FunctionEntity>();
                let entity = function
                    .get()
                    .denotes
                    .handle()
                    .map_or(entity, GraphRef::upcast);
                *out = ConstPlace::zero();
                out.root = RootKind::Function;
                out.set_entity(ConstEntityRef::Entity(entity));
                out.set_type(entity.get().r#type.get());
                Ok(true)
            }
            EntityKind::Parameter => {
                let ty = entity.get().r#type.get().must();
                let reference = ty.is_reference();
                *out = ConstPlace::zero();
                out.root = if reference {
                    RootKind::Unknown
                } else {
                    RootKind::Parameter
                };
                out.set_entity(ConstEntityRef::Entity(entity));
                out.set_type(if reference {
                    ty.element_type()
                } else {
                    Some(ty)
                });
                Ok(true)
            }
            EntityKind::Variable => {
                let variable = entity.cast::<VariableEntity>();
                let ty = entity.get().r#type.get().must();
                if variable.member.get() {
                    let home = MemberClassOf(&variable.get().base).must();
                    if !home.anonymous.get() || home.storage.is_null() {
                        return Ok(self.fail(
                            loc,
                            Message::new(c"a non-static data member named without an object"),
                        ));
                    }
                    let mut p = ConstPlace::zero();
                    let Some(storage) = home.storage.get().must().entity.handle() else {
                        return Ok(
                            self.fail(loc, Message::new(c"a name outside constant evaluation"))
                        );
                    };
                    return Ok(cpp_try!(self.entity_place(
                        storage,
                        home.base.r#type.get().must(),
                        &mut p,
                        loc,
                    )) && cpp_try!(self.member_place(&p, variable, out, loc)));
                }
                if let Some(predefined) = crate::entity_records_h::predefined_name_text(variable) {
                    let Some(text) = predefined.as_bytes() else {
                        return Ok(self.fail(
                            loc,
                            Message::new(c"a value-dependent predefined function name"),
                        ));
                    };
                    let literal = cpp_try!(
                        self.analyzer_
                            .text_literal(&cpp_try!(ByteString::from_bytes(text)))
                    );
                    let Some(literal) = literal else {
                        return Ok(self.fail(loc, Message::new(c"a predefined name's characters")));
                    };
                    *out = ConstPlace::zero();
                    out.root = RootKind::Literal;
                    out.set_entity(ConstEntityRef::Expr(literal.upcast()));
                    out.set_type(literal.get().base_.facts.get().must().r#type.get());
                    return Ok(true);
                }
                if let Some(alias) = BindingAlias(Some(entity)) {
                    let d = alias.get().decomposition.get();
                    let mut p = ConstPlace::zero();
                    let Some(d) = d.filter(|d| d.form() != DecompositionForm::Tuple) else {
                        return Ok(self.fail(
                            loc,
                            Message::new(c"a structured binding outside constant evaluation"),
                        ));
                    };
                    let Some(object) = d.object.handle() else {
                        return Ok(self.fail(
                            loc,
                            Message::new(c"a structured binding outside constant evaluation"),
                        ));
                    };
                    if !cpp_try!(self.entity_place(
                        object.upcast(),
                        object.get().base.r#type.get().must(),
                        &mut p,
                        loc,
                    )) {
                        return Ok(self.fail(
                            loc,
                            Message::new(c"a structured binding outside constant evaluation"),
                        ));
                    }
                    p.set_type(d.r#type.get());
                    if d.form() == DecompositionForm::Members {
                        let Some(member) = alias.get().member.handle() else {
                            return Ok(false);
                        };
                        return self.member_place(&p, member, out, loc);
                    }
                    let alias_ty = alias.get().base.base.r#type.get().must();
                    let mut v =
                        PointerTo(&p, Some(cpp_try!(self.analyzer_.types_.pointer(alias_ty))));
                    if !cpp_try!(self.advance(&mut v, i64::from(alias.index.get()), loc)) {
                        return Ok(false);
                    }
                    *out = PlaceOf(&v, Some(alias_ty));
                    return Ok(true);
                }
                if ty.is_reference() {
                    let bound = cpp_try!(self.analyzer_.variable_value(variable.get()));
                    let Some(bound) = bound.filter(|b| b.kind() == ValueKind::Pointer) else {
                        *out = ConstPlace::zero();
                        out.root = RootKind::Unknown;
                        out.set_entity(ConstEntityRef::Entity(variable.upcast()));
                        out.set_type(ty.element_type());
                        return Ok(true);
                    };
                    *out = PlaceOf(&bound.to_draft(), ty.element_type());
                    return Ok(true);
                }
                *out = ConstPlace::zero();
                out.root = RootKind::Variable;
                out.set_entity(ConstEntityRef::Entity(variable.upcast()));
                out.set_type(Some(ty));
                Ok(true)
            }
            _ => Ok(self.fail(loc, Message::new(c"a name that designates no object"))),
        }
    }
    #[inline(never)]
    pub(in super::super) fn this_place(
        &mut self,
        out: &mut ConstPlace<'a>,
        loc: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if self.frames_.len() == self.first_frame_ {
            let Some(ty) = self.analyzer_.body_this_type() else {
                return Ok(self.fail(loc, Message::new(c"`this` outside a member function")));
            };
            let elem = ty.element_type().must();
            if elem.unqualified_type().class_entity().is_none() {
                return Ok(self.fail(loc, Message::new(c"`this` outside a member function")));
            }
            *out = ConstPlace::zero();
            out.root = RootKind::Unknown;
            out.set_entity(ConstEntityRef::Entity(
                elem.unqualified_type().entity.handle().must(),
            ));
            out.set_type(Some(elem));
            return Ok(true);
        }
        let frame = self.frames_.last().unwrap();
        if !frame.has_this {
            return Ok(self.fail(
                loc,
                Message::new(c"`this` outside a constexpr member function call"),
            ));
        }
        *out = frame.self_place;
        let closure = frame.function.and_then(|function| {
            let owner = function.base.owner.get()?;
            if owner.kind != ScopeKind::Class {
                return None;
            }
            self.analyzer_
                .graph_
                .closure_facts_ref(owner.entity.ptr().cast())
        });
        if let Some(closure) = closure
            && let Some(this_member) = closure.this_member.handle()
        {
            let mut member = ConstPlace::zero();
            if !cpp_try!(self.member_place(out, this_member, &mut member, loc)) {
                return Ok(false);
            }
            let ty = this_member.get().base.r#type.get().must();
            if ty.unqualified_type().class_entity().is_some() {
                *out = member;
            } else {
                let mut pointer = ConstValueDraft::zero();
                if !cpp_try!(self.read(&member, &mut pointer, loc)) {
                    return Ok(false);
                }
                *out = PlaceOf(&pointer, ty.element_type());
            }
        }
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn local(
        &self,
        e: GraphRef<'a, Entity>,
        out: &mut ConstPlace<'a>,
    ) -> bool {
        let first = if self.frames_.len() == self.first_frame_ {
            self.first_local_
        } else {
            self.frames_.last().unwrap().first_local
        };
        let mut i = self.locals_.len();
        while i > first {
            i -= 1;
            let l = self.locals_.at(i);
            if l.entity
                .is_some_and(|ent| ptr::eq(ent.as_ptr(), e.as_ptr()))
            {
                *out = l.place;
                return true;
            }
        }
        false
    }
    #[inline(never)]
    pub(in super::super) fn discard(
        &mut self,
        expr: Option<Node<'a, Expr>>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(true);
        };
        let e = WithoutParentheses(expr);
        let loc = e.location;
        let Some(f) = e.get().facts.get() else {
            return Ok(self.fail(
                loc,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        let Some(f_type) = f.r#type.get() else {
            return Ok(self.fail(
                loc,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        if f.flags() & kImmediateValue != 0 {
            if cpp_try!(self.immediate_result(e)).is_none() {
                return Ok(false);
            }
            if self.cxx20_
                && f.category() == ValueCategory::PRValue
                && Analyzer::nontrivial_destruction(f_type)
            {
                let mut place = ConstPlace::zero();
                return self.temporary(e, &mut place);
            }
            return Ok(true);
        }
        if e.kind == ExprKind::Delete {
            return self.deallocate_value(e.cast::<DeleteExpr>());
        }
        if IsVoid(f_type) && f.flags() & kOperatorCall != 0 {
            let mut r = ConstEvalResult::zero();
            return self.operator_call(e, &mut r);
        }
        if IsVoid(f_type) && e.kind == ExprKind::Call {
            let mut r = ConstEvalResult::zero();
            return self.call(e.cast::<CallExpr>(), &mut r);
        }
        if IsVoid(f_type) && e.kind == ExprKind::Cast {
            return self.discard(e.cast::<CastExpr>().get().operand.get());
        }
        if IsVoid(f_type) && e.kind == ExprKind::FunctionalCast {
            let c = e.cast::<FunctionalCastExpr>();
            let args = if let Some(braced) = c.get().braced.get() {
                braced.get().elements.as_slice()
            } else {
                c.get().arguments.as_slice()
            };
            for arg in args {
                if !cpp_try!(self.discard(arg.get())) {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        if IsVoid(f_type) && e.kind == ExprKind::Conditional {
            let c = e.cast::<ConditionalExpr>();
            let mut selected = false;
            if !cpp_try!(self.truth(c.get().condition.get().must(), &mut selected)) {
                return Ok(false);
            }
            if selected && c.then_expr.is_null() {
                return Ok(true);
            }
            let chosen = if selected {
                c.get().then_expr.get()
            } else {
                c.get().else_expr.get()
            };
            if f.value() != 0 {
                let mut fold = FoldingScope::new(self, true);
                return fold.discard(chosen);
            }
            return self.discard(chosen);
        }
        if e.kind == ExprKind::Binary
            && e.cast::<BinaryExpr>().op == TokenKind::OP_COMMA
            && f.flags() & kOperatorCall == 0
        {
            if self.c_constant_expression_ {
                return Ok(self.fail(
                    loc,
                    Message::new(c"an evaluated comma operator in a C constant expression"),
                ));
            }
            let b = e.cast::<BinaryExpr>();
            return Ok(cpp_try!(self.discard(b.get().left.get()))
                && cpp_try!(self.discard(b.get().right.get())));
        }
        if IsVoid(f_type) {
            return Ok(self.fail(
                loc,
                Message::new(c"a void expression outside constant evaluation"),
            ));
        }
        if f.category() != ValueCategory::PRValue && f_type.kind != TypeKind::Function {
            let mut p = ConstPlace::zero();
            return self.glvalue(e, &mut p);
        }
        let mut v = ConstValueDraft::zero();
        self.rvalue(e, &mut v)
    }
    #[inline(never)]
    pub(in super::super) fn binary(
        &mut self,
        e: Node<'a, BinaryExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let loc = e.base_.location;
        let op = e.op;
        if e.get().base_.facts.get().must().flags() & kOperatorCall != 0 {
            return self.call_value(e.upcast(), out);
        }
        if op == TokenKind::OP_COMMA {
            if self.c_constant_expression_ {
                return Ok(self.fail(
                    loc,
                    Message::new(c"an evaluated comma operator in a C constant expression"),
                ));
            }
            return Ok(cpp_try!(self.discard(e.get().left.get()))
                && cpp_try!(self.rvalue(e.get().right.get().must(), out)));
        }
        if op == TokenKind::OP_LAND || op == TokenKind::OP_LOR {
            return self.logical(e, out);
        }
        if op == TokenKind::OP_DOTSTAR || op == TokenKind::OP_ARROWSTAR {
            return Ok(self.fail(
                loc,
                Message::new(c"a pointer to member in a constant expression"),
            ));
        }
        let mut spine = SmallList::<BinaryNode<'a>, 16>::new();
        let mut node = e;
        loop {
            cpp_try!(spine.push(BinaryNode(node)));
            let left = WithoutParentheses(node.get().left.get().must());
            if left.kind != ExprKind::Binary
                || !IsChainable(left.cast::<BinaryExpr>().op)
                || left.get().facts.get().must().flags() & (kOperatorCall | kRewrittenComparison)
                    != 0
            {
                break;
            }
            node = left.cast::<BinaryExpr>();
        }
        let mut value = ConstValueDraft::zero();
        let mut known = false;
        let mut i = spine.len();
        while i > 0 {
            i -= 1;
            let current = spine[i].0;
            let additive = current.op == TokenKind::OP_PLUS || current.op == TokenKind::OP_MINUS;
            let pointer = additive
                && (IsPointer(cpp_try!(Decayed(
                    self.analyzer_.types_,
                    WithoutParentheses(current.get().left.get().must())
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must(),
                ))) || IsPointer(cpp_try!(Decayed(
                    self.analyzer_.types_,
                    WithoutParentheses(current.get().right.get().must())
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must(),
                ))));
            let mut result = ConstValueDraft::zero();
            if pointer {
                if !cpp_try!(
                    self.pointer_arithmetic(current, known.then_some(&value), &mut result,)
                ) {
                    return Ok(false);
                }
            } else {
                if !known && !cpp_try!(self.rvalue(current.get().left.get().must(), &mut value)) {
                    return Ok(false);
                }
                if if IsComparison(current.op) {
                    !cpp_try!(self.comparison(current, &value, &mut result))
                } else {
                    !cpp_try!(self.arithmetic(current, &value, &mut result))
                } {
                    return Ok(false);
                }
            }
            value = result;
            known = true;
        }
        *out = value;
        Ok(true)
    }
}
