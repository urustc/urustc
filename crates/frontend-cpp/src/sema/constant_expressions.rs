//! Translation of dev/src/sema/constant_expressions.cpp.
//! Preserve frozen control flow, shared interpreter state and storage lifetimes.
#![forbid(unsafe_code)]

use crate::aggregates_h::LaneList;
use crate::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use crate::ast_expressions_h::{
    BinaryExpr, BracedInitList, BuiltinTraitExpr, CallExpr, CastExpr, ConditionalExpr, DeleteExpr,
    Expr, ExprKind, FloatingLiteralExpr, FunctionalCastExpr, KeywordLiteralExpr, LiteralExpr,
    MemberExpr, NewExpr, SelectionExpr, SubscriptExpr, TypeTraitExpr, UnaryExpr,
};
use crate::ast_expressions_h::{
    IsChainable, IsComparisonOperator as IsComparison, WithoutParentheses,
};
use crate::binary128_h as binary128;
use crate::binding_records_h::{BindingAlias, DecompositionForm};
use crate::compat::byte_string::ByteString;
use crate::compat::derived::GraphRef;
use crate::compat::long_double::LongDouble;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::{BadAlloc, CppDefault, cpp_try};
use crate::constant_floating_h::{
    Binary128Comparison, Binary128Operation, Binary128Zero, CStaticFloatingZeroDivision,
    ConstantFloatingSignaling, ConvertBinary128,
};
use crate::constant_interpreter_h::{
    Argument, ConstEvalResult, ConstantInterpreter, FoldingScope, ObjectStorage,
};
use crate::constant_values_h::{
    ArgumentPointer, Binary128Type, Binary128Value, ConstEntityRef, ConstPlace, ConstValueDraft,
    FloatingValue, IntegerValue, LaneVector, NullMemberPointer, PlaceOf, PointerTo, RootKind,
    SetErasedReferent, ValueKind, WideBits, WideOf, WideValue, kInvalidView, kPastEnd,
    kValueZeroed,
};
use crate::conversions_h::{
    IsComplex, IsFloating, IsIntegralOrUnscopedEnum, IsVoid, MemberClassOf,
};
use crate::entity_records_h::{ClassEntity, Entity, EntityKind, EnumeratorEntity, VariableEntity};
use crate::expression_facts_h::{
    Conversion, ConversionForm, ConversionView, LvalueTransform, ValueCategory, ValueConversion,
    kBaseCast, kCommuted, kDerivedCast, kDynamicType, kFolded, kImmediateValue, kImplicitThis,
    kInitializerList, kIntrinsic, kOperatorCall, kOverflowPredicate, kOverflowResultWidthShift,
    kReferenceCast, kRewrittenComparison, kRuntimeSize, kRuntimeTypeEvaluation, kStaticConstant,
    kUserConverted, kUserLiteral, kWideFolded,
};
use crate::function_records_h::{FunctionEntity, Intrinsic};
use crate::fundamental_type_h::{FloatingRepresentationForTarget, FundamentalType};
use crate::gnu_builtins_h::{GnuTrait, StdcBitOp};
use crate::integral_arithmetic_h::{
    ConvertIntegral, IntegralCompare, IntegralKind, IntegralKindOf, IntegralOperation,
    IntegralShift, IsBooleanEnumeration, IsWideIntegral, WideCompare, WideOperation, WideShift,
};
use crate::number_literal_h::ScanFloatingValueForTarget;
use crate::pretty_function_h::PredefinedFunctionName;
use crate::semantic_graph_h::ScopeKind;
use crate::semantic_types_h::{Type, TypeKind};
use crate::small_list_h::SmallList;
use crate::string_literals_h::{BuiltinNan, BuiltinNanPayload, BuiltinSignalingNan};
use crate::target_model_h::{Target, data_layout};
use crate::token_kind_h::TokenKind;
use crate::type_table_h::TypeTable;
use std::{cmp::Ordering, mem::MaybeUninit, ptr};

#[repr(transparent)]
#[derive(Clone, Copy)]
struct ExprNode<'a>(Node<'a, Expr>);

impl CppDefault for ExprNode<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(transparent)]
#[derive(Clone, Copy)]
struct BinaryNode<'a>(Node<'a, BinaryExpr>);

impl CppDefault for BinaryNode<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

/// The conversion recorded on the expression's facts, if it has facts.
fn RecordedConversion<'a>(expr: Node<'a, Expr>) -> Option<&'a Conversion> {
    WithoutParentheses(expr)
        .get()
        .facts
        .get()
        .and_then(|facts| facts.conversion.borrow())
}

fn IsPointer(r#type: &Type) -> bool {
    r#type.unqualified_type().kind == TypeKind::Pointer
}

fn IsNullptr(r#type: &Type) -> bool {
    let bare = r#type.unqualified_type();
    bare.kind == TypeKind::Fundamental && bare.fundamental == FundamentalType::NullptrT
}

fn IsBool(r#type: &Type) -> bool {
    let bare = r#type.unqualified_type();
    bare.kind == TypeKind::Fundamental && bare.fundamental == FundamentalType::Bool
}

fn KindOf(r#type: &Type) -> IntegralKind {
    let mut kind = IntegralKind::new(32, true, false, false);
    IntegralKindOf(r#type, &mut kind);
    kind
}

fn PromotedIntegralType<'a>(types: &TypeTable<'a>, mut r#type: &'a Type) -> &'a Type {
    r#type = r#type.unqualified_type();
    if let Some(entity) = r#type.enum_entity() {
        if entity.scoped.get() {
            return r#type;
        }
        match entity.underlying.get() {
            None => return r#type,
            Some(underlying) => r#type = underlying,
        }
    }
    if r#type.kind != TypeKind::Fundamental {
        return r#type;
    }
    match r#type.fundamental {
        FundamentalType::Bool
        | FundamentalType::Char
        | FundamentalType::SignedChar
        | FundamentalType::UnsignedChar
        | FundamentalType::Char8T
        | FundamentalType::ShortInt
        | FundamentalType::UnsignedShortInt
        | FundamentalType::Char16T => types.fundamental_ref(FundamentalType::Int).must(),
        FundamentalType::WcharT => types
            .fundamental_ref(if r#type.layout_flags.target() == Target::AArch64Linux {
                FundamentalType::UnsignedInt
            } else {
                FundamentalType::Int
            })
            .must(),
        FundamentalType::Char32T => types.fundamental_ref(FundamentalType::UnsignedInt).must(),
        _ => r#type,
    }
}

