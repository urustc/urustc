//! Translation of dev/src/sema/constant_complex.cpp.
//! Preserve frozen control flow, shared interpreter state and storage lifetimes.
#![forbid(unsafe_code)]

use crate::analyzer_h::{AnalyzerFailure, Message};
use crate::ast_expressions_h::{BuiltinTraitExpr, Expr, ExprKind, ParenExpr};
use crate::compat::long_double::LongDouble;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, OptChild};
use crate::compat::rewind_pool::TaggedPoolAddr;
use crate::compat::{BadAlloc, cpp_try, vector};
use crate::constant_floating_h::{Binary128Comparison, Binary128Operation};
use crate::constant_interpreter_h::ConstantInterpreter;
use crate::constant_values_h::{
    Binary128Type, Binary128Value, ConstPlace, ConstValueDraft, FloatingValue, IntegerValue,
    LaneVector, NullMemberPointer, RootKind, ValueKind, WideOf, WideValue, kArrayPrefix,
    kArrayTailZero, kSharedElements, kValueZeroed,
};
use crate::conversions_h::{IsComplex, IsFloating};
use crate::entity_records_h::{DataMember, EntityKind};
use crate::fundamental_type_h::FundamentalType;
use crate::gnu_builtins_h::GnuTrait;
use crate::integral_arithmetic_h::{
    ConvertIntegral, IntegralKind, IntegralKindOf, IntegralOperation, IsWideIntegral,
};
use crate::semantic_types_h::{Type, TypeKind, kVolatile};
use crate::small_list_h::SmallList;
use crate::token_kind_h::TokenKind;
use std::cmp::Ordering;

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn complex_value(
        &mut self,
        r#type: &'a Type,
        real: &ConstValueDraft<'a>,
        imaginary: &ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let parts = cpp_try!(self.arena_.alloc_slice_fill(2, ConstValueDraft::zero()));
        let mut re = *real;
        let mut im = *imaginary;
        re.flags = 0;
        im.flags = 0;
        self.pool_set(parts, re);
        self.pool_set(parts.offset(1), im);
        *out = ConstValueDraft::zero();
        out.kind = ValueKind::Array;
        out.set_type(Some(r#type.unqualified_type()));
        out.set_pool_elements(parts, 2);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn vector_value(
        &mut self,
        r#type: &'a Type,
        lanes: &[ConstValueDraft<'a>],
        fill: Option<&ConstValueDraft<'a>>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let bound = r#type.unqualified_type().bound as u32;
        let held = cpp_try!(
            self.arena_
                .alloc_slice_fill(bound as usize, ConstValueDraft::zero())
        );
        self.pool_with_slice_mut(held, bound as usize, |slots| {
            for (i, slot) in slots.iter_mut().enumerate() {
                *slot = if i < lanes.len() {
                    lanes[i]
                } else {
                    *fill.must()
                };
            }
        });
        *out = ConstValueDraft::zero();
        out.kind = ValueKind::Array;
        out.set_type(Some(r#type.unqualified_type()));
        out.set_pool_elements(held, bound);
        Ok(())
    }

    pub(super) fn zero_draft(
        &mut self,
        value: &mut ConstValueDraft<'a>,
    ) -> Result<(), AnalyzerFailure> {
        if value.flags & kSharedElements != 0 || value.kind == ValueKind::CArrayInitializer {
            let ty = value.r#type().must();
            *value = cpp_try!(self.prefix_value(ty, 0, true));
            return Ok(());
        }
        if value.kind == ValueKind::Array {
            if value.flags & kArrayPrefix != 0 {
                value.flags |= kArrayTailZero;
            }
            let (elems, count) = value.pool_elements().unwrap_or((TaggedPoolAddr::NULL, 0));
            for i in 0..count {
                cpp_try!(self.zero_into(elems.offset(i)));
            }
            return Ok(());
        }
        if value.kind == ValueKind::Class {
            let cls = value
                .r#type()
                .and_then(|ty| ty.unqualified_type().class_entity());
            let (elems, count) = value.pool_elements().unwrap_or((TaggedPoolAddr::NULL, 0));
            if let Some(cls) = cls
                && cls.key.get() == TokenKind::KW_UNION
            {
                if let Some(member) = Self::first_zero_member_record(cls) {
                    value.set_extra(member.ordinal.get().wrapping_add(1));
                    cpp_try!(self.zero_into(
                        elems.offset(cls.base_count.get().wrapping_add(member.ordinal.get()))
                    ));
                }
                return Ok(());
            }
            for i in 0..count {
                cpp_try!(self.zero_into(elems.offset(i)));
            }
            return Ok(());
        }
        let Some(ty) = value.r#type() else {
            return Ok(());
        };
        if ty.is_reference() {
            return Ok(());
        }
        if IsComplex(ty) {
            let mut zero = ConstValueDraft::zero();
            zero.set_type(Some(
                ty.unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
            ));
            cpp_try!(self.zero_draft(&mut zero));
            cpp_try!(self.complex_value(ty, &zero, &zero, value));
        } else if LaneVector(Some(ty)) {
            let mut zero = ConstValueDraft::zero();
            zero.set_type(Some(
                ty.unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
            ));
            cpp_try!(self.zero_draft(&mut zero));
            cpp_try!(self.vector_value(ty, &[], Some(&zero), value));
        } else if IsFloating(ty) {
            *value = cpp_try!(FloatingValue(ty, LongDouble::from_words(0, 0)));
        } else if ty.kind == TypeKind::MemberPointer {
            *value = NullMemberPointer(Some(ty));
        } else if ty.kind == TypeKind::Pointer
            || (ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT)
        {
            *value = ConstValueDraft::zero();
            value.kind = ValueKind::Pointer;
            value.root = RootKind::Null;
            value.set_type(Some(ty));
        } else {
            *value = IntegerValue(Some(ty), 0);
        }
        value.flags = kValueZeroed;
        Ok(())
    }
}

fn LaneIs(lane: &Type, which: FundamentalType) -> bool {
    lane.kind == TypeKind::Fundamental && lane.fundamental == which
}

fn IsComplexValue(value: &ConstValueDraft<'_>) -> bool {
    value.kind == ValueKind::Array && value.count() == 2 && value.r#type().is_some_and(IsComplex)
}

fn SignedPart(part: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(part, &mut kind) && kind.is_signed
}

fn SignalingNan(value: LongDouble) -> Result<bool, BadAlloc> {
    #[cfg(target_os = "wasi")]
    let significand = {
        let mut bytes = [0; 16];
        cpp_try!(crate::extended_float_h::StoreExtended80(
            value.bits(),
            &mut bytes,
        ));
        u64::from_le_bytes(bytes[..8].try_into().unwrap())
    };
    #[cfg(not(target_os = "wasi"))]
    let (significand, _) = value.words();
    Ok(value.compare(value).is_none() && (significand >> 62 & 1) == 0)
}

fn ScalarBytes(
    value: &ConstValueDraft<'_>,
    r#type: &Type,
    size: u64,
    bytes: &mut [u8],
) -> Result<bool, BadAlloc> {
    let mut high = 0u64;
    if value.kind == ValueKind::Floating && cpp_try!(SignalingNan(value.floating().value)) {
        return Ok(false);
    }
    let low = if value.kind == ValueKind::Integer || value.kind == ValueKind::Binary128 {
        high = value.high_bits();
        value.bits()
    } else if value.kind == ValueKind::Floating
        && size == 4
        && LaneIs(r#type, FundamentalType::Float)
    {
        u64::from(value.floating().value.to_float().to_bits())
    } else if value.kind == ValueKind::Floating
        && size == 8
        && LaneIs(r#type, FundamentalType::Double)
    {
        value.floating().value.to_double().to_bits()
    } else {
        return Ok(false);
    };
    for b in 0..size {
        bytes[b as usize] = (if b < 8 {
            low >> (8 * b)
        } else {
            high >> (8 * (b - 8))
        }) as u8;
    }
    Ok(true)
}

fn BytesScalar<'a>(
    bytes: &[u8],
    r#type: &'a Type,
    size: u64,
    out: &mut ConstValueDraft<'a>,
) -> Result<bool, BadAlloc> {
    let mut low = 0u64;
    let mut high = 0u64;
    for b in 0..size {
        if b < 8 {
            low |= u64::from(bytes[b as usize]) << (8 * b);
        } else {
            high |= u64::from(bytes[b as usize]) << (8 * (b - 8));
        }
    }
    if Binary128Type(r#type) && size == 16 {
        *out = Binary128Value(Some(r#type), low, high);
        return Ok(true);
    }
    let mut kind = IntegralKind::new(0, false, false, false);
    if IntegralKindOf(r#type, &mut kind) {
        *out = if size > 8 {
            WideValue(r#type, (u128::from(high) << 64) | u128::from(low))
        } else {
            IntegerValue(Some(r#type), ConvertIntegral(low, kind))
        };
        return Ok(true);
    }
    if size == 4 && LaneIs(r#type, FundamentalType::Float) {
        let word = low as u32;
        let f = f32::from_bits(word);
        *out = cpp_try!(FloatingValue(r#type, LongDouble::from_float(f)));
        return Ok(!f.is_nan() || word & 0x00400000 != 0);
    }
    if size == 8 && LaneIs(r#type, FundamentalType::Double) {
        let d = f64::from_bits(low);
        *out = cpp_try!(FloatingValue(r#type, LongDouble::from_double(d)));
        return Ok(!d.is_nan() || low & 0x0008000000000000 != 0);
    }
    Ok(false)
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn vector_reinterpretation(
        &mut self,
        value: &mut ConstValueDraft<'a>,
        to: &'a Type,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let from = value.r#type().must().unqualified_type();
        let to = to.unqualified_type();
        let size = cpp_try!(self.size_of(from, location));
        if size != cpp_try!(self.size_of(to, location)) || size == 0 || size > 256 {
            return Ok(self.fail(
                location,
                Message::new(c"a vector reinterpretation outside constant evaluation"),
            ));
        }
        let mut bytes = [0u8; 256];
        if LaneVector(Some(from)) && value.kind == ValueKind::Array {
            let lane = from.element_type().must().unqualified_type();
            let lane_size = cpp_try!(self.size_of(lane, location));
            if lane_size == 0 || u64::from(value.count()).wrapping_mul(lane_size) != size {
                return Ok(self.fail(
                    location,
                    Message::new(c"a vector reinterpretation outside constant evaluation"),
                ));
            }
            for i in 0..value.count() {
                let elem = self.element_draft(value, i as usize);
                if !cpp_try!(ScalarBytes(
                    &elem,
                    lane,
                    lane_size,
                    &mut bytes[(u64::from(i) * lane_size) as usize..],
                )) {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a vector reinterpretation outside constant evaluation"),
                    ));
                }
            }
        } else if from.kind == TypeKind::Vector
            || size > 16
            || !cpp_try!(ScalarBytes(value, from, size, &mut bytes))
        {
            return Ok(self.fail(
                location,
                Message::new(c"a vector reinterpretation outside constant evaluation"),
            ));
        }
        if !LaneVector(Some(to)) {
            if to.kind == TypeKind::Vector
                || size > 16
                || !cpp_try!(BytesScalar(&bytes, to, size, value))
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"a vector reinterpretation outside constant evaluation"),
                ));
            }
            return Ok(true);
        }
        let lane = to.element_type().must().unqualified_type();
        let lane_size = cpp_try!(self.size_of(lane, location));
        let lanes = to.bound as u32;
        if lane_size == 0 || u64::from(lanes).wrapping_mul(lane_size) != size {
            return Ok(self.fail(
                location,
                Message::new(c"a vector reinterpretation outside constant evaluation"),
            ));
        }
        let mut values = SmallList::<ConstValueDraft<'a>, 16>::new();
        for i in 0..lanes {
            let mut lane_value = ConstValueDraft::zero();
            if !cpp_try!(BytesScalar(
                &bytes[(u64::from(i) * lane_size) as usize..],
                lane,
                lane_size,
                &mut lane_value,
            )) {
                return Ok(self.fail(
                    location,
                    Message::new(
                        c"a vector reinterpretation making a lane outside constant evaluation",
                    ),
                ));
            }
            cpp_try!(values.push(lane_value));
        }
        cpp_try!(self.vector_value(to, values.as_slice(), values.as_slice().first(), value));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn complex_convert(
        &mut self,
        value: &mut ConstValueDraft<'a>,
        to: &'a Type,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !IsComplex(to) {
            if !IsComplexValue(value) {
                return Ok(self.fail(location, Message::new(c"a malformed complex constant")));
            }
            *value = self.element_draft(value, 0);
            return self.convert_scalar(value, to, location);
        }
        let part = to.unqualified_type().element_type().must();
        let mut real = *value;
        let mut imaginary = ConstValueDraft::zero();
        if IsComplexValue(value) {
            real = self.element_draft(value, 0);
            imaginary = self.element_draft(value, 1);
        } else {
            imaginary.set_type(Some(part.unqualified_type()));
            cpp_try!(self.zero_draft(&mut imaginary));
            imaginary.flags = 0;
        }
        if !cpp_try!(self.convert_scalar(&mut real, part, location))
            || !cpp_try!(self.convert_scalar(&mut imaginary, part, location))
        {
            return Ok(false);
        }
        cpp_try!(self.complex_value(to, &real, &imaginary, value));
        Ok(true)
    }

    pub(super) fn complex_truth(
        &mut self,
        value: &ConstValueDraft<'a>,
        out: &mut bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut real = false;
        let mut imaginary = false;
        let re = self.element_draft(value, 0);
        let im = self.element_draft(value, 1);
        if !cpp_try!(self.truth_of(&re, &mut real, location))
            || !cpp_try!(self.truth_of(&im, &mut imaginary, location))
        {
            return Ok(false);
        }
        *out = real || imaginary;
        Ok(true)
    }

    pub(super) fn part_operation(
        &mut self,
        op: TokenKind,
        part: &'a Type,
        mut a: ConstValueDraft<'a>,
        mut b: ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.convert_scalar(&mut a, part, location))
            || !cpp_try!(self.convert_scalar(&mut b, part, location))
        {
            return Ok(false);
        }
        if IsFloating(part) {
            if a.kind == ValueKind::Binary128 {
                return Ok(cpp_try!(Binary128Operation(
                    op,
                    Some(part.unqualified_type()),
                    &a,
                    &b,
                    out,
                )) || self.fail(
                    location,
                    Message::new(c"a binary128 complex component outside its range"),
                ));
            }
            let mut result = LongDouble::from_words(0, 0);
            if !cpp_try!(self.floating_operation(
                op,
                part,
                a.floating().value,
                b.floating().value,
                &mut result,
                location,
            )) {
                return Ok(false);
            }
            *out = cpp_try!(FloatingValue(part.unqualified_type(), result));
            return Ok(true);
        }
        let mut kind = IntegralKind::new(0, false, false, false);
        if a.kind != ValueKind::Integer
            || b.kind != ValueKind::Integer
            || IsWideIntegral(part)
            || !IntegralKindOf(part, &mut kind)
        {
            return Ok(self.fail(
                location,
                Message::new(c"a complex part outside constant evaluation"),
            ));
        }
        *out = IntegerValue(Some(part.unqualified_type()), 0);
        let mut bits = 0u64;
        let ok = IntegralOperation(op, kind, a.bits(), b.bits(), &mut bits);
        out.set_bits(bits);
        Ok(ok
            || self.fail(
                location,
                Message::new(c"an arithmetic operation with an undefined result"),
            ))
    }

    pub(super) fn part_negation(
        &mut self,
        part: &'a Type,
        mut value: ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.convert_scalar(&mut value, part, location)) {
            return Ok(false);
        }
        if value.kind == ValueKind::Binary128 {
            *out = value;
            out.set_high_bits(out.high_bits() ^ (1u64 << 63));
            return Ok(true);
        }
        if value.kind == ValueKind::Floating {
            *out = cpp_try!(FloatingValue(
                part.unqualified_type(),
                value.floating().value.negated()
            ));
            return Ok(true);
        }
        let zero = IntegerValue(Some(part.unqualified_type()), 0);
        self.part_operation(TokenKind::OP_MINUS, part, zero, value, out, location)
    }

    #[inline(never)]
    pub(super) fn complex_operation(
        &mut self,
        op: TokenKind,
        r#type: &'a Type,
        left: &ConstValueDraft<'a>,
        right: &ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let part = r#type.unqualified_type().element_type().must();
        let left_complex = IsComplexValue(left);
        let right_complex = IsComplexValue(right);
        let a = if left_complex {
            self.element_draft(left, 0)
        } else {
            *left
        };
        let c = if right_complex {
            self.element_draft(right, 0)
        } else {
            *right
        };
        let mut b = if left_complex {
            self.element_draft(left, 1)
        } else {
            ConstValueDraft::zero()
        };
        let d = if right_complex {
            self.element_draft(right, 1)
        } else {
            ConstValueDraft::zero()
        };
        let mut real = ConstValueDraft::zero();
        let mut imaginary = ConstValueDraft::zero();
        match op {
            TokenKind::OP_PLUS | TokenKind::OP_MINUS => {
                if !cpp_try!(self.part_operation(op, part, a, c, &mut real, location)) {
                    return Ok(false);
                }
                imaginary = if right_complex { d } else { b };
                if right_complex && left_complex {
                    if !cpp_try!(self.part_operation(op, part, b, d, &mut imaginary, location)) {
                        return Ok(false);
                    }
                } else if right_complex
                    && op == TokenKind::OP_MINUS
                    && !cpp_try!(self.part_negation(part, d, &mut imaginary, location))
                {
                    return Ok(false);
                }
            }
            TokenKind::OP_STAR => {
                if left_complex && right_complex {
                    let mut ac = ConstValueDraft::zero();
                    let mut bd = ConstValueDraft::zero();
                    let mut ad = ConstValueDraft::zero();
                    let mut bc = ConstValueDraft::zero();
                    if !cpp_try!(self.part_operation(op, part, a, c, &mut ac, location))
                        || !cpp_try!(self.part_operation(op, part, b, d, &mut bd, location))
                        || !cpp_try!(self.part_operation(op, part, a, d, &mut ad, location))
                        || !cpp_try!(self.part_operation(op, part, b, c, &mut bc, location))
                        || !cpp_try!(self.part_operation(
                            TokenKind::OP_MINUS,
                            part,
                            ac,
                            bd,
                            &mut real,
                            location,
                        ))
                        || !cpp_try!(self.part_operation(
                            TokenKind::OP_PLUS,
                            part,
                            ad,
                            bc,
                            &mut imaginary,
                            location,
                        ))
                    {
                        return Ok(false);
                    }
                } else if !cpp_try!(self.part_operation(op, part, a, c, &mut real, location))
                    || !cpp_try!(self.part_operation(
                        op,
                        part,
                        if left_complex { b } else { a },
                        if left_complex { c } else { d },
                        &mut imaginary,
                        location,
                    ))
                {
                    return Ok(false);
                }
            }
            _ => {
                if !right_complex {
                    if !cpp_try!(self.part_operation(op, part, a, c, &mut real, location))
                        || !cpp_try!(self.part_operation(op, part, b, c, &mut imaginary, location))
                    {
                        return Ok(false);
                    }
                } else {
                    if IsFloating(part) {
                        return Ok(self.fail(
                            location,
                            Message::new(
                                c"a quotient of complex values outside constant evaluation",
                            ),
                        ));
                    }
                    if !left_complex {
                        b = IntegerValue(Some(part.unqualified_type()), 0);
                    }
                    let mut cc = c;
                    let mut dd = d;
                    if !cpp_try!(self.convert_scalar(&mut cc, part, location))
                        || !cpp_try!(self.convert_scalar(&mut dd, part, location))
                    {
                        return Ok(false);
                    }
                    let is_signed = SignedPart(part);
                    let magnitude_c = if is_signed && (cc.bits() as i64) < 0 {
                        0u64.wrapping_sub(cc.bits())
                    } else {
                        cc.bits()
                    };
                    let magnitude_d = if is_signed && (dd.bits() as i64) < 0 {
                        0u64.wrapping_sub(dd.bits())
                    } else {
                        dd.bits()
                    };
                    let by_d = magnitude_c < magnitude_d;
                    let small = if by_d { cc } else { dd };
                    let large = if by_d { dd } else { cc };
                    let mut ratio = ConstValueDraft::zero();
                    let mut scaled = ConstValueDraft::zero();
                    let mut divisor = ConstValueDraft::zero();
                    let mut t = ConstValueDraft::zero();
                    let mut u = ConstValueDraft::zero();
                    let mut real_sum = ConstValueDraft::zero();
                    let mut imaginary_sum = ConstValueDraft::zero();
                    if !cpp_try!(self.part_operation(
                        TokenKind::OP_DIV,
                        part,
                        small,
                        large,
                        &mut ratio,
                        location,
                    )) || !cpp_try!(self.part_operation(
                        TokenKind::OP_STAR,
                        part,
                        small,
                        ratio,
                        &mut scaled,
                        location,
                    )) || !cpp_try!(self.part_operation(
                        TokenKind::OP_PLUS,
                        part,
                        scaled,
                        large,
                        &mut divisor,
                        location,
                    )) || !cpp_try!(self.part_operation(
                        TokenKind::OP_STAR,
                        part,
                        if by_d { a } else { b },
                        ratio,
                        &mut t,
                        location,
                    )) || !cpp_try!(self.part_operation(
                        TokenKind::OP_PLUS,
                        part,
                        t,
                        if by_d { b } else { a },
                        &mut real_sum,
                        location,
                    )) || !cpp_try!(self.part_operation(
                        TokenKind::OP_STAR,
                        part,
                        if by_d { b } else { a },
                        ratio,
                        &mut u,
                        location,
                    )) || !(if by_d {
                        cpp_try!(self.part_operation(
                            TokenKind::OP_MINUS,
                            part,
                            u,
                            a,
                            &mut imaginary_sum,
                            location,
                        ))
                    } else {
                        cpp_try!(self.part_operation(
                            TokenKind::OP_MINUS,
                            part,
                            b,
                            u,
                            &mut imaginary_sum,
                            location,
                        ))
                    }) || !cpp_try!(self.part_operation(
                        TokenKind::OP_DIV,
                        part,
                        real_sum,
                        divisor,
                        &mut real,
                        location,
                    )) || !cpp_try!(self.part_operation(
                        TokenKind::OP_DIV,
                        part,
                        imaginary_sum,
                        divisor,
                        &mut imaginary,
                        location,
                    )) {
                        return Ok(false);
                    }
                }
            }
        }
        cpp_try!(self.complex_value(r#type, &real, &imaginary, out));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn complex_equal(
        &mut self,
        equal: bool,
        left: &ConstValueDraft<'a>,
        right: &ConstValueDraft<'a>,
        out: &mut bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !IsComplexValue(left) || !IsComplexValue(right) {
            return Ok(self.fail(
                location,
                Message::new(c"a complex comparison outside constant evaluation"),
            ));
        }
        let mut same = true;
        for i in 0..2 {
            let a = self.element_draft(left, i);
            let b = self.element_draft(right, i);
            if a.kind == ValueKind::Binary128 && b.kind == ValueKind::Binary128 {
                same = same && Binary128Comparison(TokenKind::OP_EQ, &a, &b);
            } else if a.kind == ValueKind::Floating && b.kind == ValueKind::Floating {
                same =
                    same && a.floating().value.compare(b.floating().value) == Some(Ordering::Equal);
            } else if a.kind == ValueKind::Integer && b.kind == ValueKind::Integer {
                same = same && a.bits() == b.bits() && a.high_bits() == b.high_bits();
            } else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a complex comparison outside constant evaluation"),
                ));
            }
        }
        *out = equal == same;
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn complex_unary(
        &mut self,
        op: TokenKind,
        r#type: &'a Type,
        value: &ConstValueDraft<'a>,
        out: &mut ConstValueDraft<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let part = r#type.unqualified_type().element_type().must();
        if !IsComplexValue(value) {
            return Ok(self.fail(
                location,
                Message::new(c"a complex operand outside constant evaluation"),
            ));
        }
        let mut real = self.element_draft(value, 0);
        let old_imag = self.element_draft(value, 1);
        let mut imaginary = ConstValueDraft::zero();
        if (op == TokenKind::OP_MINUS
            && !cpp_try!(self.part_negation(part, real, &mut real, location)))
            || !cpp_try!(self.part_negation(part, old_imag, &mut imaginary, location))
        {
            return Ok(false);
        }
        cpp_try!(self.complex_value(r#type, &real, &imaginary, out));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn complex_step(
        &mut self,
        r#type: &'a Type,
        old: &ConstValueDraft<'a>,
        decrement: bool,
        out: &mut ConstValueDraft<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let part = r#type.unqualified_type().element_type().must();
        if !IsComplexValue(old) {
            return Ok(self.fail(
                location,
                Message::new(c"a complex operand outside constant evaluation"),
            ));
        }
        let one = IntegerValue(
            self.analyzer_.types_.fundamental_ref(FundamentalType::Int),
            1,
        );
        let old_real = self.element_draft(old, 0);
        let old_imag = self.element_draft(old, 1);
        let mut real = ConstValueDraft::zero();
        if !cpp_try!(self.part_operation(
            if decrement {
                TokenKind::OP_MINUS
            } else {
                TokenKind::OP_PLUS
            },
            part,
            old_real,
            one,
            &mut real,
            location,
        )) {
            return Ok(false);
        }
        cpp_try!(self.complex_value(r#type, &real, &old_imag, out));
        Ok(true)
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(super) fn bit_field_representation(
        &mut self,
        field: &'a DataMember,
        value: &mut ConstValueDraft<'a>,
        bytes: &mut [u8],
        known: &mut [u8],
        encode: bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let capacity = bytes.len() as u64;
        let field_type = field.variable.get().must().r#type.get().must();
        let mut kind = IntegralKind::new(0, false, false, false);
        if !IntegralKindOf(field_type, &mut kind) || (encode && value.kind != ValueKind::Integer) {
            return Ok(self.fail(
                location,
                Message::new(c"a bit cast of an indeterminate bit-field"),
            ));
        }
        let width = if field.width.get() < u64::from(kind.bits) {
            field.width.get()
        } else {
            u64::from(kind.bits)
        };
        let mut bits = if encode { WideOf(value) } else { 0 };
        for k in 0..width {
            let bit = field.offset.get().wrapping_add(k);
            let byte = bit / 8;
            let mask = (1u32 << (bit % 8)) as u8;
            if byte >= capacity {
                return Ok(self.fail(
                    location,
                    Message::new(c"a bit cast beyond the object's representation"),
                ));
            }
            let idx = byte as usize;
            if encode {
                bytes[idx] = (bytes[idx] & !mask) | if (bits >> k) & 1 != 0 { mask } else { 0 };
                known[idx] |= mask;
            } else {
                if known[idx] & mask == 0 {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a bit cast reads indeterminate padding bits"),
                    ));
                }
                if bytes[idx] & mask != 0 {
                    bits |= 1u128 << k;
                }
            }
        }
        if !encode {
            if kind.is_signed && width != 0 && width < 128 && (bits >> (width - 1)) & 1 != 0 {
                bits |= !((1u128 << width) - 1);
            }
            let bare = field_type.unqualified_type();
            *value = if kind.bits > 64 {
                WideValue(bare, bits)
            } else {
                IntegerValue(Some(bare), ConvertIntegral(bits as u64, kind))
            };
        }
        Ok(true)
    }

    pub(super) fn object_representation(
        &mut self,
        r#type: &'a Type,
        value: &mut ConstValueDraft<'a>,
        (bytes, known): (&mut [u8], &mut [u8]),
        encode: bool,
        location: u32,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let capacity = bytes.len() as u64;
        if !cpp_try!(self.step(location)) || self.subobjects_too_deep(depth) {
            return Ok(self.fail(
                location,
                Message::new(c"a bit cast exceeds constant evaluation limits"),
            ));
        }
        if r#type.cv & kVolatile != 0
            || r#type.kind == TypeKind::LValueReference
            || r#type.kind == TypeKind::RValueReference
        {
            return Ok(self.fail(
                location,
                Message::new(c"a bit cast of a volatile or reference subobject"),
            ));
        }
        let r#type = r#type.unqualified_type();
        if r#type.kind == TypeKind::Array {
            let elem_ty = r#type.element_type().must();
            let stride = cpp_try!(self.size_of(elem_ty, location));
            if value.kind != ValueKind::Array || stride == 0 || r#type.bound > capacity / stride {
                return Ok(self.fail(
                    location,
                    Message::new(c"an array outside the bit cast's representation"),
                ));
            }
            let count = u64::from(value.count());
            if count > r#type.bound
                || (count < r#type.bound
                    && (!encode
                        || value.flags & kArrayPrefix == 0
                        || value.flags & kArrayTailZero == 0))
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"an array outside the bit cast's representation"),
                ));
            }
            let mut zero = ConstValueDraft::zero();
            if count < r#type.bound {
                zero = cpp_try!(self.prefix_skeleton(elem_ty, depth.wrapping_add(1)));
                cpp_try!(self.zero_draft(&mut zero));
            }
            for i in 0..r#type.bound {
                let offset = i.wrapping_mul(stride) as usize;
                if encode {
                    let mut element = if i < u64::from(value.count()) {
                        self.element_draft(value, i as usize)
                    } else {
                        zero
                    };
                    if !cpp_try!(self.object_representation(
                        elem_ty,
                        &mut element,
                        (&mut bytes[offset..], &mut known[offset..]),
                        true,
                        location,
                        depth.wrapping_add(1),
                    )) {
                        return Ok(false);
                    }
                } else {
                    let (elems, _) = value.pool_elements().must();
                    let slot = elems.offset(i as u32);
                    let mut element = self.pool_get(slot);
                    let ok = cpp_try!(self.object_representation(
                        elem_ty,
                        &mut element,
                        (&mut bytes[offset..], &mut known[offset..]),
                        false,
                        location,
                        depth.wrapping_add(1),
                    ));
                    self.pool_set(slot, element);
                    if !ok {
                        return Ok(false);
                    }
                }
            }
            return Ok(true);
        }
        if let Some(cls) = r#type.class_entity() {
            if cls.key.get() == TokenKind::KW_UNION
                || value.kind != ValueKind::Class
                || value.count() != cls.base_count.get().wrapping_add(cls.member_count.get())
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"a bit cast of a union or invalid class representation"),
                ));
            }
            let mut index = 0u32;
            let mut next_base = cls.bases.get();
            while let Some(base) = next_base {
                let offset = base.offset.get();
                if base.is_virtual.get() || offset > capacity {
                    return Ok(false);
                }
                let base_ty = base.entity().r#type.get().must();
                let offset = offset as usize;
                if encode {
                    let mut element = self.element_draft(value, index as usize);
                    if !cpp_try!(self.object_representation(
                        base_ty,
                        &mut element,
                        (&mut bytes[offset..], &mut known[offset..]),
                        true,
                        location,
                        depth.wrapping_add(1),
                    )) {
                        return Ok(false);
                    }
                } else {
                    let (elems, _) = value.pool_elements().must();
                    let slot = elems.offset(index);
                    let mut element = self.pool_get(slot);
                    let ok = cpp_try!(self.object_representation(
                        base_ty,
                        &mut element,
                        (&mut bytes[offset..], &mut known[offset..]),
                        false,
                        location,
                        depth.wrapping_add(1),
                    ));
                    self.pool_set(slot, element);
                    if !ok {
                        return Ok(false);
                    }
                }
                next_base = base.next.get();
                index = index.wrapping_add(1);
            }
            let mut next_member = cls.members.get();
            while let Some(member) = next_member {
                let variable = member.variable.get().must();
                if variable.kind() != EntityKind::Variable
                    || (member.bit_field.get() && variable.name.is_null())
                {
                    next_member = member.next.get();
                    continue;
                }
                let member_ty = variable.r#type.get().must();
                if member_ty.cv & kVolatile != 0 {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a bit cast of a volatile subobject"),
                    ));
                }
                let elem_index = index.wrapping_add(member.ordinal.get());
                if member.bit_field.get() {
                    if encode {
                        let mut element = self.element_draft(value, elem_index as usize);
                        if !cpp_try!(self.bit_field_representation(
                            member,
                            &mut element,
                            bytes,
                            known,
                            true,
                            location,
                        )) {
                            return Ok(false);
                        }
                    } else {
                        let (elems, _) = value.pool_elements().must();
                        let slot = elems.offset(elem_index);
                        let mut element = self.pool_get(slot);
                        let ok = cpp_try!(self.bit_field_representation(
                            member,
                            &mut element,
                            bytes,
                            known,
                            false,
                            location,
                        ));
                        self.pool_set(slot, element);
                        if !ok {
                            return Ok(false);
                        }
                    }
                    next_member = member.next.get();
                    continue;
                }
                let offset = member.offset.get() / 8;
                if offset > capacity {
                    return Ok(false);
                }
                let offset = offset as usize;
                if encode {
                    let mut element = self.element_draft(value, elem_index as usize);
                    if !cpp_try!(self.object_representation(
                        member_ty,
                        &mut element,
                        (&mut bytes[offset..], &mut known[offset..]),
                        true,
                        location,
                        depth.wrapping_add(1),
                    )) {
                        return Ok(false);
                    }
                } else {
                    let (elems, _) = value.pool_elements().must();
                    let slot = elems.offset(elem_index);
                    let mut element = self.pool_get(slot);
                    let ok = cpp_try!(self.object_representation(
                        member_ty,
                        &mut element,
                        (&mut bytes[offset..], &mut known[offset..]),
                        false,
                        location,
                        depth.wrapping_add(1),
                    ));
                    self.pool_set(slot, element);
                    if !ok {
                        return Ok(false);
                    }
                }
                next_member = member.next.get();
            }
            return Ok(true);
        }
        self.scalar_object_representation(r#type, value, (bytes, known), capacity, encode, location)
    }

    fn scalar_object_representation(
        &mut self,
        r#type: &'a Type,
        value: &mut ConstValueDraft<'a>,
        (bytes, known): (&mut [u8], &mut [u8]),
        capacity: u64,
        encode: bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let size = cpp_try!(self.size_of(r#type, location));
        if size == 0 || size > capacity || size > 16 {
            return Ok(self.fail(
                location,
                Message::new(c"a bit cast outside supported scalar representations"),
            ));
        }
        let byte_count = size as usize;
        if encode {
            if !cpp_try!(ScalarBytes(value, r#type, size, &mut bytes[..byte_count])) {
                return Ok(self.fail(
                    location,
                    Message::new(c"a bit cast outside supported scalar representations"),
                ));
            }
            known[..byte_count].fill(255);
            return Ok(true);
        }
        if known[..byte_count].iter().any(|&b| b != 255) {
            return Ok(self.fail(
                location,
                Message::new(c"a bit cast reads indeterminate padding bits"),
            ));
        }
        let representation = match r#type.enum_entity() {
            Some(entity) => entity.underlying.get().must(),
            None => r#type,
        };
        if (LaneIs(representation, FundamentalType::Bool) && bytes[0] > 1)
            || !cpp_try!(BytesScalar(&bytes[..byte_count], r#type, size, value))
        {
            return Ok(self.fail(
                location,
                Message::new(c"a bit cast outside supported scalar representations"),
            ));
        }
        Ok(true)
    }
}

/// The expression inside any parentheses.
fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn part_list(
        &mut self,
        parts: &'a [OptChild<Expr>],
        ty: &'a Type,
        out: &mut ConstValueDraft<'a>,
        loc: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let part = ty.unqualified_type().element_type().must();
        let mut re = ConstValueDraft::zero();
        let mut im = ConstValueDraft::zero();
        if parts.len() != 2
            || !cpp_try!(self.operand(parts[0].get().must(), &mut re))
            || !cpp_try!(self.convert_scalar(&mut re, part, loc))
            || !cpp_try!(self.operand(parts[1].get().must(), &mut im))
            || !cpp_try!(self.convert_scalar(&mut im, part, loc))
        {
            return Ok(if parts.len() == 2 {
                false
            } else {
                self.fail(loc, Message::new(c"a complex value of no two parts"))
            });
        }
        cpp_try!(self.complex_value(ty, &re, &im, out));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn lane_list(
        &mut self,
        lanes: &'a [OptChild<Expr>],
        ty: &'a Type,
        out: &mut ConstValueDraft<'a>,
        loc: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let lane = ty
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();
        if (lanes.len() as u64) > ty.unqualified_type().bound {
            return Ok(self.fail(loc, Message::new(c"more lanes than the vector has")));
        }
        let mut values = SmallList::<ConstValueDraft<'a>, 16>::new();
        for child in lanes {
            let e = child.get().must();
            let mut v = ConstValueDraft::zero();
            if e.kind == ExprKind::BracedInit {
                return Ok(self.fail(loc, Message::new(c"a braced vector lane")));
            }
            if !cpp_try!(self.operand(e, &mut v))
                || !cpp_try!(self.convert_scalar(&mut v, lane, loc))
            {
                return Ok(false);
            }
            v.flags = 0;
            cpp_try!(values.push(v));
        }
        if !LaneVector(Some(ty)) {
            *out = ConstValueDraft::zero();
            out.set_type(Some(ty.unqualified_type()));
            cpp_try!(self.zero_draft(out));
            out.flags = 0;
            return Ok(true);
        }
        let mut zero = ConstValueDraft::zero();
        zero.set_type(Some(lane));
        cpp_try!(self.zero_draft(&mut zero));
        cpp_try!(self.vector_value(ty, values.as_slice(), Some(&zero), out));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn bit_cast(
        &mut self,
        e: Node<'a, BuiltinTraitExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let operand = e.get().operand.get().must();
        let from = WithoutParentheses(operand)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let loc = e.base_.location;
        if from.unqualified_type().kind == TypeKind::Array {
            let mut p = ConstPlace::zero();
            if !cpp_try!(self.glvalue(operand, &mut p)) || !cpp_try!(self.read(&p, out, loc)) {
                return Ok(false);
            }
        } else if !cpp_try!(self.operand(operand, out)) {
            return Ok(false);
        }
        let to = e
            .get()
            .base_
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let size = cpp_try!(self.size_of(to, loc));
        if size == 0 || size > 1u64 << 22 || size != cpp_try!(self.size_of(from, loc)) {
            return Ok(self.fail(
                loc,
                Message::new(c"a bit cast exceeds constant evaluation storage limits"),
            ));
        }
        let mut bytes = Vec::new();
        let mut known = Vec::new();
        cpp_try!(vector::resize(&mut bytes, size as usize, 0u8));
        cpp_try!(vector::resize(&mut known, size as usize, 0u8));
        if !cpp_try!(self.object_representation(from, out, (&mut bytes, &mut known), true, loc, 0,))
        {
            return Ok(false);
        }
        *out = cpp_try!(self.skeleton(to, false));
        self.object_representation(to, out, (&mut bytes, &mut known), false, loc, 0)
    }

    #[inline(never)]
    pub(super) fn complex_part(
        &mut self,
        e: Node<'a, BuiltinTraitExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut v = ConstValueDraft::zero();
        if !cpp_try!(self.rvalue(e.get().operand.get().must(), &mut v)) {
            return Ok(false);
        }
        if !IsComplexValue(&v) {
            return Ok(self.fail(
                e.base_.location,
                Message::new(c"a complex part outside constant evaluation"),
            ));
        }
        *out = self.element_draft(
            &v,
            if e.r#trait == GnuTrait::RealPart {
                0
            } else {
                1
            },
        );
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn complex_part_place(
        &mut self,
        e: Node<'a, BuiltinTraitExpr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let operand = WithoutParentheses(e.get().operand.get().must());
        let ty = operand.get().facts.get().must().r#type.get().must();
        let loc = e.base_.location;
        if !IsComplex(ty) || !cpp_try!(self.glvalue(operand, out)) {
            return Ok(if IsComplex(ty) {
                false
            } else {
                self.fail(
                    loc,
                    Message::new(c"a part of a real glvalue in a constant expression"),
                )
            });
        }
        let part = ty.unqualified_type().element_type().must();
        if e.r#trait == GnuTrait::ImagPart {
            out.offset = out
                .offset
                .wrapping_add(cpp_try!(self.size_of(part, loc)) as i64);
        }
        let qualified = cpp_try!(
            self.analyzer_
                .types_
                .qualified(part.unqualified_type(), ty.cv)
        );
        out.set_type(Some(qualified));
        Ok(true)
    }
}
