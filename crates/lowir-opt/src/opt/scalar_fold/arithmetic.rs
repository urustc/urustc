use super::function_ir_h::literal_value;
use super::lowir_instruction_h::{Constant, Instruction, Literal, Value, kNoId};
use super::lowir_literals_cpp::{float_literal, float_value};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Type, TypeKind, UnaryOp, ValueKind,
};
use super::lowir_types_h::{Opcode, VectorOp, inverted, storage_bytes};
use super::scalar_fold_h::literal_constant;
#[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
use super::{
    binary128_h::Bits,
    extended_float_h::{CalculateExtended80, CalculateIeeeFloat, RoundExtended80},
    lowir_literals_h::integer_as_float,
};
use crate::compat::BadAlloc;
use crate::compat::long_double::LongDouble;
use std::cmp::Ordering;

type u128_ = u128;
type s128 = i128;

fn to_u128(bits: Literal) -> u128_ {
    ((bits.high as u128_) << 64) | bits.low as u128_
}
fn from_u128(value: u128_) -> Literal {
    Literal {
        low: value as u64,
        high: (value >> 64) as u64,
    }
}
fn width_of(r#type: Type) -> u32 {
    match r#type.kind() {
        TypeKind::I1 => 1,
        TypeKind::I8 | TypeKind::U8 => 8,
        TypeKind::I16 | TypeKind::U16 => 16,
        TypeKind::I32 | TypeKind::U32 => 32,
        TypeKind::I64 => 64,
        TypeKind::Ptr => 8 * r#type.pointer_bytes(),
        TypeKind::I128 => 128,
        _ => 0,
    }
}
fn is_signed(r#type: Type) -> bool {
    matches!(
        r#type.kind(),
        TypeKind::I8
            | TypeKind::I16
            | TypeKind::I32
            | TypeKind::I64
            | TypeKind::I128
            | TypeKind::Ptr
    )
}
fn mask_of(width: u32) -> u128_ {
    if width >= 128 {
        !0u128
    } else {
        (1u128 << width) - 1
    }
}
fn extend(mut value: u128_, width: u32, sign: bool) -> u128_ {
    if width >= 128 {
        return value;
    }
    value &= mask_of(width);
    if sign && width > 0 && ((value >> (width - 1)) & 1) != 0 {
        value |= !mask_of(width);
    }
    value
}
fn raw_integer(c: &Constant, out: &mut u128_) -> bool {
    if c.kind != ValueKind::Integer {
        return false;
    }
    *out = to_u128(c.bits);
    true
}
fn float_of(c: &Constant, _kind: TypeKind) -> Result<LongDouble, BadAlloc> {
    if c.kind == ValueKind::Float {
        return float_value(c.float_kind, &c.bits);
    }
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    return float_value(
        TypeKind::F80,
        &crate::compat::cpp_try!(integer_as_float(TypeKind::F80, &c.bits, false)),
    );
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    Ok(LongDouble::from_signed128(to_u128(c.bits) as s128))
}
fn float_constant(kind: TypeKind, value: LongDouble) -> Result<Constant, BadAlloc> {
    Ok(Constant {
        kind: ValueKind::Float,
        float_kind: kind,
        bits: crate::compat::cpp_try!(float_literal(kind, value)),
    })
}
fn round_to(kind: TypeKind, value: LongDouble) -> Result<LongDouble, BadAlloc> {
    if kind == TypeKind::F32 {
        return Ok(LongDouble::from_float(value.to_float()));
    }
    if kind == TypeKind::F64 {
        return Ok(LongDouble::from_double(value.to_double()));
    }
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    let value = LongDouble::from_bits(crate::compat::cpp_try!(RoundExtended80(value.bits())));
    Ok(value)
}
// Rust expresses the C++ precision template's casts and arithmetic with a
// private trait. Each monomorphization performs the original single operation
// and volatile store/read in T before conversion to the existing x87 carrier.
trait FloatPrecision: Copy {
    fn from_extended(value: LongDouble) -> Self;
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    fn calculate_ieee(operation: u8, left: Self, right: Self) -> Bits;
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    fn into_extended(self) -> LongDouble;
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    fn add(self, rhs: Self) -> Self;
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    fn sub(self, rhs: Self) -> Self;
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    fn mul(self, rhs: Self) -> Self;
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    fn div(self, rhs: Self) -> Self;
}
macro_rules! ieee_precision {
    ($ty:ty, $to:ident, $from:ident) => {
        impl FloatPrecision for $ty {
            fn from_extended(value: LongDouble) -> Self {
                value.$to()
            }
            #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
            fn calculate_ieee(operation: u8, left: Self, right: Self) -> Bits {
                CalculateIeeeFloat(operation, left, right)
            }
            #[cfg(not(any(
                target_os = "wasi",
                all(target_arch = "aarch64", target_os = "linux")
            )))]
            fn into_extended(self) -> LongDouble {
                LongDouble::$from(self)
            }
            #[cfg(not(any(
                target_os = "wasi",
                all(target_arch = "aarch64", target_os = "linux")
            )))]
            fn add(self, rhs: Self) -> Self {
                self + rhs
            }
            #[cfg(not(any(
                target_os = "wasi",
                all(target_arch = "aarch64", target_os = "linux")
            )))]
            fn sub(self, rhs: Self) -> Self {
                self - rhs
            }
            #[cfg(not(any(
                target_os = "wasi",
                all(target_arch = "aarch64", target_os = "linux")
            )))]
            fn mul(self, rhs: Self) -> Self {
                self * rhs
            }
            #[cfg(not(any(
                target_os = "wasi",
                all(target_arch = "aarch64", target_os = "linux")
            )))]
            fn div(self, rhs: Self) -> Self {
                self / rhs
            }
        }
    };
}
ieee_precision!(f32, to_float, from_float);
ieee_precision!(f64, to_double, from_double);
#[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
impl FloatPrecision for LongDouble {
    fn from_extended(value: LongDouble) -> Self {
        value
    }
    fn into_extended(self) -> LongDouble {
        self
    }
    fn add(self, rhs: Self) -> Self {
        LongDouble::add_extended(self, rhs)
    }
    fn sub(self, rhs: Self) -> Self {
        LongDouble::sub_extended(self, rhs)
    }
    fn mul(self, rhs: Self) -> Self {
        LongDouble::mul_extended(self, rhs)
    }
    fn div(self, rhs: Self) -> Self {
        LongDouble::div_extended(self, rhs)
    }
}
fn fold_float_binary_in_precision<T: FloatPrecision>(
    op: BinaryOp,
    kind: TypeKind,
    a: LongDouble,
    b: LongDouble,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    let x = T::from_extended(a);
    let y = T::from_extended(b);
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    {
        let operation = match op {
            BinaryOp::Add => b'+',
            BinaryOp::Sub => b'-',
            BinaryOp::Mul => b'*',
            BinaryOp::Div => b'/',
            _ => return Ok(false),
        };
        let value = LongDouble::from_bits(T::calculate_ieee(operation, x, y));
        *out = crate::compat::cpp_try!(float_constant(kind, value));
    }
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    {
        let value = match op {
            BinaryOp::Add => x.add(y),
            BinaryOp::Sub => x.sub(y),
            BinaryOp::Mul => x.mul(y),
            BinaryOp::Div => x.div(y),
            _ => return Ok(false),
        };
        // The source's `volatile T r`: the result is stored at T's own width
        // and read back, opaque to the compiler, before it widens again.
        let r = std::hint::black_box(value);
        *out = crate::compat::cpp_try!(float_constant(kind, r.into_extended()));
    }
    Ok(true)
}
fn fold_float_binary(
    op: BinaryOp,
    kind: TypeKind,
    a: LongDouble,
    b: LongDouble,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    if kind == TypeKind::F32 {
        return fold_float_binary_in_precision::<f32>(op, kind, a, b, out);
    }
    if kind == TypeKind::F64 {
        return fold_float_binary_in_precision::<f64>(op, kind, a, b, out);
    }
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    {
        let operation = match op {
            BinaryOp::Add => b'+',
            BinaryOp::Sub => b'-',
            BinaryOp::Mul => b'*',
            BinaryOp::Div => b'/',
            _ => return Ok(false),
        };
        let value = LongDouble::from_bits(crate::compat::cpp_try!(CalculateExtended80(
            operation,
            a.bits(),
            b.bits()
        )));
        *out = crate::compat::cpp_try!(float_constant(kind, value));
        Ok(true)
    }
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    fold_float_binary_in_precision::<LongDouble>(op, kind, a, b, out)
}
fn byte_swap(value: u128_, width: u32) -> u128_ {
    let mut r = 0;
    for i in 0..width / 8 {
        r = (r << 8) | ((value >> (8 * i)) & 0xff);
    }
    r
}