fn BFloatRounded(value: LongDouble) -> LongDouble {
    let zero = LongDouble::from_words(0, 0);
    if value.compare(zero) == Some(Ordering::Equal)
        || value.compare(value).is_none()
        || value.is_infinite()
    {
        return value;
    }
    let mut exponent = 0;
    value.frexp(&mut exponent);
    let quantum = (if exponent > -125 { exponent } else { -125 }) - 8;
    let rounded = value.ldexp(-quantum).nearby_int().ldexp(quantum);
    if rounded
        .abs()
        .compare(LongDouble::from_unsigned(1).ldexp(128))
        .is_some_and(|v| v != Ordering::Less)
    {
        let infinity = LongDouble::from_words(1 << 63, 0x7fff);
        return if value.compare(zero) == Some(Ordering::Less) {
            infinity.negated()
        } else {
            infinity
        };
    }
    rounded
}

fn InPrecision(value: LongDouble, r#type: &Type) -> Result<LongDouble, BadAlloc> {
    Ok(
        match FloatingRepresentationForTarget(
            r#type.unqualified_type().fundamental,
            r#type.layout_flags.target(),
        ) {
            FundamentalType::Float => LongDouble::from_float(value.to_float()),
            FundamentalType::Double => LongDouble::from_double(value.to_double()),
            FundamentalType::BFloat16 => BFloatRounded(value),
            #[cfg(target_os = "wasi")]
            FundamentalType::LongDouble => LongDouble::from_bits(cpp_try!(
                crate::extended_float_h::RoundExtended80(value.bits())
            )),
            _ => value,
        },
    )
}

fn WideInteger(value: &ConstValueDraft<'_>) -> WideBits {
    let ty = value.r#type().must();
    if IsWideIntegral(ty) {
        return WideOf(value);
    }
    if KindOf(ty).is_signed {
        value.bits() as i64 as i128 as u128
    } else {
        u128::from(value.bits())
    }
}

fn WideFloating(bits: WideBits, is_signed: bool, target: &Type) -> LongDouble {
    let negative = is_signed && (bits as i128) < 0;
    let magnitude = if negative {
        (!bits).wrapping_add(1)
    } else {
        bits
    };
    let mut length = 0;
    let mut rest = magnitude;
    while rest != 0 {
        length += 1;
        rest >>= 1;
    }
    if length <= 64 {
        let value = LongDouble::from_unsigned(magnitude as u64);
        return if negative { value.negated() } else { value };
    }
    let mut shift = length - 64;
    let mut top = (magnitude >> shift) as u64;
    let rest = magnitude & ((1u128 << shift) - 1);
    if FloatingRepresentationForTarget(
        target.unqualified_type().fundamental,
        target.layout_flags.target(),
    ) == FundamentalType::LongDouble
    {
        let half = 1u128 << (shift - 1);
        if rest > half || (rest == half && top & 1 != 0) {
            top = top.wrapping_add(1);
            if top == 0 {
                top = 1u64 << 63;
                shift += 1;
            }
        }
    } else if rest != 0 {
        top |= 1;
    }
    let value = LongDouble::from_unsigned(top).ldexp(shift);
    if negative { value.negated() } else { value }
}

fn UnsupportedFloatingConstant(r#type: &Type) -> Option<&'static std::ffi::CStr> {
    let kind = FloatingRepresentationForTarget(
        r#type.unqualified_type().fundamental,
        r#type.layout_flags.target(),
    );
    if LongDouble::PRECISION == 53 && kind == FundamentalType::LongDouble {
        return Some(c"an x87 constant requires a wider host floating representation");
    }
    if matches!(
        kind,
        FundamentalType::Float
            | FundamentalType::Double
            | FundamentalType::LongDouble
            | FundamentalType::BFloat16
    ) {
        None
    } else {
        Some(c"a binary16 or binary128 constant is not supported")
    }
}

// Rust-required adapter for C++ FloatingStep<T>: f32/f64 and the x87 byte
// representation share only the casts/operations the original template uses.
trait FloatingScalar: Copy {
    fn from_extended(v: LongDouble) -> Self;
    fn into_extended(self) -> LongDouble;
    fn zero() -> Self;
    fn add(self, b: Self) -> Self;
    fn sub(self, b: Self) -> Self;
    fn mul(self, b: Self) -> Self;
    fn div(self, b: Self) -> Self;
    fn is_zero(self) -> bool;
    fn is_nan(self) -> bool;
    fn is_infinite(self) -> bool;
}

macro_rules! scalar_adapter {
    ($t:ty,$from:ident,$to:ident) => {
        impl FloatingScalar for $t {
            fn from_extended(v: LongDouble) -> Self {
                v.$to()
            }
            fn into_extended(self) -> LongDouble {
                LongDouble::$from(self)
            }
            fn zero() -> Self {
                0.0
            }
            fn add(self, b: Self) -> Self {
                self + b
            }
            fn sub(self, b: Self) -> Self {
                self - b
            }
            fn mul(self, b: Self) -> Self {
                self * b
            }
            fn div(self, b: Self) -> Self {
                self / b
            }
            fn is_zero(self) -> bool {
                self == 0.0
            }
            fn is_nan(self) -> bool {
                self.is_nan()
            }
            fn is_infinite(self) -> bool {
                self.is_infinite()
            }
        }
    };
}

scalar_adapter!(f32, from_float, to_float);
scalar_adapter!(f64, from_double, to_double);

#[cfg(not(target_os = "wasi"))]
impl FloatingScalar for LongDouble {
    fn from_extended(v: LongDouble) -> Self {
        v
    }
    fn into_extended(self) -> LongDouble {
        self
    }
    fn zero() -> Self {
        LongDouble::from_words(0, 0)
    }
    fn add(self, b: Self) -> Self {
        LongDouble::add_extended(self, b)
    }
    fn sub(self, b: Self) -> Self {
        LongDouble::sub_extended(self, b)
    }
    fn mul(self, b: Self) -> Self {
        LongDouble::mul_extended(self, b)
    }
    fn div(self, b: Self) -> Self {
        LongDouble::div_extended(self, b)
    }
    fn is_zero(self) -> bool {
        self.compare(Self::zero()) == Some(Ordering::Equal)
    }
    fn is_nan(self) -> bool {
        self.compare(self).is_none()
    }
    fn is_infinite(self) -> bool {
        LongDouble::is_infinite(self)
    }
}

fn FloatingStep<T: FloatingScalar>(
    op: TokenKind,
    left: LongDouble,
    right: LongDouble,
    result: &mut LongDouble,
) -> bool {
    let a = T::from_extended(left);
    let b = T::from_extended(right);
    let value = match op {
        TokenKind::OP_PLUS => a.add(b),
        TokenKind::OP_MINUS => a.sub(b),
        TokenKind::OP_STAR => a.mul(b),
        TokenKind::OP_DIV => {
            if b.is_zero() {
                return false;
            }
            a.div(b)
        }
        _ => return false,
    };
    *result = value.into_extended();
    !value.is_nan() && !value.is_infinite()
}

fn Decayed<'g>(types: &TypeTable<'g>, r#type: &'g Type) -> Result<&'g Type, BadAlloc> {
    if r#type.kind == TypeKind::Array {
        return types.pointer(r#type.element_type().must());
    }
    if r#type.kind == TypeKind::Function {
        return types.pointer(r#type);
    }
    Ok(r#type.unqualified_type())
}

