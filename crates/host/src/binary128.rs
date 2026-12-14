//! Linux AArch64 libc and compiler runtime binary128 calls.
//! Rust cannot name C long double on stable. AAPCS64 passes and returns it in
//! a single Q register. Keep all register transfers within this boundary.

pub use super::host_float::{
    DoubleFormat as ExtendedFormat, format_payload, scan_double_with_end as scan_double_value,
    scan_float_with_end as scan_float_value,
};
use std::arch::asm;
use std::ffi::{CStr, c_int};

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub low: u64,
    pub high: u64,
}

// All calls below are AAPCS64. x20 is preserved by the callee. Only the
// named register inputs and the 16-byte output are live across the call.
macro_rules! quad {
    ($code:literal, $($args:tt)*) => {{
        let mut result = Quad {low:0, high:0};
        // SAFETY: each invocation supplies the runtime function's exact
        // register arguments. The store initializes one live exclusive Quad.
        // Calls may touch the stack and clobber all C caller-saved registers.
        unsafe { asm!($code, "str q0, [x20]", in("x20") &mut result, $($args)* clobber_abi("C")); }
        result
    }};
}

macro_rules! unary {
    ($name:ident, $code:literal) => {
        pub fn $name(self) -> Self {
            quad!($code, in("x9") &self,)
        }
    }
}
macro_rules! binary {
    ($name:ident, $code:literal) => {
        pub fn $name(self, rhs:Self) -> Self {
            quad!($code, in("x9") &self, in("x10") &rhs,)
        }
    }
}

impl Quad {
    pub fn from_float(value: f32) -> Self {
        quad!("bl __extendsftf2", in("v0") value,)
    }
    pub fn from_double(value: f64) -> Self {
        quad!("bl __extenddftf2", in("v0") value,)
    }
    pub fn from_signed(value: i64) -> Self {
        quad!("bl __floatditf", in("x0") value,)
    }
    pub fn from_unsigned(value: u64) -> Self {
        quad!("bl __floatunditf", in("x0") value,)
    }
    pub fn from_signed128(value: i128) -> Self {
        quad!("bl __floattitf", in("x0") value as u64, in("x1") (value >> 64) as u64,)
    }
    pub fn to_double(self) -> f64 {
        let value;
        // SAFETY: __trunctfdf2 reads q0 from one initialized Quad and returns d0.
        unsafe {
            asm!("ldr q0, [x9]", "bl __trunctfdf2", in("x9") &self, lateout("v0") value, clobber_abi("C"));
        }
        value
    }
    pub fn to_float(self) -> f32 {
        let value;
        // SAFETY: __trunctfsf2 reads q0 from one initialized Quad and returns s0.
        unsafe {
            asm!("ldr q0, [x9]", "bl __trunctfsf2", in("x9") &self, lateout("v0") value, clobber_abi("C"));
        }
        value
    }
    pub fn to_signed(self) -> i64 {
        let value;
        // SAFETY: __fixtfdi reads q0 from one initialized Quad and returns x0.
        unsafe {
            asm!("ldr q0, [x9]", "bl __fixtfdi", in("x9") &self, lateout("x0") value, clobber_abi("C"));
        }
        value
    }
    pub fn to_unsigned(self) -> u64 {
        let value;
        // SAFETY: __fixunstfdi reads q0 from one initialized Quad and returns x0.
        unsafe {
            asm!("ldr q0, [x9]", "bl __fixunstfdi", in("x9") &self, lateout("x0") value, clobber_abi("C"));
        }
        value
    }
    unary!(sin, "ldr q0, [x9]\nbl sinl");
    unary!(floor, "ldr q0, [x9]\nbl floorl");
    unary!(trunc, "ldr q0, [x9]\nbl truncl");
    unary!(nearby_int, "ldr q0, [x9]\nbl nearbyintl");
    binary!(add_extended, "ldr q0, [x9]\nldr q1, [x10]\nbl __addtf3");
    binary!(sub_extended, "ldr q0, [x9]\nldr q1, [x10]\nbl __subtf3");
    binary!(mul_extended, "ldr q0, [x9]\nldr q1, [x10]\nbl __multf3");
    binary!(copy_sign, "ldr q0, [x9]\nldr q1, [x10]\nbl copysignl");
    binary!(maximum, "ldr q0, [x9]\nldr q1, [x10]\nbl fmaxl");
    binary!(minimum, "ldr q0, [x9]\nldr q1, [x10]\nbl fminl");

    pub fn frexp(self, exponent: &mut i32) -> Self {
        quad!("ldr q0, [x9]\nbl frexpl", in("x9") &self, in("x0") exponent,)
    }
    pub fn ldexp(self, exponent: i32) -> Self {
        quad!("ldr q0, [x9]\nbl ldexpl", in("x9") &self, in("x0") exponent,)
    }
}

pub fn scan_long_double(text: &CStr) -> (Quad, usize) {
    let mut end = std::ptr::null_mut::<std::ffi::c_char>();
    let value = quad!("bl strtold", in("x0") text.as_ptr(), in("x1") &mut end,);
    (value, end.addr() - text.as_ptr().addr())
}

pub fn format_double_hex(buffer: &mut [u8; 64], value: f64) -> usize {
    super::host_float::format_double(buffer, value, ExtendedFormat::Hex)
}

fn render(buffer: &mut [u8; 64], value: Quad, format: &CStr, digits: c_int) -> usize {
    let len: usize;
    // SAFETY: these private formats take one long double (q0) and optionally
    // precision (w3). x0 and x1 name the entire writable buffer, x2 a static
    // terminated format. snprintf returns its character count in w0.
    unsafe {
        asm!("ldr q0, [x9]", "bl snprintf", in("x9") &value,
        inlateout("x0") buffer.as_mut_ptr()=>len, in("x1") buffer.len(),
        in("x2") format.as_ptr(), in("x3") digits, clobber_abi("C"));
    }
    let len = len as i32;
    assert!(len >= 0 && (len as usize) < buffer.len());
    len as usize
}

pub fn format_extended(buffer: &mut [u8; 64], value: Quad, format: ExtendedFormat) -> usize {
    let fmt = match format {
        ExtendedFormat::Hex => c"%La",
        ExtendedFormat::Decimal20 => c"%.20Lg",
        ExtendedFormat::Decimal21 => c"%.21Lg",
    };
    render(buffer, value, fmt, 0)
}

pub fn format_extended_precision(buffer: &mut [u8; 64], value: Quad, digits: c_int) -> usize {
    render(buffer, value, c"%.*Lg", digits)
}