#[inline]
pub fn normalize_integer(r#type: Type, bits: Literal) -> Literal {
    let width = width_of(r#type);
    if width == 0 {
        return bits;
    }
    if width <= 64 {
        let shift = 64 - width;
        let aligned = bits.low << shift;
        if is_signed(r#type) {
            let low = (aligned as i64) >> shift;
            return Literal {
                low: low as u64,
                high: (low >> 63) as u64,
            };
        }
        return Literal {
            low: aligned >> shift,
            high: 0,
        };
    }
    from_u128(extend(to_u128(bits), width, is_signed(r#type)))
}
pub fn integer_of(r#type: Type, c: &Constant, out: &mut Literal) -> bool {
    if c.kind != ValueKind::Integer {
        return false;
    }
    *out = normalize_integer(r#type, c.bits);
    true
}
pub fn integer_constant(r#type: Type, bits: Literal) -> Constant {
    Constant {
        kind: ValueKind::Integer,
        float_kind: TypeKind::Void,
        bits: normalize_integer(r#type, bits),
    }
}
pub fn truth_constant(value: bool) -> Constant {
    let bits = Literal {
        low: if value { 1 } else { 0 },
        high: 0,
    };
    integer_constant(Type::scalar(TypeKind::I64), bits)
}
fn fold_sqrt(r#type: Type, a: &Constant, out: &mut Constant) -> bool {
    *out = *a;
    if r#type.kind() == TypeKind::F32 {
        let bits = a.bits.low as u32;
        let x = f32::from_bits(bits);
        if !matches!(
            x.partial_cmp(&0.0),
            Some(std::cmp::Ordering::Equal | std::cmp::Ordering::Greater)
        ) {
            return false;
        }
        let r = x.sqrt();
        let result = r.to_bits();
        out.bits.low = result as u64;
        return true;
    }
    let x = f64::from_bits(a.bits.low);
    if !matches!(
        x.partial_cmp(&0.0),
        Some(std::cmp::Ordering::Equal | std::cmp::Ordering::Greater)
    ) {
        return false;
    }
    let r = x.sqrt();
    out.bits.low = r.to_bits();
    true
}
// A NaN stays for the target, whose result need not be the host's.
fn fold_rounding(op: UnaryOp, r#type: Type, a: &Constant, out: &mut Constant) -> bool {
    macro_rules! rounded {
        ($x:expr) => {
            match op {
                UnaryOp::Floor => $x.floor(),
                UnaryOp::Ceil => $x.ceil(),
                UnaryOp::Truncate => $x.trunc(),
                _ => $x.round_ties_even(),
            }
        };
    }
    let bits = match r#type.kind() {
        TypeKind::F32 => {
            let x = f32::from_bits(a.bits.low as u32);
            (!x.is_nan()).then(|| u64::from(rounded!(x).to_bits()))
        }
        TypeKind::F64 => {
            let x = f64::from_bits(a.bits.low);
            (!x.is_nan()).then(|| rounded!(x).to_bits())
        }
        _ => None,
    };
    let Some(low) = bits else {
        return false;
    };
    *out = *a;
    out.bits.low = low;
    true
}
pub fn fold_unary(op: UnaryOp, r#type: Type, a: &Constant, out: &mut Constant) -> bool {
    if op == UnaryOp::IsConstant && r#type.is_integer() {
        *out = integer_constant(r#type, Literal { low: 1, high: 0 });
        return true;
    }
    if r#type.is_float() {
        if a.kind != ValueKind::Float || a.float_kind != r#type.kind() {
            return false;
        }
        if op == UnaryOp::Sqrt {
            return fold_sqrt(r#type, a, out);
        }
        if op.rounds() {
            return fold_rounding(op, r#type, a, out);
        }
        if op != UnaryOp::Neg {
            return false;
        }
        *out = *a;
        if r#type.kind() == TypeKind::F32 {
            out.bits.low ^= 0x80000000;
        } else if r#type.kind() == TypeKind::F64 {
            out.bits.low ^= 0x8000000000000000;
        } else {
            out.bits.high ^= 0x8000;
        }
        return true;
    }
    let width = width_of(r#type);
    let mut x = 0;
    if width == 0 || !raw_integer(a, &mut x) {
        return false;
    }
    x = extend(x, width, is_signed(r#type));

    let r = match op {
        UnaryOp::Neg => 0u128.wrapping_sub(x),
        UnaryOp::Not => {
            if (x & mask_of(width)) == 0 {
                1
            } else {
                0
            }
        }
        UnaryOp::BitNot => !x,
        UnaryOp::ByteSwap => {
            if width != 16 && width != 32 && width != 64 {
                return false;
            }
            byte_swap(x, width)
        }
        UnaryOp::CountOnes => {
            if width != 32 && width != 64 {
                return false;
            }
            let mut bits = x & mask_of(width);
            let mut n = 0;
            while bits != 0 {
                bits &= bits - 1;
                n += 1;
            }
            n
        }
        UnaryOp::CountTrailingZeros | UnaryOp::CountLeadingZeros => {
            let bits = x & mask_of(width);
            if (width != 32 && width != 64) || bits == 0 {
                return false;
            }
            let mut n = 0;
            if op == UnaryOp::CountTrailingZeros {
                while ((bits >> n) & 1) == 0 {
                    n += 1;
                }
            } else {
                while ((bits >> (width - 1 - n)) & 1) == 0 {
                    n += 1;
                }
            }
            n as u128_
        }
        _ => return false,
    };
    *out = integer_constant(r#type, from_u128(r));
    true
}
pub fn fold_binary(
    op: BinaryOp,
    r#type: Type,
    a: &Constant,
    b: &Constant,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    if LongDouble::PRECISION == 53 && r#type.kind() == TypeKind::F80 {
        return Ok(false);
    }
    if r#type.is_float() {
        return fold_float_binary(
            op,
            r#type.kind(),
            crate::compat::cpp_try!(float_of(a, r#type.kind())),
            crate::compat::cpp_try!(float_of(b, r#type.kind())),
            out,
        );
    }
    let width = width_of(r#type);
    let (mut x, mut y) = (0, 0);
    if width == 0 || width == 1 || !raw_integer(a, &mut x) || !raw_integer(b, &mut y) {
        return Ok(false);
    }
    let sign = is_signed(r#type);
    let (sx, sy) = (extend(x, width, true), extend(y, width, true));
    let (ux, uy) = (x & mask_of(width), y & mask_of(width));
    let min = 1u128 << (width - 1);

    let r = match op {
        BinaryOp::Add => x.wrapping_add(y),
        BinaryOp::Sub => x.wrapping_sub(y),
        BinaryOp::Mul => x.wrapping_mul(y),
        BinaryOp::And => x & y,
        BinaryOp::Or => x | y,
        BinaryOp::Xor => x ^ y,
        BinaryOp::Div | BinaryOp::Mod => {
            if uy == 0 || (ux == min && uy == mask_of(width)) {
                return Ok(false);
            }
            if op == BinaryOp::Div {
                ((sx as s128) / (sy as s128)) as u128_
            } else {
                ((sx as s128) % (sy as s128)) as u128_
            }
        }
        BinaryOp::UDiv | BinaryOp::UMod => {
            if uy == 0 {
                return Ok(false);
            }
            if op == BinaryOp::UDiv {
                ux / uy
            } else {
                ux % uy
            }
        }
        BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr => {
            if uy >= width as u128_ {
                return Ok(false);
            }
            if op == BinaryOp::Shl {
                x << uy as u32
            } else if op == BinaryOp::UShr {
                ux >> uy as u32
            } else {
                ((sx as s128) >> uy as u32) as u128_
            }
        }
        _ => return Ok(false),
    };
    let _ = sign;
    *out = integer_constant(r#type, from_u128(r));
    Ok(true)
}
pub fn fold_compare(
    pred: ComparePredicate,
    r#type: Type,
    a: &Constant,
    b: &Constant,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    if LongDouble::PRECISION == 53 && r#type.kind() == TypeKind::F80 {
        return Ok(false);
    }
    if r#type.is_float() {
        let (x, y) = (
            crate::compat::cpp_try!(float_of(a, r#type.kind())),
            crate::compat::cpp_try!(float_of(b, r#type.kind())),
        );
        let r = match pred {
            ComparePredicate::Eq => x.compare(y) == Some(Ordering::Equal),
            ComparePredicate::Ne => x.compare(y) != Some(Ordering::Equal),
            ComparePredicate::Lt => x.compare(y) == Some(Ordering::Less),
            ComparePredicate::Le => matches!(x.compare(y), Some(Ordering::Less | Ordering::Equal)),
            ComparePredicate::Gt => x.compare(y) == Some(Ordering::Greater),
            ComparePredicate::Ge => {
                matches!(x.compare(y), Some(Ordering::Greater | Ordering::Equal))
            }
            _ => return Ok(false),
        };
        *out = truth_constant(r);
        return Ok(true);
    }
    let width = width_of(r#type);
    let (mut x, mut y) = (0, 0);
    if width == 0 || !raw_integer(a, &mut x) || !raw_integer(b, &mut y) {
        return Ok(false);
    }
    let sign = width > 1;
    let (sx, sy) = (
        extend(x, width, sign) as s128,
        extend(y, width, sign) as s128,
    );
    let (ux, uy) = (x & mask_of(width), y & mask_of(width));
    let r = match pred {
        ComparePredicate::Eq => ux == uy,
        ComparePredicate::Ne => ux != uy,
        ComparePredicate::Lt => sx < sy,
        ComparePredicate::Le => sx <= sy,
        ComparePredicate::Gt => sx > sy,
        ComparePredicate::Ge => sx >= sy,
        ComparePredicate::Ult => ux < uy,
        ComparePredicate::Ule => ux <= uy,
        ComparePredicate::Ugt => ux > uy,
        ComparePredicate::Uge => ux >= uy,
        _ => return Ok(false),
    };
    *out = truth_constant(r);
    Ok(true)
}
pub fn fold_convert(
    op: ConvertOp,
    to: Type,
    from: Type,
    a: &Constant,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    if LongDouble::PRECISION == 53 && (from.kind() == TypeKind::F80 || to.kind() == TypeKind::F80) {
        return Ok(false);
    }
    match op {
        ConvertOp::SExt | ConvertOp::ZExt | ConvertOp::Trunc => {
            let width = width_of(from);
            let mut x = 0;
            if width == 0 || width_of(to) == 0 || !raw_integer(a, &mut x) {
                return Ok(false);
            }
            x = extend(x, width, op == ConvertOp::SExt);
            if op == ConvertOp::ZExt {
                x &= mask_of(width);
            }
            *out = integer_constant(to, from_u128(x));
            return Ok(true);
        }
        ConvertOp::SIToFP | ConvertOp::UIToFP => {
            let width = width_of(from);
            let mut x = 0;
            if width == 0 || width > 64 || !to.is_float() || !raw_integer(a, &mut x) {
                return Ok(false);
            }
            let v = if op == ConvertOp::SIToFP {
                LongDouble::from_signed(extend(x, width, true) as u64 as i64)
            } else {
                LongDouble::from_unsigned((x & mask_of(width)) as u64)
            };
            let v = crate::compat::cpp_try!(round_to(to.kind(), v));
            *out = crate::compat::cpp_try!(float_constant(to.kind(), v));
            return Ok(true);
        }
        ConvertOp::FPToSI | ConvertOp::FPToUI => {
            let width = width_of(to);
            if width == 0 || width > 64 || a.kind != ValueKind::Float || !from.is_float() {
                return Ok(false);
            }
            let v = crate::compat::cpp_try!(float_of(a, from.kind())).trunc();
            if v.compare(v).is_none() {
                return Ok(false);
            }
            let limit = LongDouble::from_unsigned(1)
                .ldexp(width as i32 - if op == ConvertOp::FPToSI { 1 } else { 0 });
            let low = if op == ConvertOp::FPToSI {
                limit.negated()
            } else {
                LongDouble::from_unsigned(0)
            };
            if !(matches!(v.compare(low), Some(Ordering::Greater | Ordering::Equal))
                && v.compare(limit) == Some(Ordering::Less))
            {
                return Ok(false);
            }
            let r = if op == ConvertOp::FPToSI {
                v.to_signed() as s128 as u128_
            } else {
                v.to_unsigned() as u128_
            };
            *out = integer_constant(to, from_u128(r));
            return Ok(true);
        }
        ConvertOp::FPExt | ConvertOp::FPTrunc => {
            if !to.is_float() || !from.is_float() {
                return Ok(false);
            }
            let v = crate::compat::cpp_try!(float_of(a, from.kind()));
            let v = crate::compat::cpp_try!(round_to(to.kind(), v));
            *out = crate::compat::cpp_try!(float_constant(to.kind(), v));
            return Ok(true);
        }
        _ => (),
    }
    Ok(false)
}
pub fn fold_copy(r#type: Type, a: &Constant, out: &mut Constant) -> bool {
    if r#type.is_float() {
        if a.kind == ValueKind::Float && a.float_kind == r#type.kind() {
            *out = *a;
            return true;
        }
        if a.kind == ValueKind::Integer
            && (r#type.kind() == TypeKind::F32 || r#type.kind() == TypeKind::F64)
        {
            out.kind = ValueKind::Float;
            out.float_kind = r#type.kind();
            out.bits = Literal {
                low: if r#type.kind() == TypeKind::F32 {
                    a.bits.low & 0xffffffff
                } else {
                    a.bits.low
                },
                high: 0,
            };
            return true;
        }
        return false;
    }
    if width_of(r#type) == 0 {
        return false;
    }
    if a.kind == ValueKind::Integer
        || (a.kind == ValueKind::Float
            && ((a.float_kind == TypeKind::F32 && width_of(r#type) == 32)
                || (a.float_kind == TypeKind::F64 && r#type.kind() == TypeKind::I64)))
    {
        *out = integer_constant(r#type, a.bits);
        return true;
    }
    false
}
pub fn fold_numeric_index(body: &FunctionBody, inst: &Instruction, out: &mut Constant) -> bool {
    let mut offset = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    if !literal_constant(body, inst.ops[1], &mut offset) || offset.kind != ValueKind::Integer {
        return false;
    }
    let bits = body.literals[inst.ops[0].index as usize]
        .low
        .wrapping_add(offset.bits.low.wrapping_mul(storage_bytes(inst.r#type)));
    *out = integer_constant(body.pointer_type(), Literal { low: bits, high: 0 });
    true
}

pub fn fold_identical_phi(body: &FunctionBody, phi: &Instruction, out: &mut Value) -> bool {
    let mut same = Value::none();
    for k in (1..phi.extra_count).step_by(2) {
        let input = body.operands[phi.extra_first.wrapping_add(k) as usize];
        if input.is(ValueKind::Temp) && input.index == phi.result {
            continue;
        }
        if same.is(ValueKind::None) {
            same = input;
            continue;
        }
        if input == same {
            continue;
        }
        let mut a = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut b = a;
        if !literal_constant(body, input, &mut a)
            || !literal_constant(body, same, &mut b)
            || !same_constant(phi.r#type, &a, &b)
        {
            return false;
        }
    }
    if same.is(ValueKind::None) {
        return false;
    }
    *out = same;
    true
}

pub fn same_constant(r#type: Type, a: &Constant, b: &Constant) -> bool {
    if r#type.is_float() {
        if a.kind != ValueKind::Float || b.kind != ValueKind::Float || a.float_kind != b.float_kind
        {
            return false;
        }
        return a.bits.low == b.bits.low && a.bits.high == b.bits.high;
    }
    a.kind == ValueKind::Integer
        && b.kind == ValueKind::Integer
        && same_integer(r#type, a.bits, b.bits)
}
/// Whether two integer literals are one value of the type.
#[inline]
pub fn same_integer(r#type: Type, a: Literal, b: Literal) -> bool {
    let width = width_of(r#type);
    if (1..=64).contains(&width) {
        // They are when the bits that the type keeps agree.
        return (a.low ^ b.low) << (64 - width) == 0;
    }
    let (a, b) = (normalize_integer(r#type, a), normalize_integer(r#type, b));
    a.low == b.low && a.high == b.high
}
pub fn integer_bits(r#type: Type, c: &Constant, bits: &mut Literal) -> bool {
    !r#type.is_float() && width_of(r#type) != 0 && integer_of(r#type, c, bits)
}
#[inline]
pub fn is_integer(r#type: Type, c: &Constant, value: i64) -> bool {
    let width = width_of(r#type);
    if c.kind != ValueKind::Integer || width == 0 {
        return false;
    }
    // Two values are equal in a type when the bits that it keeps are.
    let differing = c.bits.low ^ value as u64;
    if width <= 64 {
        differing << (64 - width) == 0
    } else {
        differing == 0 && c.bits.high == (value >> 63) as u64
    }
}
pub fn is_all_ones(r#type: Type, c: &Constant) -> bool {
    let width = width_of(r#type);
    let mut x = 0;
    if width == 0 || !raw_integer(c, &mut x) {
        return false;
    }
    (x & mask_of(width)) == mask_of(width)
}

pub fn invert_float_predicate(predicate: ComparePredicate) -> ComparePredicate {
    match predicate {
        ComparePredicate::Lt => ComparePredicate::Uge,
        ComparePredicate::Le => ComparePredicate::Ugt,
        ComparePredicate::Gt => ComparePredicate::Ule,
        ComparePredicate::Ge => ComparePredicate::Ult,
        ComparePredicate::Ult => ComparePredicate::Ge,
        ComparePredicate::Ule => ComparePredicate::Gt,
        ComparePredicate::Ugt => ComparePredicate::Le,
        ComparePredicate::Uge => ComparePredicate::Lt,
        _ => inverted(predicate),
    }
}

pub fn magnitude_below_zero(body: &FunctionBody, compare: &Instruction) -> bool {
    let pred = ComparePredicate(compare.sub);
    let kind = compare.r#type.kind();
    if compare.op != Opcode::Compare
        || (kind != TypeKind::F32 && kind != TypeKind::F64)
        || (pred != ComparePredicate::Lt && pred != ComparePredicate::Gt)
    {
        return false;
    }
    let wide = kind == TypeKind::F64;
    let magnitude = compare.ops[if pred == ComparePredicate::Lt { 0 } else { 1 }];
    let zero = compare.ops[if pred == ComparePredicate::Lt { 1 } else { 0 }];
    if !zero.is(ValueKind::Float)
        || (body.literals[zero.index as usize].low & !(if wide { 1u64 << 63 } else { 1u64 << 31 }))
            != 0
    {
        return false;
    }
    let producer = |v: Value, op: Opcode, sub: u8| -> Option<&Instruction> {
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
        {
            return None;
        }
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        if def.op == op && def.sub == sub {
            Some(def)
        } else {
            None
        }
    };
    let vector = |v: Value, op: VectorOp| producer(v, Opcode::Vector, op.0);
    let scalar = vector(
        magnitude,
        if wide {
            VectorOp::Tof64
        } else {
            VectorOp::Tof32
        },
    );
    let lanes = match scalar {
        None => None,
        Some(scalar) => vector(
            scalar.ops[0],
            if wide {
                VectorOp::Maxpd
            } else {
                VectorOp::Maxps
            },
        ),
    };
    let Some(lanes) = lanes else {
        return false;
    };
    let from = if wide {
        VectorOp::Fromf64
    } else {
        VectorOp::Fromf32
    };
    let first = vector(lanes.ops[0], from);
    let second = vector(lanes.ops[1], from);
    let negates = |v: Value, of: Value| {
        let def = producer(v, Opcode::Unary, UnaryOp::Neg.0);
        def.is_some_and(|def| def.r#type == compare.r#type && def.ops[0] == of)
    };
    first.is_some_and(|first| {
        second.is_some_and(|second| {
            negates(first.ops[0], second.ops[0]) || negates(second.ops[0], first.ops[0])
        })
    })
}

#[inline(never)]
fn exact_reciprocal(body: &mut FunctionBody, id: u32) -> Result<bool, BadAlloc> {
    let inst = body.instructions[id as usize];
    let kind = inst.r#type.kind();
    if inst.sub != BinaryOp::Div.0
        || !inst.ops[1].is(ValueKind::Float)
        || inst.ops[1].float_kind != kind
    {
        return Ok(false);
    }
    let fraction = if kind == TypeKind::F32 { 23 } else { 52 };
    let top = if kind == TypeKind::F32 { 0xff } else { 0x7ff };
    let bits = body.literals[inst.ops[1].index as usize].low;
    let exponent = (bits >> fraction) & top;
    if (bits & ((1u64 << fraction) - 1)) != 0 || exponent == 0 || exponent >= top - 1 {
        return Ok(false);
    }
    let sign = bits & (1u64 << (fraction + if kind == TypeKind::F32 { 8 } else { 11 }));
    let inverse = Literal {
        low: sign | ((top - 1 - exponent) << fraction),
        high: 0,
    };
    body.instructions[id as usize].sub = BinaryOp::Mul.0;
    let value = crate::compat::cpp_try!(literal_value(body, ValueKind::Float, kind, inverse));
    body.instructions[id as usize].ops[1] = value;
    Ok(true)
}

#[inline(never)]
fn doubled(body: &mut FunctionBody, uses: &mut [u32], id: u32) -> bool {
    let kind = body.instructions[id as usize].r#type.kind();
    if body.instructions[id as usize].sub != BinaryOp::Mul.0 {
        return false;
    }
    let two = if kind == TypeKind::F32 {
        0x40000000
    } else {
        0x4000000000000000
    };
    for k in 0..2 {
        let inst = body.instructions[id as usize];
        if inst.ops[k].is(ValueKind::Float)
            && inst.ops[k].float_kind == kind
            && body.literals[inst.ops[k].index as usize].low == two
        {
            let x = inst.ops[1 - k];
            if x.is(ValueKind::Temp)
                && (x.index as usize) < uses.len()
                && uses[x.index as usize] != 0xffffffff
            {
                uses[x.index as usize] = uses[x.index as usize].wrapping_add(1);
            }
            body.instructions[id as usize].sub = BinaryOp::Add.0;
            body.instructions[id as usize].ops[k] = x;
            return true;
        }
    }
    false
}

// The source instruction reference is its stable body index. Reproject after
// literal growth, preserving alias identity without overlapping body borrows.
#[inline(always)]
pub fn cheaper_float_arithmetic(
    body: &mut FunctionBody,
    uses: &mut [u32],
    id: u32,
) -> Result<bool, BadAlloc> {
    let inst = &body.instructions[id as usize];
    let kind = inst.r#type.kind();
    if inst.op != Opcode::Binary || (kind != TypeKind::F32 && kind != TypeKind::F64) {
        return Ok(false);
    }
    if crate::compat::cpp_try!(exact_reciprocal(body, id)) {
        return Ok(true);
    }
    Ok(doubled(body, uses, id))
}

pub fn float_multiply_addend(
    body: &FunctionBody,
    uses: &[u32],
    multiply: &Instruction,
    addend: &mut Value,
) -> bool {
    let kind = multiply.r#type.kind();
    if (kind != TypeKind::F32 && kind != TypeKind::F64)
        || multiply.op != Opcode::Binary
        || multiply.sub != BinaryOp::Mul.0
        || multiply.next == kNoId
        || uses[multiply.result as usize] != 1
    {
        return false;
    }
    let sum = &body.instructions[multiply.next as usize];
    if sum.op != Opcode::Binary || sum.r#type != multiply.r#type || sum.sub != BinaryOp::Add.0 {
        return false;
    }
    let product = Value::temp(multiply.result);
    let left = sum.ops[0] == product;
    let right = sum.ops[1] == product;
    if left == right {
        return false;
    }
    *addend = sum.ops[usize::from(left)];
    true
}