#[inline(always)]
fn ConversionFunction(conversion: Option<&Conversion>) -> bool {
    conversion
        .and_then(|c| c.constructor.borrow())
        .is_some_and(|f| !f.constructor.get())
}

#[inline(always)]
fn DraftConversionFunction(conversion: Option<ConversionView<'_>>) -> bool {
    conversion
        .and_then(|c| c.constructor)
        .is_some_and(|f| !f.constructor.get())
}

fn find_base_class(derived: &ClassEntity, target: *const ClassEntity) -> Option<&ClassEntity> {
    fn walk<'a>(
        mut cls: &'a ClassEntity,
        target: *const ClassEntity,
        seen: &mut [usize; 64],
        seen_len: &mut usize,
        depth: u32,
    ) -> Option<&'a ClassEntity> {
        if depth > 512 {
            return None;
        }
        loop {
            let mut step = cls.bases.get()?;
            if step.next.is_null() {
                let next = step.class();
                if ptr::eq(next, target) {
                    return Some(next);
                }
                cls = next;
                continue;
            }
            loop {
                let next = step.class();
                if ptr::eq(next, target) {
                    return Some(next);
                }
                let addr = ptr::from_ref(next).addr();
                if !seen[..*seen_len].contains(&addr) {
                    if *seen_len < seen.len() {
                        seen[*seen_len] = addr;
                        *seen_len += 1;
                    }
                    if let Some(found) = walk(next, target, seen, seen_len, depth + 1) {
                        return Some(found);
                    }
                }
                {
                    let n = step.next.get()?;
                    step = n
                }
            }
        }
    }
    let mut seen = [0usize; 64];
    let mut seen_len = 0usize;
    walk(derived, target, &mut seen, &mut seen_len, 0)
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn floating_operation(
        &mut self,
        op: TokenKind,
        r#type: &'a Type,
        left: LongDouble,
        right: LongDouble,
        out: &mut LongDouble,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let defined = match FloatingRepresentationForTarget(
            r#type.unqualified_type().fundamental,
            r#type.layout_flags.target(),
        ) {
            FundamentalType::Float => FloatingStep::<f32>(op, left, right, out),
            FundamentalType::Double => {
                let d = FloatingStep::<f64>(op, left, right, out);
                *out = LongDouble::from_double(out.to_double());
                d && !out.is_infinite()
            }
            FundamentalType::BFloat16 => {
                let d = FloatingStep::<f32>(op, left, right, out);
                *out = BFloatRounded(*out);
                d && !out.is_infinite()
            }
            #[cfg(target_os = "wasi")]
            _ => {
                *out =
                    LongDouble::from_bits(cpp_try!(crate::extended_float_h::CalculateExtended80(
                        match op {
                            TokenKind::OP_PLUS => b'+',
                            TokenKind::OP_MINUS => b'-',
                            TokenKind::OP_STAR => b'*',
                            _ => b'/',
                        },
                        left.bits(),
                        right.bits(),
                    )));
                binary128::finite(out.bits())
                    && (op != TokenKind::OP_DIV || !binary128::zero(right.bits()))
            }
            #[cfg(not(target_os = "wasi"))]
            _ => {
                if LongDouble::PRECISION == 53 {
                    return Ok(self.fail(
                        location,
                        Message::new(
                            c"x87 arithmetic requires a wider host floating representation",
                        ),
                    ));
                }
                FloatingStep::<LongDouble>(op, left, right, out)
            }
        };
        Ok(defined
            || self.fail(
                location,
                Message::new(c"a floating operation with an undefined result"),
            ))
    }

    pub(super) fn truth_of(
        &mut self,
        value: &ConstValueDraft<'a>,
        out: &mut bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        match value.kind {
            ValueKind::Integer => {
                *out = (value.bits() | value.high_bits()) != 0;
                Ok(true)
            }
            ValueKind::Floating => {
                *out = value.floating().value.compare(LongDouble::from_words(0, 0))
                    != Some(Ordering::Equal);
                Ok(true)
            }
            ValueKind::Binary128 => {
                *out = !Binary128Zero(value);
                Ok(true)
            }
            ValueKind::Pointer => {
                *out = value.root != RootKind::Null;
                Ok(true)
            }
            ValueKind::MemberPointer => {
                *out = !value.address_entity().is_none();
                Ok(true)
            }
            ValueKind::Array => {
                if value.count() == 2 && value.r#type().is_some_and(IsComplex) {
                    return self.complex_truth(value, out, location);
                }
                Ok(self.fail(
                    location,
                    Message::new(c"a truth value of an object that is no scalar"),
                ))
            }
            _ => Ok(self.fail(
                location,
                Message::new(c"a truth value of an object that is no scalar"),
            )),
        }
    }

    #[inline(never)]
    pub(super) fn convert_scalar(
        &mut self,
        value: &mut ConstValueDraft<'a>,
        mut to: &'a Type,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        to = to.unqualified_type();
        if to.is_reference() {
            to = to.element_type().must().unqualified_type();
        }
        if value.type_addr() == ptr::from_ref(to).addr() || IsVoid(to) {
            return Ok(true);
        }
        if value.kind == ValueKind::Indeterminate {
            return Ok(self.fail(
                location,
                Message::new(c"a conversion of an indeterminate value"),
            ));
        }
        if value
            .r#type()
            .is_some_and(|ty| ty.unqualified_type().kind == TypeKind::Vector)
            || to.kind == TypeKind::Vector
        {
            return self.vector_reinterpretation(value, to, location);
        }
        if IsComplex(to) {
            return self.complex_convert(value, to, location);
        }
        if IsBool(to) || (self.analyzer_.c_source() && IsBooleanEnumeration(to)) {
            let mut result = false;
            if !cpp_try!(self.truth_of(value, &mut result, location)) {
                return Ok(false);
            }
            *value = IntegerValue(Some(to), u64::from(result));
            return Ok(true);
        }
        if value.kind == ValueKind::Array && value.r#type().is_some_and(IsComplex) {
            return self.complex_convert(value, to, location);
        }
        if value.kind == ValueKind::Binary128 || Binary128Type(to) {
            return Ok(cpp_try!(ConvertBinary128(value, to))
                || self.fail(
                    location,
                    Message::new(c"a binary128 conversion outside the target range"),
                ));
        }
        if IsFloating(to) {
            if let Some(diagnostic) = UnsupportedFloatingConstant(to) {
                return Ok(self.fail(location, Message::new(diagnostic)));
            }
            let source = if value.kind == ValueKind::Integer {
                let value_ty = value.r#type().must();
                if IsWideIntegral(value_ty) {
                    WideFloating(WideOf(value), KindOf(value_ty).is_signed, to)
                } else if KindOf(value_ty).is_signed {
                    LongDouble::from_signed(value.bits() as i64)
                } else {
                    LongDouble::from_unsigned(value.bits())
                }
            } else if value.kind == ValueKind::Floating {
                value.floating().value
            } else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a pointer converted to a floating type"),
                ));
            };
            let rounded = cpp_try!(InPrecision(source, to));
            if rounded.is_infinite() && !source.is_infinite() {
                return Ok(self.fail(
                    location,
                    Message::new(c"a floating conversion out of range"),
                ));
            }
            *value = cpp_try!(FloatingValue(to, rounded));
            return Ok(true);
        }
        let mut kind = IntegralKind::new(0, false, false, false);
        if IntegralKindOf(to, &mut kind) {
            if value.kind == ValueKind::Integer {
                *value = if kind.bits > 64 {
                    WideValue(to, WideInteger(value))
                } else {
                    IntegerValue(Some(to), ConvertIntegral(value.bits(), kind))
                };
                return Ok(true);
            }
            if value.kind == ValueKind::Floating {
                let truncated = value.floating().value.trunc();
                let one = LongDouble::from_unsigned(1);
                let zero = LongDouble::from_words(0, 0);
                let low = if kind.is_signed {
                    one.ldexp(kind.bits as i32 - 1).negated()
                } else {
                    zero
                };
                let high = one.ldexp(if kind.is_signed {
                    kind.bits as i32 - 1
                } else {
                    kind.bits as i32
                });
                if truncated.compare(truncated).is_none()
                    || truncated.compare(low) == Some(Ordering::Less)
                    || truncated.compare(high).is_some_and(|v| v != Ordering::Less)
                {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a floating value out of the integral type's range"),
                    ));
                }
                if kind.bits > 64 {
                    let magnitude = truncated.abs();
                    let upper = magnitude.ldexp(-64).floor();
                    let lower = magnitude.sub_extended(upper.ldexp(64));
                    let bits =
                        (u128::from(upper.to_unsigned()) << 64) | u128::from(lower.to_unsigned());
                    *value = WideValue(
                        to,
                        if truncated.compare(zero) == Some(Ordering::Less) {
                            (!bits).wrapping_add(1)
                        } else {
                            bits
                        },
                    );
                    return Ok(true);
                }
                let bits = if kind.is_signed {
                    truncated.to_signed() as u64
                } else {
                    truncated.to_unsigned()
                };
                *value = IntegerValue(Some(to), ConvertIntegral(bits, kind));
                return Ok(true);
            }
            if (self.c_static_initializer_ || self.c_fold_address_constants_)
                && value.kind == ValueKind::Pointer
                && !kind.is_bool
            {
                if matches!(value.root, RootKind::Null | RootKind::AbsoluteAddress) {
                    let bits = if value.root == RootKind::Null {
                        0
                    } else {
                        value.address_offset() as u64
                    };
                    *value = if kind.bits > 64 {
                        WideValue(to, u128::from(bits))
                    } else {
                        IntegerValue(Some(to), ConvertIntegral(bits, kind))
                    };
                    return Ok(true);
                }
                let target = self.analyzer_.types_.target();
                if self.c_static_initializer_
                    && kind.bits >= u32::from(data_layout(target).pointer_bytes) * 8
                {
                    return Ok(true);
                }
            }
            return Ok(self.fail(
                location,
                Message::new(c"a pointer converted to an integer in a constant expression"),
            ));
        }
        if to.kind == TypeKind::MemberPointer {
            if value.kind == ValueKind::MemberPointer {
                value.set_type(Some(to));
                return Ok(true);
            }
            if (value.kind == ValueKind::Pointer && value.root == RootKind::Null)
                || (value.kind == ValueKind::Integer && value.bits() == 0)
            {
                *value = NullMemberPointer(Some(to));
                return Ok(true);
            }
            return Ok(self.fail(
                location,
                Message::new(c"a conversion to a pointer to member outside constant evaluation"),
            ));
        }
        if to.kind == TypeKind::Pointer || IsNullptr(to) {
            if value.kind == ValueKind::Pointer {
                if self.cxx20_
                    && value.root == RootKind::Variable
                    && to.kind == TypeKind::Pointer
                    && IsVoid(to.element_type().must())
                    && let Some(from_elem) = value.r#type().and_then(Type::element_type)
                    && !IsVoid(from_elem)
                {
                    SetErasedReferent(value, Some(from_elem.unqualified_type()));
                }
                value.set_type(Some(to));
                return Ok(true);
            }
            if value.kind == ValueKind::Integer && value.bits() == 0 {
                *value = ConstValueDraft::zero();
                value.kind = ValueKind::Pointer;
                value.root = RootKind::Null;
                value.set_type(Some(to));
                return Ok(true);
            }
            if (self.c_static_initializer_ || self.c_fold_address_constants_)
                && to.kind == TypeKind::Pointer
                && value.kind == ValueKind::Integer
            {
                let mut bits = value.bits();
                let target = self.analyzer_.types_.target();
                if data_layout(target).pointer_bytes == 4 {
                    bits = u64::from(bits as u32);
                }
                let mut place = ConstPlace::zero();
                place.root = if bits == 0 {
                    RootKind::Null
                } else {
                    RootKind::AbsoluteAddress
                };
                place.offset = bits as i64;
                *value = PointerTo(&place, Some(to));
                return Ok(true);
            }
            return Ok(self.fail(
                location,
                Message::new(c"an integer converted to a pointer in a constant expression"),
            ));
        }
        Ok(self.fail(
            location,
            Message::new(c"a conversion outside constant evaluation"),
        ))
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(super) fn decay_reference(
        &mut self,
        mut place: ConstPlace<'a>,
        ty: &'a Type,
        out: &mut ConstValueDraft<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if ty.kind == TypeKind::Array {
            if place.flags & kPastEnd != 0 {
                return Ok(self.fail(
                    location,
                    Message::new(c"an array one past the end of an array"),
                ));
            }
            place.set_type(ty.element_type());
        }
        *out = PointerTo(&place, Some(cpp_try!(Decayed(self.analyzer_.types_, ty))));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn rvalue(
        &mut self,
        expr: Node<'a, Expr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let Some(f) = e.get().facts.get() else {
            return Ok(self.fail(
                e.location,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        let Some(f_type) = f.r#type.get() else {
            return Ok(self.fail(
                e.location,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        if self.c_constexpr_initializer_
            && e.kind == ExprKind::Id
            && let Some(variable) = f.entity.get_as::<VariableEntity>()
            && !variable.is_constexpr.get()
            && f_type.kind != TypeKind::Array
        {
            return Ok(self.fail(
                e.location,
                Message::new(c"a C constexpr initializer reads an ordinary object"),
            ));
        }
        if !cpp_try!(self.step(e.location)) {
            return Ok(false);
        }
        let types = self.analyzer_.types_;
        if f.flags() & kImmediateValue != 0 {
            let Some(value) = cpp_try!(self.immediate_result(e)) else {
                return Ok(false);
            };
            if f.category() != ValueCategory::PRValue {
                let place = PlaceOf(&value.to_draft(), Some(f_type));
                return self.read(&place, out, e.location);
            }
            cpp_try!(self.immediate_value(value, out));
            return Ok(true);
        }
        if e.kind == ExprKind::Binary
            && f.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                == kRewrittenComparison
        {
            return self.rvalue(f.replacement().must(), out);
        }
        if f.flags() & kUserConverted != 0 {
            let mut result = ConstEvalResult::zero();
            let function = f.entity.get_as::<FunctionEntity>().must();
            if !cpp_try!(self.conversion_call(e, f.original().must(), function, &mut result,)) {
                return Ok(false);
            }
            if f.category() == ValueCategory::PRValue {
                *out = result.value;
                return Ok(true);
            }
            if f_type.kind == TypeKind::Array || f_type.kind == TypeKind::Function {
                return self.decay_reference(result.place, f_type, out, e.location);
            }
            return self.read(&result.place, out, e.location);
        }
        if f.flags() & (kFolded | kStaticConstant) != 0
            && e.kind == ExprKind::Member
            && !cpp_try!(self.member_object(e.cast::<MemberExpr>()))
        {
            return Ok(false);
        }
        if f.flags() & (kFolded | kStaticConstant) != 0 {
            let ty = f_type.unqualified_type();
            *out = if IsFloating(ty) {
                cpp_try!(FloatingValue(ty, LongDouble::from_words(0, 0)))
            } else if ty.kind == TypeKind::MemberPointer {
                NullMemberPointer(Some(ty))
            } else if IsPointer(ty) || IsNullptr(ty) {
                let mut v = ConstValueDraft::zero();
                v.kind = ValueKind::Pointer;
                v.root = RootKind::Null;
                v.set_type(Some(ty));
                v
            } else {
                IntegerValue(Some(ty), f.value())
            };
            if f.flags() & kWideFolded != 0 {
                out.set_high_bits(
                    crate::entity_records_h::wide_enumerator_high(
                        f.entity.handle().must().cast::<EnumeratorEntity>(),
                    )
                    .must(),
                );
            }
            return Ok(true);
        }
        if f.flags() & kOperatorCall != 0
            && e.kind != ExprKind::Call
            && (f.category() != ValueCategory::PRValue
                || f_type.unqualified_type().class_entity().is_none())
        {
            if f.category() != ValueCategory::PRValue {
                let mut p = ConstPlace::zero();
                return Ok(
                    cpp_try!(self.glvalue(e, &mut p)) && cpp_try!(self.read(&p, out, e.location))
                );
            }
            return self.call_value(e, out);
        }
        if e.kind == ExprKind::BracedInit
            && f_type.unqualified_type().class_entity().is_none()
            && f_type.kind != TypeKind::Array
        {
            let list = e.cast::<BracedInitList>();
            let elements = list.get().elements.as_slice();
            if IsComplex(f_type) && elements.len() == 2 {
                return self.part_list(elements, f_type, out, e.location);
            }
            if f_type.unqualified_type().kind == TypeKind::Vector && LaneList(f_type, Some(list)) {
                return self.lane_list(elements, f_type, out, e.location);
            }
            if elements.is_empty() {
                *out = ConstValueDraft::zero();
                out.set_type(Some(f_type.unqualified_type()));
                cpp_try!(self.zero_draft(out));
                out.flags = 0;
                return Ok(true);
            }
            return Ok(cpp_try!(self.operand(elements[0].get().must(), out))
                && cpp_try!(self.convert_scalar(out, f_type, e.location)));
        }
        if f.category() != ValueCategory::PRValue {
            if f_type.kind == TypeKind::Array || f_type.kind == TypeKind::Function {
                let mut p = ConstPlace::zero();
                return Ok(cpp_try!(self.glvalue(e, &mut p))
                    && cpp_try!(self.decay_reference(p, f_type, out, e.location)));
            }
            if e.kind == ExprKind::Conditional {
                return self.conditional_value(e.cast::<ConditionalExpr>(), out);
            }
            let mut p = ConstPlace::zero();
            return Ok(
                cpp_try!(self.glvalue(e, &mut p)) && cpp_try!(self.read(&p, out, e.location))
            );
        }
        if f_type.unqualified_type().class_entity().is_some() || f_type.kind == TypeKind::Array {
            let mut p = ConstPlace::zero();
            if !cpp_try!(self.temporary(e, &mut p)) {
                return Ok(false);
            }
            let view = cpp_try!(self.locate_read(&p, e.location));
            if !view.found() {
                return Ok(false);
            }
            *out = self.storage_view_draft(view);
            return Ok(true);
        }
        match e.kind {
            ExprKind::Concept | ExprKind::Requires => {
                *out = IntegerValue(Some(f_type.unqualified_type()), f.value());
                Ok(true)
            }
            ExprKind::Selection => {
                self.rvalue(e.cast::<SelectionExpr>().get().selected.node().must(), out)
            }
            ExprKind::Subscript => self.vector_lane(e.cast::<SubscriptExpr>(), None, Some(out)),
            ExprKind::Literal => self.literal(e.cast::<LiteralExpr>(), out),
            ExprKind::LabelAddress => {
                if !self.c_static_initializer_ {
                    return Ok(self.fail(
                        e.location,
                        Message::new(c"a label's address outside static initialization"),
                    ));
                }
                let mut place = ConstPlace::zero();
                place.root = RootKind::LabelAddress;
                place.set_entity(ConstEntityRef::Expr(e));
                *out = PointerTo(&place, Some(f_type));
                Ok(true)
            }
            ExprKind::KeywordLiteral => {
                let kw = e.cast::<KeywordLiteralExpr>().keyword;
                if kw == TokenKind::KW_TRUE || kw == TokenKind::KW_FALSE {
                    *out = IntegerValue(
                        types.fundamental_ref(FundamentalType::Bool),
                        u64::from(kw == TokenKind::KW_TRUE),
                    );
                    return Ok(true);
                }
                if kw == TokenKind::KW_NULLPTR {
                    *out = ConstValueDraft::zero();
                    out.kind = ValueKind::Pointer;
                    out.root = RootKind::Null;
                    out.set_type(Some(f_type.unqualified_type()));
                    return Ok(true);
                }
                let mut p = ConstPlace::zero();
                if self.frames_.len() == self.first_frame_ {
                    return Ok(self.fail(
                        e.location,
                        Message::new(c"`this` outside a constexpr member access"),
                    ));
                }
                if !cpp_try!(self.this_place(&mut p, e.location)) {
                    return Ok(false);
                }
                *out = PointerTo(&p, Some(f_type.unqualified_type()));
                Ok(true)
            }
            ExprKind::Binary => self.binary(e.cast::<BinaryExpr>(), out),
            ExprKind::Unary => self.unary(e.cast::<UnaryExpr>(), out),
            ExprKind::Postfix => {
                let mut p = ConstPlace::zero();
                self.increment(e.cast::<UnaryExpr>(), true, &mut p, out)
            }
            ExprKind::Conditional => self.conditional_value(e.cast::<ConditionalExpr>(), out),
            ExprKind::Call => {
                let call = e.cast::<CallExpr>();
                if f.flags() & kIntrinsic != 0 {
                    return self.intrinsic_value(call, out);
                }
                if call.get().callee.get().must().facts.is_null() && call.arguments.len() == 1 {
                    return self.cast(e, call.get().arguments.as_slice()[0].get().must(), out);
                }
                self.call_value(e, out)
            }
            ExprKind::New => self.allocation_value(e.cast::<NewExpr>(), out),
            ExprKind::Cast => self.cast(e, e.cast::<CastExpr>().get().operand.get().must(), out),
            ExprKind::FunctionalCast => {
                if f.flags() & kRuntimeTypeEvaluation != 0 {
                    return Ok(self.fail(
                        e.location,
                        Message::new(
                            c"compound literal with an evaluated variably modified type name",
                        ),
                    ));
                }
                let func = e.cast::<FunctionalCastExpr>();
                let braced = func.get().braced.get();
                let args = if let Some(list) = braced {
                    list.get().elements.as_slice()
                } else {
                    func.get().arguments.as_slice()
                };
                if braced.is_some() && args.len() == 2 && IsComplex(f_type) {
                    return self.part_list(args, f_type, out, e.location);
                }
                if braced.is_some()
                    && f_type.unqualified_type().kind == TypeKind::Vector
                    && LaneList(f_type, braced)
                {
                    return self.lane_list(args, f_type, out, e.location);
                }
                if args.len() == 1 {
                    let arg = args[0].get().must();
                    if braced.is_some() {
                        return Ok(cpp_try!(self.operand(arg, out))
                            && cpp_try!(self.convert_scalar(out, f_type, e.location)));
                    }
                    return self.cast(e, arg, out);
                }
                *out = ConstValueDraft::zero();
                out.set_type(Some(f_type.unqualified_type()));
                cpp_try!(self.zero_draft(out));
                out.flags = 0;
                Ok(true)
            }
            ExprKind::BuiltinTrait => {
                let tr = e.cast::<BuiltinTraitExpr>();
                if tr.r#trait == GnuTrait::BitCast {
                    return self.bit_cast(tr, out);
                }
                let any = tr.r#trait == GnuTrait::RealPart || tr.r#trait == GnuTrait::ImagPart;
                let part = any
                    && !IsComplex(
                        WithoutParentheses(tr.get().operand.get().must())
                            .get()
                            .facts
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must(),
                    );
                if any && !part {
                    return self.complex_part(tr, out);
                }
                if part {
                    if !cpp_try!(self.operand(tr.get().operand.get().must(), out)) {
                        return Ok(false);
                    }
                    if tr.r#trait == GnuTrait::RealPart {
                        return Ok(true);
                    }
                    *out = ConstValueDraft::zero();
                    out.set_type(Some(f_type.unqualified_type()));
                    cpp_try!(self.zero_draft(out));
                    out.flags = 0;
                    return Ok(true);
                }
                if tr.r#trait >= GnuTrait::UnderlyingType {
                    return Ok(self.fail(
                        e.location,
                        Message::new(c"a builtin's value outside constant evaluation"),
                    ));
                }
                if tr.r#trait == GnuTrait::Offsetof && f.flags() & kFolded == 0 {
                    return Ok(self.fail(
                        e.location,
                        Message::new(c"an offsetof subscript that is no constant"),
                    ));
                }
                *out = IntegerValue(Some(f_type.unqualified_type()), f.value());
                Ok(true)
            }
            ExprKind::Sizeof | ExprKind::SizeofPack | ExprKind::TypeTrait => {
                if e.kind == ExprKind::Sizeof && f.flags() & kRuntimeSize != 0 {
                    return Ok(self.fail(
                        e.location,
                        Message::new(c"sizeof a variable-length array is not constant"),
                    ));
                }
                *out = IntegerValue(Some(f_type.unqualified_type()), f.value());
                Ok(true)
            }
            ExprKind::Id => {
                if let Some(enumerator) = f.entity.get_as::<EnumeratorEntity>()
                    && let Some(arg) = enumerator.argument.get()
                {
                    *out = ArgumentPointer(arg);
                    return Ok(true);
                }
                Ok(self.fail(
                    e.location,
                    Message::new(c"an expression that is not a constant expression"),
                ))
            }
            _ => Ok(self.fail(
                e.location,
                Message::new(c"an expression that is not a constant expression"),
            )),
        }
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn member_base(
        &mut self,
        e: Node<'a, MemberExpr>,
        out: Option<&mut ConstPlace<'a>>,
    ) -> Result<bool, AnalyzerFailure> {
        let base = WithoutParentheses(e.get().base.node().must());
        let location = e.base_.location;
        if base.facts.is_null() {
            return Ok(out.is_none()
                || self.fail(
                    location,
                    Message::new(c"a member object outside constant evaluation"),
                ));
        }
        let mut written_self = base;
        if e.op != TokenKind::OP_ARROW
            && let Some(unary) = written_self.downcast::<UnaryExpr>()
            && unary.op == TokenKind::OP_STAR
        {
            written_self = WithoutParentheses(unary.get().operand.get().must());
        }
        let mut object = ConstPlace::zero();
        if let Some(kw) = written_self.downcast::<KeywordLiteralExpr>()
            && kw.keyword == TokenKind::KW_THIS
        {
            if !cpp_try!(self.this_place(&mut object, location)) {
                return Ok(false);
            }
        } else if e.op == TokenKind::OP_ARROW {
            let mut pointer = ConstValueDraft::zero();
            if !cpp_try!(self.rvalue(base, &mut pointer)) {
                return Ok(false);
            }
            if out.is_none() {
                return Ok(true);
            }
            if pointer.kind != ValueKind::Pointer {
                return Ok(self.fail(
                    location,
                    Message::new(c"a member access through a non-pointer"),
                ));
            }
            if pointer.root == RootKind::Null {
                if !self.c_static_initializer_
                    || (!self.analyzer_.c_explicit_extension_.get()
                        && match self.analyzer_.positions_.get() {
                            Some(positions) => !positions.allow_gnu_c_extension(
                                location,
                                c"forming a member offset from a null pointer is a GNU C extension",
                            )?,
                            None => false,
                        })
                {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a member access through a null pointer"),
                    ));
                }
                pointer.root = RootKind::AbsoluteAddress;
            }
            object = PlaceOf(&pointer, pointer.r#type().and_then(Type::element_type));
        } else if !cpp_try!(self.object_place(base, &mut object)) {
            return Ok(false);
        }
        if let Some(out) = out {
            *out = object;
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn member(
        &mut self,
        e: Node<'a, MemberExpr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let f = e.get().base_.facts.get().must();
        let loc = e.base_.location;
        let Some(entity) = f.entity.handle() else {
            return Ok(self.fail(
                loc,
                Message::new(c"a member access outside constant evaluation"),
            ));
        };
        let member_var = entity
            .downcast::<VariableEntity>()
            .filter(|variable| variable.member.get());
        let Some(member_var) = member_var else {
            return Ok(cpp_try!(self.member_object(e))
                && cpp_try!(self.entity_place(entity, f.r#type.get().must(), out, loc,)));
        };
        let mut p = ConstPlace::zero();
        if !cpp_try!(self.member_base(e, Some(&mut p))) {
            return Ok(false);
        }
        Ok(cpp_try!(self.through_naming(
            &mut p,
            self.analyzer_.member_naming_class(e.as_ptr().cast()),
            loc,
        )) && cpp_try!(self.member_place(&p, member_var, out, loc)))
    }

    pub(super) fn through_naming(
        &mut self,
        p: &mut ConstPlace<'a>,
        naming: *const ClassEntity,
        loc: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if naming.is_null() {
            return Ok(true);
        }
        let place_ty = p.r#type().must();
        let derived = place_ty.unqualified_type().class_entity();
        if derived.is_some_and(|c| ptr::eq(c, naming)) {
            return Ok(true);
        }
        if p.flags & kPastEnd != 0 {
            return Ok(self.fail(
                loc,
                Message::new(c"a base class of an object one past the end of an array"),
            ));
        }
        let Some(derived) = derived else {
            return Ok(self.fail(
                loc,
                Message::new(c"a conversion to a base class outside constant evaluation"),
            ));
        };
        let Some(base) = find_base_class(derived, naming) else {
            return Ok(self.fail(
                loc,
                Message::new(c"a conversion to a base class outside constant evaluation"),
            ));
        };
        self.adjust_to_base(p, base, loc)
    }

    #[inline(never)]
    pub(super) fn reference_cast(
        &mut self,
        e: Node<'a, Expr>,
        operand: Node<'a, Expr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let f = e.get().facts.get().must();
        let f_type = f.r#type.get().must();
        let loc = e.location;
        let form = if let Some(cast_expr) = e.downcast::<CastExpr>() {
            cast_expr.cast
        } else {
            TokenKind::OP_LPAREN
        };
        if (form == TokenKind::KW_REINTERPET_CAST && !self.folding_)
            || form == TokenKind::KW_DYNAMIC_CAST
        {
            return Ok(self.fail(
                loc,
                Message::new(c"a reinterpret_cast or dynamic_cast in a constant expression"),
            ));
        }
        let of = WithoutParentheses(operand).get().facts.get().must();
        let binding = of.conversion.borrow();
        if f.flags() & kReferenceCast != 0
            && (operand.kind == ExprKind::BracedInit
                || binding.is_some_and(|b| {
                    b.form == ConversionForm::Reference
                        && (!b.constructor.is_null()
                            || b.temporary
                            || b.second == ValueConversion::DerivedToBase)
                }))
        {
            return self.bind(operand, binding, f.target().must(), out);
        }
        if !cpp_try!(self.object_place(operand, out)) {
            return Ok(false);
        }
        if form == TokenKind::KW_REINTERPET_CAST
            && (out.flags & kInvalidView != 0
                || !ptr::eq(
                    out.r#type().must().unqualified_type(),
                    f_type.unqualified_type(),
                ))
        {
            let Some(root) = cpp_try!(self.root_type(out, loc)) else {
                return Ok(false);
            };
            out.flags = if cpp_try!(self.holds(root, out.offset, f_type, 0)) {
                out.flags & !kInvalidView
            } else {
                out.flags | kInvalidView
            };
        }
        if f.flags() & kBaseCast != 0 {
            if !cpp_try!(self.adjust_to_base(
                out,
                f_type.unqualified_type().class_entity().must(),
                loc,
            )) {
                return Ok(false);
            }
            out.set_type(Some(f_type));
            return Ok(true);
        }
        if f.flags() & kDerivedCast != 0 {
            return self.adjust_to_derived(
                out,
                f_type.unqualified_type().class_entity().must(),
                f_type,
                loc,
            );
        }
        out.set_type(Some(f_type));
        Ok(true)
    }

    #[inline(never)]
    pub(crate) fn binds_temporary(
        expr: Node<'a, Expr>,
        c: Option<&'a Conversion>,
    ) -> Result<bool, AnalyzerFailure> {
        if ConversionFunction(c) {
            let ty = c
                .must()
                .constructor
                .borrow()
                .must()
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            return Ok(!ty.is_reference());
        }
        if let Some(c) = c
            && (!c.constructor.is_null() || (c.form == ConversionForm::Reference && c.temporary))
        {
            return Ok(true);
        }
        let mut work = SmallList::<ExprNode<'a>, 16>::new();
        cpp_try!(work.push(ExprNode(expr)));
        while let Some(&ExprNode(next)) = work.last() {
            let e = WithoutParentheses(next);
            work.truncate(work.len() - 1);
            let Some(f) = e.get().facts.get() else {
                continue;
            };
            let Some(f_type) = f.r#type.get() else {
                continue;
            };
            if f.category() == ValueCategory::PRValue {
                if f_type.kind != TypeKind::Function && f.flags() & kUserConverted == 0 {
                    return Ok(true);
                }
                continue;
            }
            if f.flags() & (kOperatorCall | kUserConverted | kUserLiteral) != 0 {
                continue;
            }
            if let Some(member) = e.downcast::<MemberExpr>()
                && member.op == TokenKind::OP_DOT
                && let Some(variable) = f.entity.get_as::<VariableEntity>()
                && variable.member.get()
                && !variable.base.r#type.get().must().is_reference()
            {
                let base = member.get().base.node().must();
                cpp_try!(work.push(ExprNode(base)));
            } else if let Some(subscript) = e.downcast::<SubscriptExpr>() {
                let array = if f.flags() & kCommuted != 0 {
                    subscript.get().index.get().must()
                } else {
                    subscript.get().base.get().must()
                };
                if array
                    .get()
                    .facts
                    .get()
                    .and_then(|af| af.r#type.get())
                    .is_some_and(|ty| ty.kind == TypeKind::Array)
                {
                    cpp_try!(work.push(ExprNode(array)));
                }
            } else if f.flags() & kReferenceCast != 0 {
                if let Some(cast_expr) = e.downcast::<CastExpr>() {
                    let operand = cast_expr.get().operand.get().must();
                    cpp_try!(work.push(ExprNode(operand)));
                } else if let Some(cast) = e.downcast::<FunctionalCastExpr>() {
                    if let Some(braced) = cast.get().braced.get() {
                        cpp_try!(work.push(ExprNode(braced.upcast())));
                    } else if cast.arguments.len() == 1 {
                        let argument = cast.get().arguments.as_slice()[0].get().must();
                        cpp_try!(work.push(ExprNode(argument)));
                    }
                }
            } else if let Some(choice) = e.downcast::<ConditionalExpr>() {
                let then_expr = choice
                    .get()
                    .then_expr
                    .get()
                    .unwrap_or_else(|| choice.get().condition.get().must());
                let else_expr = choice.get().else_expr.get().must();
                cpp_try!(work.push(ExprNode(then_expr)));
                cpp_try!(work.push(ExprNode(else_expr)));
            } else if let Some(binary) = e.downcast::<BinaryExpr>() {
                if binary.op == TokenKind::OP_COMMA {
                    let right = binary.get().right.get().must();
                    cpp_try!(work.push(ExprNode(right)));
                } else if binary.op == TokenKind::OP_DOTSTAR {
                    let left = binary.get().left.get().must();
                    cpp_try!(work.push(ExprNode(left)));
                }
            }
        }
        Ok(false)
    }

    #[inline(never)]
    pub(super) fn bind(
        &mut self,
        expr: Node<'a, Expr>,
        c: Option<&'a Conversion>,
        reference: &'a Type,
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
        let referenced = if reference.is_reference() {
            reference.element_type().must()
        } else {
            reference
        };
        if let Some(list) = e.downcast::<BracedInitList>()
            && f.flags() & kInitializerList != 0
            && self
                .analyzer_
                .initializer_list_element(Some(referenced))
                .is_some()
        {
            return Ok(
                cpp_try!(self.new_object(referenced, out, loc, ObjectStorage::Complete))
                    && cpp_try!(self.list_object(
                        referenced.unqualified_type().class_entity().must(),
                        out,
                        list,
                        loc,
                    )),
            );
        }
        if ConversionFunction(c) {
            let conversion = c.must();
            let function = conversion.constructor.borrow().must();
            let returned = function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            let mut r = ConstEvalResult::zero();
            if returned.is_reference() {
                if !cpp_try!(self.conversion_call(e, f, function, &mut r)) {
                    return Ok(false);
                }
                *out = r.place;
                if conversion
                    .after
                    .borrow()
                    .is_some_and(|after| after.second == ValueConversion::DerivedToBase)
                {
                    return self.adjust_to_base(
                        out,
                        referenced.unqualified_type().class_entity().must(),
                        loc,
                    );
                }
                return Ok(true);
            }
            let returned_is_class = returned.unqualified_type().class_entity().is_some();
            if !cpp_try!(self.new_object(
                if returned_is_class {
                    returned
                } else {
                    referenced
                },
                out,
                loc,
                ObjectStorage::Temporary,
            )) {
                return Ok(false);
            }
            if returned_is_class {
                r.target = Some(*out);
                if !cpp_try!(self.conversion_call(e, f, function, &mut r)) {
                    return Ok(false);
                }
                cpp_try!(self.register_temporary(out, loc));
                if conversion
                    .after
                    .borrow()
                    .is_some_and(|after| after.second == ValueConversion::DerivedToBase)
                {
                    return self.adjust_to_base(
                        out,
                        referenced.unqualified_type().class_entity().must(),
                        loc,
                    );
                }
                return Ok(true);
            }
            if !cpp_try!(self.conversion_call(e, f, function, &mut r))
                || !cpp_try!(self.convert_scalar(&mut r.value, referenced, loc))
            {
                return Ok(false);
            }
            return self.write(out, &r.value, loc);
        }
        if let Some(conversion) = c
            && let Some(ctor) = conversion.constructor.borrow()
        {
            if !cpp_try!(self.new_object(
                conversion.result.borrow().must(),
                out,
                loc,
                ObjectStorage::Temporary,
            )) {
                return Ok(false);
            }
            let arg = Argument {
                expr: Some(expr),
                conversion: conversion.argument.borrow(),
                bound: false,
                place: ConstPlace::zero(),
                valued: false,
                value: ConstValueDraft::zero(),
            };
            if !cpp_try!(self.run_constructor(ctor, out, &[arg], loc)) {
                return Ok(false);
            }
            cpp_try!(self.register_temporary(out, loc));
            return Ok(true);
        }
        if let Some(conversion) = c
            && conversion.form == ConversionForm::Reference
            && conversion.temporary
        {
            let object = conversion.result.borrow().unwrap_or(referenced);
            let mut v = ConstValueDraft::zero();
            if !cpp_try!(self.rvalue(e, &mut v))
                || !cpp_try!(self.convert_scalar(&mut v, object, loc))
                || !cpp_try!(self.new_object(object, out, loc, ObjectStorage::Complete))
            {
                return Ok(false);
            }
            return self.write(out, &v, loc);
        }
        if f.category() == ValueCategory::PRValue
            && (f_type.kind == TypeKind::Array
                || f_type.unqualified_type().class_entity().is_some())
        {
            if !cpp_try!(self.temporary(e, out)) {
                return Ok(false);
            }
            if c.is_some_and(|conversion| conversion.second == ValueConversion::DerivedToBase) {
                return self.adjust_to_base(
                    out,
                    referenced.unqualified_type().class_entity().must(),
                    loc,
                );
            }
            return Ok(true);
        }
        if f.category() == ValueCategory::PRValue && f_type.kind != TypeKind::Function {
            let mut v = ConstValueDraft::zero();
            if !cpp_try!(self.rvalue(e, &mut v))
                || !cpp_try!(self.convert_scalar(&mut v, referenced, loc))
                || !cpp_try!(self.new_object(referenced, out, loc, ObjectStorage::Complete))
            {
                return Ok(false);
            }
            return self.write(out, &v, loc);
        }
        if !cpp_try!(self.glvalue(e, out)) {
            return Ok(false);
        }
        if c.is_some_and(|conversion| conversion.second == ValueConversion::DerivedToBase) {
            return self.adjust_to_base(
                out,
                referenced.unqualified_type().class_entity().must(),
                loc,
            );
        }
        Ok(true)
    }
}

fn LeadingZeros(value: WideBits, width: u32) -> u32 {
    if value == 0 {
        return width;
    }
    let high = (value >> 64) as u64;
    if high != 0 {
        high.leading_zeros() - (128 - width)
    } else {
        (value as u64).leading_zeros() + width - 64
    }
}

fn TrailingZeros(value: WideBits, width: u32) -> u32 {
    if value == 0 {
        return width;
    }
    let low = value as u64;
    if low != 0 {
        low.trailing_zeros()
    } else {
        64 + ((value >> 64) as u64).trailing_zeros()
    }
}

fn CountOnes(value: WideBits) -> u32 {
    ((value >> 64) as u64).count_ones() + (value as u64).count_ones()
}

#[derive(Clone, Copy)]
struct ExactInteger {
    negative: bool,
    low: WideBits,
    high: WideBits,
}

#[path = "constant_expressions/builtins.rs"]
mod builtins;
#[path = "constant_expressions/conversions.rs"]
mod conversions;
#[path = "constant_expressions/operators.rs"]
mod operators;
use builtins::{ExactOf, ExactProduct, ExactSum, MagnitudeLess, StdcBitValue};
