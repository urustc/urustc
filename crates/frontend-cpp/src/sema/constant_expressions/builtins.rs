use super::*;
pub(super) fn StdcBitValue(op: StdcBitOp, mut value: WideBits, width: u32) -> WideBits {
    let mask = WideBits::MAX >> (128 - width);
    value &= mask;
    let inverted = mask ^ value;
    WideBits::from(match op {
        StdcBitOp::BitCeil => {
            return if value <= 1 {
                1
            } else {
                (2 << (width - 1 - LeadingZeros(value - 1, width))) & mask
            };
        }
        StdcBitOp::BitFloor => {
            return if value == 0 {
                0
            } else {
                1 << (width - 1 - LeadingZeros(value, width))
            };
        }
        StdcBitOp::BitWidth => width - LeadingZeros(value, width),
        StdcBitOp::CountOnes => CountOnes(value),
        StdcBitOp::CountZeros => width - CountOnes(value),
        StdcBitOp::FirstLeadingOne => {
            if value == 0 {
                0
            } else {
                1 + LeadingZeros(value, width)
            }
        }
        StdcBitOp::FirstLeadingZero => {
            if inverted == 0 {
                0
            } else {
                1 + LeadingZeros(inverted, width)
            }
        }
        StdcBitOp::FirstTrailingOne => {
            if value == 0 {
                0
            } else {
                1 + TrailingZeros(value, width)
            }
        }
        StdcBitOp::FirstTrailingZero => {
            if inverted == 0 {
                0
            } else {
                1 + TrailingZeros(inverted, width)
            }
        }
        StdcBitOp::HasSingleBit => u32::from(value != 0 && value & (value - 1) == 0),
        StdcBitOp::LeadingOnes => LeadingZeros(inverted, width),
        StdcBitOp::LeadingZeros => LeadingZeros(value, width),
        StdcBitOp::TrailingOnes => TrailingZeros(inverted, width),
        StdcBitOp::TrailingZeros => TrailingZeros(value, width),
        _ => 0,
    })
}
pub(super) fn ExactOf(v: &ConstValueDraft<'_>, k: IntegralKind) -> ExactInteger {
    let bits = if k.bits > 64 {
        WideOf(v)
    } else if k.is_signed {
        v.bits() as i64 as i128 as u128
    } else {
        u128::from(v.bits())
    };
    let negative = k.is_signed && (bits >> 127) != 0;
    ExactInteger {
        negative,
        low: if negative {
            0u128.wrapping_sub(bits)
        } else {
            bits
        },
        high: 0,
    }
}
pub(super) fn MagnitudeLess(a: &ExactInteger, b: &ExactInteger) -> bool {
    if a.high != b.high {
        a.high < b.high
    } else {
        a.low < b.low
    }
}
pub(super) fn ExactSum(a: &ExactInteger, b: &ExactInteger) -> ExactInteger {
    if a.negative == b.negative {
        let low = a.low.wrapping_add(b.low);
        return ExactInteger {
            negative: a.negative,
            low,
            high: a
                .high
                .wrapping_add(b.high)
                .wrapping_add(u128::from(low < a.low)),
        };
    }
    let swap = MagnitudeLess(a, b);
    let larger = if swap { b } else { a };
    let smaller = if swap { a } else { b };
    ExactInteger {
        negative: larger.negative,
        low: larger.low.wrapping_sub(smaller.low),
        high: larger
            .high
            .wrapping_sub(smaller.high)
            .wrapping_sub(u128::from(larger.low < smaller.low)),
    }
}
pub(super) fn ExactProduct(a: &ExactInteger, b: &ExactInteger) -> ExactInteger {
    let x = [a.low as u64, (a.low >> 64) as u64];
    let y = [b.low as u64, (b.low >> 64) as u64];
    let mut limbs = [0u64; 4];
    for i in 0..2 {
        let mut carry = 0;
        for j in 0..2 {
            let t = u128::from(x[i])
                .wrapping_mul(u128::from(y[j]))
                .wrapping_add(u128::from(limbs[i + j]))
                .wrapping_add(carry);
            limbs[i + j] = t as u64;
            carry = t >> 64;
        }
        limbs[i + 2] = carry as u64;
    }
    ExactInteger {
        negative: a.negative != b.negative,
        low: (u128::from(limbs[1]) << 64) | u128::from(limbs[0]),
        high: (u128::from(limbs[3]) << 64) | u128::from(limbs[2]),
    }
}
impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(in super::super) fn elementwise_minmax(
        &mut self,
        e: Node<'a, CallExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let args = e.get().arguments.as_slice();
        let mut a = ConstValueDraft::zero();
        let mut b = ConstValueDraft::zero();
        if !cpp_try!(self.operand(args[0].get().must(), &mut a))
            || !cpp_try!(self.operand(args[1].get().must(), &mut b))
            || a.kind != ValueKind::Integer
            || b.kind != ValueKind::Integer
        {
            return Ok(false);
        }
        let f = e.get().base_.facts.get().must();
        let ty = f.r#type.get().must().unqualified_type();
        let max = (f.value() >> 8 & 1) != 0;
        let cmp = if max {
            TokenKind::OP_GT
        } else {
            TokenKind::OP_LT
        };
        let signed = KindOf(ty).is_signed;
        let first = if IsWideIntegral(ty) {
            WideCompare(cmp, signed, WideInteger(&a), WideInteger(&b))
        } else {
            IntegralCompare(cmp, signed, a.bits(), b.bits())
        };
        *out = if first { a } else { b };
        out.set_type(Some(ty));
        Ok(true)
    }
    pub(in super::super) fn intrinsic_value(
        &mut self,
        e: Node<'a, CallExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let f = e.get().base_.facts.get().must();
        let f_type = f.r#type.get().must();
        let types = self.analyzer_.types_;
        let which = Intrinsic((f.value() & 0xff) as u8);
        let loc = e.base_.location;
        let args = e.get().arguments.as_slice();
        if Binary128Type(f_type)
            && (which == Intrinsic::Nan
                || which == Intrinsic::NanSignaling
                || which == Intrinsic::Inf)
        {
            let payload = if which == Intrinsic::Inf {
                0
            } else {
                cpp_try!(BuiltinNanPayload(args[0].get().must()))
            };
            let value = if which == Intrinsic::Inf {
                binary128::infinity()
            } else if which == Intrinsic::Nan {
                binary128::quiet_nan(payload)
            } else {
                binary128::signaling_nan(payload)
            };
            *out = Binary128Value(Some(f_type), value.low, value.high);
            return Ok(true);
        }
        if which == Intrinsic::NanSignaling {
            let fundamental = f_type.unqualified_type().fundamental;
            let repr = FloatingRepresentationForTarget(fundamental, f_type.layout_flags.target());
            if repr != FundamentalType::Float
                && repr != FundamentalType::Double
                && repr != FundamentalType::LongDouble
            {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a signaling NaN of a binary16 or binary128 type"),
                ));
            }
            *out = cpp_try!(FloatingValue(
                f_type,
                cpp_try!(BuiltinSignalingNan(repr, args[0].get().must())),
            ));
            return Ok(true);
        }
        if which == Intrinsic::ElementwiseMinMax {
            return self.elementwise_minmax(e, out);
        }
        if which == Intrinsic::MakeComplex {
            return self.part_list(args, f_type, out, loc);
        }
        if which == Intrinsic::ClassifyType && args.len() == 1 {
            // In GNU C++ the unary operand must be constant-evaluable.
            let mut value = ConstValueDraft::zero();
            if !cpp_try!(self.operand(args[0].get().must(), &mut value)) {
                return Ok(false);
            }
            *out = IntegerValue(Some(f_type), (f.value() >> 8) as i32 as u64);
            return Ok(true);
        }
        if which == Intrinsic::Nan || which == Intrinsic::Inf {
            *out = cpp_try!(FloatingValue(
                f_type,
                if which == Intrinsic::Nan {
                    cpp_try!(BuiltinNan(
                        FloatingRepresentationForTarget(
                            f_type.unqualified_type().fundamental,
                            f_type.layout_flags.target(),
                        ),
                        args[0].get().must(),
                    ))
                } else {
                    LongDouble::from_words(1 << 63, 0x7fff)
                },
            ));
            return Ok(true);
        }
        if which == Intrinsic::Launder {
            return self.operand(args[0].get().must(), out);
        }
        if which == Intrinsic::AddressOf {
            let mut p = ConstPlace::zero();
            if !cpp_try!(self.glvalue(args[0].get().must(), &mut p)) {
                return Ok(false);
            }
            if p.bit_field().is_some() {
                return Ok(self.fail(loc, Message::new(c"the address of a bit-field")));
            }
            *out = PointerTo(&p, Some(f_type.unqualified_type()));
            return Ok(true);
        }
        if which == Intrinsic::IsConstantEvaluated {
            *out = IntegerValue(types.fundamental_ref(FundamentalType::Bool), 1);
            return Ok(true);
        }
        if (which >= Intrinsic::BitReverse && which <= Intrinsic::FindFirstSet)
            || (which >= Intrinsic::GenericCountLeadingZeros && which <= Intrinsic::StdcBit)
        {
            return self.bit_builtin(e, out);
        }
        if which >= Intrinsic::AddOverflow && which <= Intrinsic::MulOverflow {
            return self.overflow_builtin(e, out);
        }
        if which >= Intrinsic::SourceFile && which <= Intrinsic::SourceLocationRecord {
            return self.source_location(e, out);
        }
        if which >= Intrinsic::IsGreater && which <= Intrinsic::IsUnordered {
            let mut x = ConstValueDraft::zero();
            let mut y = ConstValueDraft::zero();
            if !cpp_try!(self.operand(args[0].get().must(), &mut x))
                || !cpp_try!(self.operand(args[1].get().must(), &mut y))
            {
                return Ok(false);
            }
            if x.kind == ValueKind::Binary128 || y.kind == ValueKind::Binary128 {
                let common = if x.kind == ValueKind::Binary128 {
                    x.r#type().must()
                } else {
                    y.r#type().must()
                };
                if !cpp_try!(self.convert_scalar(&mut x, common, loc))
                    || !cpp_try!(self.convert_scalar(&mut y, common, loc))
                {
                    return Ok(false);
                }
                let order = binary128::compare(
                    binary128::Bits {
                        low: x.bits(),
                        high: x.high_bits(),
                    },
                    binary128::Bits {
                        low: y.bits(),
                        high: y.high_bits(),
                    },
                );
                let result = match which {
                    Intrinsic::IsGreater => order == 1,
                    Intrinsic::IsGreaterEqual => order == 0 || order == 1,
                    Intrinsic::IsLess => order == -1,
                    Intrinsic::IsLessEqual => order == -1 || order == 0,
                    Intrinsic::IsLessGreater => order == -1 || order == 1,
                    _ => order == 2,
                };
                *out = IntegerValue(
                    types.fundamental_ref(FundamentalType::Int),
                    u64::from(result),
                );
                return Ok(true);
            }
            if x.kind != ValueKind::Floating || y.kind != ValueKind::Floating {
                return Ok(false);
            }
            let a = x.floating().value;
            let b = y.floating().value;
            let unordered = a.compare(a).is_none() || b.compare(b).is_none();
            let result = match which {
                Intrinsic::IsGreater => !unordered && a.compare(b) == Some(Ordering::Greater),
                Intrinsic::IsGreaterEqual => {
                    !unordered && a.compare(b).is_some_and(|v| v != Ordering::Less)
                }
                Intrinsic::IsLess => !unordered && a.compare(b) == Some(Ordering::Less),
                Intrinsic::IsLessEqual => {
                    !unordered && a.compare(b).is_some_and(|v| v != Ordering::Greater)
                }
                Intrinsic::IsLessGreater => !unordered && a.compare(b) != Some(Ordering::Equal),
                _ => unordered,
            };
            *out = IntegerValue(
                types.fundamental_ref(FundamentalType::Int),
                u64::from(result),
            );
            return Ok(true);
        }
        if which > Intrinsic::IsSignaling {
            return Ok(self.fail(
                loc,
                Message::new(c"an intrinsic without constant-evaluation semantics"),
            ));
        }
        let mut x = ConstValueDraft::zero();
        if which == Intrinsic::NanSignaling
            || !cpp_try!(self.operand(args[args.len().wrapping_sub(1)].get().must(), &mut x,))
            || (x.kind != ValueKind::Floating && x.kind != ValueKind::Binary128)
        {
            return Ok(false);
        }
        let encoded = x.kind == ValueKind::Binary128;
        let quad = binary128::Bits {
            low: if encoded { x.bits() } else { 0 },
            high: if encoded { x.high_bits() } else { 0 },
        };
        let v = if encoded {
            LongDouble::from_words(0, 0)
        } else {
            x.floating().value
        };
        let x_ty = x.r#type().must();
        let repr = FloatingRepresentationForTarget(x_ty.fundamental, x_ty.layout_flags.target());
        let least = LongDouble::from_unsigned(1).ldexp(
            if repr == FundamentalType::Float || repr == FundamentalType::BFloat16 {
                -126
            } else if repr == FundamentalType::Double {
                -1022
            } else if repr == FundamentalType::Float16 {
                -14
            } else {
                -16382
            },
        );
        let nan = if encoded {
            binary128::nan(quad)
        } else {
            v.compare(v).is_none()
        };
        let inf = if encoded {
            !binary128::finite(quad) && !nan
        } else {
            v.is_infinite()
        };
        let normal = if encoded {
            binary128::normal(quad)
        } else {
            !nan && !inf
                && (v.compare(least).is_some_and(|c| c != Ordering::Less)
                    || v.compare(least.negated())
                        .is_some_and(|c| c != Ordering::Greater))
        };
        let sign = if encoded {
            binary128::negative(quad)
        } else {
            v.is_sign_negative()
        };
        let is_zero = if encoded {
            binary128::zero(quad)
        } else {
            v.compare(LongDouble::from_words(0, 0)) == Some(Ordering::Equal)
        };
        let result = match which {
            Intrinsic::SignBit => u64::from(sign),
            Intrinsic::IsNan => u64::from(nan),
            Intrinsic::IsInf => u64::from(inf),
            Intrinsic::IsSignaling => u64::from(cpp_try!(ConstantFloatingSignaling(&x))),
            Intrinsic::IsInfSign => {
                if !inf {
                    0
                } else if sign {
                    ConvertIntegral(
                        !0,
                        KindOf(types.fundamental_ref(FundamentalType::Int).must()),
                    )
                } else {
                    1
                }
            }
            Intrinsic::IsFinite => u64::from(!nan && !inf),
            Intrinsic::IsNormal => u64::from(normal),
            Intrinsic::FpClassify => {
                let cat = if nan {
                    0
                } else if inf {
                    1
                } else if normal {
                    2
                } else if !is_zero {
                    3
                } else {
                    4
                };
                let mut code = ConstValueDraft::zero();
                if !cpp_try!(self.operand(args[cat].get().must(), &mut code))
                    || code.kind != ValueKind::Integer
                {
                    return Ok(false);
                }
                code.bits()
            }
            _ => return Ok(false),
        };
        *out = IntegerValue(types.fundamental_ref(FundamentalType::Int), result);
        Ok(true)
    }
    pub(in super::super) fn bit_builtin(
        &mut self,
        e: Node<'a, CallExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = e.get().base_.facts.get().must();
        let packed = facts.value();
        let mut which = Intrinsic(packed as u8);
        let mut x = ConstValueDraft::zero();
        let args = e.get().arguments.as_slice();
        let loc = e.base_.location;
        if !cpp_try!(self.operand(args[0].get().must(), &mut x)) || x.kind != ValueKind::Integer {
            return Ok(false);
        }
        if which == Intrinsic::StdcBit {
            let result = StdcBitValue(
                StdcBitOp((packed >> 8) as u8),
                WideOf(&x),
                (packed >> 16) as u32,
            );
            *out = WideValue(facts.r#type.get().must().unqualified_type(), result);
            return Ok(true);
        }
        let width = KindOf(x.r#type().must()).bits;
        let int_ty = self.analyzer_.types_.fundamental_ref(FundamentalType::Int);
        if width > 64 {
            let wide = WideOf(&x);
            let result = if wide == 0 && which != Intrinsic::GenericPopCount {
                let mut zero = ConstValueDraft::zero();
                if args.len() != 2 {
                    return Ok(self.fail(
                        loc,
                        Message::new(c"__builtin_clzg or __builtin_ctzg of zero"),
                    ));
                }
                if !cpp_try!(self.operand(args[1].get().must(), &mut zero))
                    || zero.kind != ValueKind::Integer
                {
                    return Ok(false);
                }
                zero.bits()
            } else if which == Intrinsic::GenericPopCount {
                u64::from(CountOnes(wide))
            } else if which == Intrinsic::GenericCountLeadingZeros {
                u64::from(LeadingZeros(wide, width))
            } else {
                u64::from(TrailingZeros(wide, width))
            };
            *out = IntegerValue(int_ty, result);
            return Ok(true);
        }
        let v = if width >= 64 {
            x.bits()
        } else {
            x.bits() & ((1u64 << width) - 1)
        };
        let mut result = 0;
        if which >= Intrinsic::GenericCountLeadingZeros {
            which = Intrinsic(
                which
                    .0
                    .wrapping_sub(Intrinsic::GenericCountLeadingZeros.0)
                    .wrapping_add(Intrinsic::CountLeadingZeros.0),
            );
            if v == 0 && which != Intrinsic::PopCount && args.len() == 2 {
                let mut zero = ConstValueDraft::zero();
                if !cpp_try!(self.operand(args[1].get().must(), &mut zero))
                    || zero.kind != ValueKind::Integer
                {
                    return Ok(false);
                }
                *out = IntegerValue(int_ty, zero.bits());
                return Ok(true);
            }
        }
        if which == Intrinsic::BitReverse {
            for i in 0..width {
                result |= ((v >> i) & 1) << (width - 1 - i);
            }
            *out = IntegerValue(Some(facts.r#type.get().must().unqualified_type()), result);
            return Ok(true);
        }
        if which == Intrinsic::ByteSwap {
            let mut i = 0;
            while i < width {
                result |= ((v >> i) & 0xff) << (width - 8 - i);
                i += 8;
            }
            *out = IntegerValue(Some(facts.r#type.get().must().unqualified_type()), result);
            return Ok(true);
        }
        if which == Intrinsic::FindFirstSet && v == 0 {
            *out = IntegerValue(int_ty, 0);
            return Ok(true);
        }
        if which != Intrinsic::PopCount && v == 0 {
            return Ok(self.fail(loc, Message::new(c"__builtin_clz or __builtin_ctz of zero")));
        }
        if which == Intrinsic::PopCount {
            for i in 0..width {
                result += (v >> i) & 1;
            }
        } else if which == Intrinsic::CountLeadingZeros {
            while (v >> (u64::from(width) - 1 - result)) & 1 == 0 {
                result += 1;
            }
        } else {
            while (v >> result) & 1 == 0 {
                result += 1;
            }
            if which == Intrinsic::FindFirstSet {
                result += 1;
            }
        }
        *out = IntegerValue(int_ty, result);
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn overflow_builtin(
        &mut self,
        e: Node<'a, CallExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let packed = e.get().base_.facts.get().must().value();
        let which = Intrinsic(packed as u8);
        let args = e.get().arguments.as_slice();
        let loc = e.base_.location;
        let mut a = ConstValueDraft::zero();
        let mut b = ConstValueDraft::zero();
        let mut p = ConstValueDraft::zero();
        let predicate = packed & kOverflowPredicate != 0;
        if !cpp_try!(self.operand(args[0].get().must(), &mut a))
            || !cpp_try!(self.operand(args[1].get().must(), &mut b))
        {
            return Ok(false);
        }
        let argument = args[2].get().must();
        let mut ty = argument
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        if predicate {
            if !cpp_try!(self.discard(Some(argument))) {
                return Ok(false);
            }
        } else {
            if !cpp_try!(self.operand(argument, &mut p)) {
                return Ok(false);
            }
            if p.kind != ValueKind::Pointer || p.root == RootKind::Null {
                return Ok(self.fail(
                    loc,
                    Message::new(c"an overflow builtin's result through a null pointer"),
                ));
            }
            ty = p.r#type().must().unqualified_type().element_type().must();
        }
        if a.kind != ValueKind::Integer || b.kind != ValueKind::Integer {
            return Ok(false);
        }
        let mut lk = IntegralKind::new(0, false, false, false);
        let mut rk = lk;
        let mut k = lk;
        if !IntegralKindOf(a.r#type().must(), &mut lk)
            || !IntegralKindOf(b.r#type().must(), &mut rk)
            || !IntegralKindOf(ty, &mut k)
        {
            return Ok(false);
        }
        let width = packed >> kOverflowResultWidthShift;
        if width != 0 && width < u64::from(k.bits) {
            k.bits = width as u32;
        }
        let x = ExactOf(&a, lk);
        let mut y = ExactOf(&b, rk);
        if which == Intrinsic::SubOverflow {
            y.negative = !y.negative;
        }
        let exact = if which == Intrinsic::MulOverflow {
            ExactProduct(&x, &y)
        } else {
            ExactSum(&x, &y)
        };
        let bits = k.bits - u32::from(k.is_signed);
        let limit = if bits >= 128 { 0 } else { 1u128 << bits };
        let zero = exact.low == 0 && exact.high == 0;
        let fits = exact.high == 0
            && (!exact.negative || k.is_signed || zero)
            && (limit == 0
                || exact.low < limit
                || (exact.negative && k.is_signed && exact.low == limit));
        if !predicate {
            let wrapped = if exact.negative {
                0u128.wrapping_sub(exact.low)
            } else {
                exact.low
            };
            let stored = if k.bits > 64 {
                WideValue(ty, wrapped)
            } else {
                IntegerValue(Some(ty), ConvertIntegral(wrapped as u64, k))
            };
            if !cpp_try!(self.write(&PlaceOf(&p, Some(ty)), &stored, loc)) {
                return Ok(false);
            }
        }
        *out = IntegerValue(
            self.analyzer_.types_.fundamental_ref(FundamentalType::Bool),
            u64::from(!fits),
        );
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn source_location(
        &mut self,
        e: Node<'a, CallExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        self.source_site_uses_ = self.source_site_uses_.wrapping_add(1);
        let f = e.get().base_.facts.get().must();
        let f_type = f.r#type.get().must();
        let which = Intrinsic((f.value() & 0xff) as u8);
        let loc = if self.source_site_ != u32::MAX {
            self.source_site_
        } else {
            e.base_.location
        };
        if which == Intrinsic::SourceLine || which == Intrinsic::SourceColumn {
            *out = IntegerValue(
                Some(f_type),
                if which == Intrinsic::SourceLine {
                    cpp_try!(Analyzer::source_line(self.analyzer_, loc))
                } else {
                    0
                },
            );
            return Ok(true);
        }
        let function = self.source_function();
        if which == Intrinsic::SourceLocationRecord {
            *out = cpp_try!(self.analyzer_.source_location_value(f_type, loc, function));
            return Ok(true);
        }
        let text = if which == Intrinsic::SourceFile {
            cpp_try!(Analyzer::source_file(self.analyzer_, loc))
        } else if let Some(function) = function {
            cpp_try!(PredefinedFunctionName(function))
        } else {
            ByteString::new()
        };
        let Some(literal) = cpp_try!(self.analyzer_.text_literal(&text)) else {
            return Ok(self.fail(
                e.base_.location,
                Message::new(c"a source location builtin's string"),
            ));
        };
        let mut p = ConstPlace::zero();
        p.root = RootKind::Literal;
        p.set_entity(ConstEntityRef::Expr(literal.upcast()));
        p.set_type(
            literal
                .get()
                .base_
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .element_type(),
        );
        *out = PointerTo(&p, Some(f_type));
        Ok(true)
    }
}
