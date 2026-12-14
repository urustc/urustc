//! Host libc scalar scanning and formatting. Rust has no x87 long-double
//! type, so capture strtold's SysV return directly from st(0).
//! No compiler implementation code is linked or called.

#[cfg(not(target_os = "wasi"))]
use std::ffi::{CStr, c_char, c_int};

// SAFETY: These are the host libc strtof/strtod declarations, with their exact
// C ABI, alongside ldexp for two copied scalars. strtold is a symbol-only
// declaration used by assembly, never called
// through a Rust signature (which cannot represent its x87 return type).
#[cfg(not(target_os = "wasi"))]
unsafe extern "C" {
    fn strtof(text: *const c_char, end: *mut *mut c_char) -> f32;
    fn strtod(text: *const c_char, end: *mut *mut c_char) -> f64;
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    fn frexp(value: f64, exponent: *mut c_int) -> f64;
    fn ldexp(value: f64, exponent: c_int) -> f64;
    #[cfg(target_arch = "x86_64")]
    #[link_name = "strtold"]
    fn strtold_symbol();
}

#[cfg(not(target_os = "wasi"))]
pub fn scan_float(text: &CStr) -> f32 {
    // SAFETY: text owns a readable NUL-terminated view for the synchronous C
    // call; null end suppresses the output pointer. libc retains no borrow.
    unsafe { strtof(text.as_ptr(), std::ptr::null_mut()) }
}

#[cfg(not(target_os = "wasi"))]
pub fn scan_double(text: &CStr) -> f64 {
    // SAFETY: text remains live/NUL-terminated; null end is permitted by libc.
    // The returned scalar has the same IEEE double ABI as Rust f64.
    unsafe { strtod(text.as_ptr(), std::ptr::null_mut()) }
}

#[cfg(target_arch = "x86_64")]
pub fn scan_long_double(text: &CStr) -> [u8; 10] {
    let mut value = [0u8; 10];
    // SAFETY: SysV x86-64 passes text/end in rdi/rsi and returns long double
    // in st(0). libc preserves r12, which addresses exactly ten writable local
    // bytes; fstp writes all ten and pops the return value. The input CStr and
    // output allocation are disjoint/live through the call. clobber_abi lists
    // all caller-saved registers (including x87); asm may call/use the stack,
    // so neither nostack nor nomem is asserted. Rust provides call alignment.
    // No Rust reference or pointer is retained by libc or the assembly.
    unsafe {
        std::arch::asm!(
            "call {scanner}",
            "fstp tbyte ptr [r12]",
            scanner = sym strtold_symbol,
            in("rdi") text.as_ptr(),
            in("rsi") std::ptr::null_mut::<*mut c_char>(),
            in("r12") value.as_mut_ptr(),
            clobber_abi("C"),
        );
    }
    value
}

// The binary64 host representation uses the same libc scalar ABI but also
// consumes the stopping position. Keep the source's null end initialization,
// synchronous pointer update, and byte distance exactly.
#[cfg(not(target_os = "wasi"))]
#[inline]
pub fn scan_float_with_end(text: &CStr) -> (f32, usize) {
    let mut end = std::ptr::null_mut();
    // SAFETY: readable terminated input and a separate writable end slot.
    // libc sets the slot to a pointer into the input and retains neither.
    let value = unsafe { strtof(text.as_ptr(), &mut end) };
    (value, end.addr() - text.as_ptr().addr())
}

#[cfg(not(target_os = "wasi"))]
#[inline]
pub fn scan_double_with_end(text: &CStr) -> (f64, usize) {
    let mut end = std::ptr::null_mut();
    // SAFETY: readable terminated input and a separate writable end slot.
    // libc sets the slot to a pointer into the input and retains neither.
    let value = unsafe { strtod(text.as_ptr(), &mut end) };
    (value, end.addr() - text.as_ptr().addr())
}

#[cfg(not(target_os = "wasi"))]
#[inline]
pub fn scale_double(value: f64, exponent: c_int) -> f64 {
    // SAFETY: these copied scalars and the result have libc's double/int ABI.
    unsafe { ldexp(value, exponent) }
}

#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
pub fn split_double(value: f64, exponent: &mut i32) -> f64 {
    // SAFETY: frexp writes a single C int to the exclusive output and keeps no pointer.
    unsafe { frexp(value, exponent) }
}

#[cfg(not(target_os = "wasi"))]
#[derive(Clone, Copy)]
pub enum DoubleFormat {
    Hex,
    Decimal20,
    Decimal21,
}

#[cfg(not(target_os = "wasi"))]
#[inline]
pub fn format_double(buffer: &mut [u8; 64], value: f64, format: DoubleFormat) -> usize {
    let length = match format {
        DoubleFormat::Hex => crate::stdio::hexfloat(buffer, value),
        DoubleFormat::Decimal20 | DoubleFormat::Decimal21 => {
            let format = if matches!(format, DoubleFormat::Decimal20) {
                c"%.20g"
            } else {
                c"%.21g"
            };
            // SAFETY: the static format takes a double and the supplied
            // bound covers the disjoint writable array. Neither pointer
            // is retained by the call.
            unsafe {
                crate::stdio::snprintf(
                    buffer.as_mut_ptr().cast(),
                    buffer.len(),
                    format.as_ptr(),
                    value,
                )
            }
        }
    };
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

#[cfg(not(target_os = "wasi"))]
#[inline]
pub fn format_double_precision(buffer: &mut [u8; 64], value: f64, digits: c_int) -> usize {
    // SAFETY: the static format takes an int precision and double. The
    // output is a separately bounded writable array; no pointer is retained.
    let length = unsafe {
        crate::stdio::snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"%.*g".as_ptr(),
            digits,
            value,
        )
    };
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

#[cfg(not(target_os = "wasi"))]
#[inline]
pub fn format_payload(buffer: &mut [u8; 24], value: u64) -> usize {
    // SAFETY: the static format takes an unsigned long long and writes
    // within the supplied live output bound. The call retains no pointer.
    let length = unsafe {
        crate::stdio::snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"(0x%llx)".as_ptr(),
            value,
        )
    };
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

#[cfg(target_os = "wasi")]
pub fn scan_float(text: &std::ffi::CStr) -> f32 {
    wasi::scan_float_value(text).0
}

#[cfg(target_os = "wasi")]
pub fn scan_double(text: &std::ffi::CStr) -> f64 {
    wasi::scan_double_value(text).0
}

#[cfg(target_os = "wasi")]
pub mod wasi {
    use std::ffi::{CStr, c_char, c_int, c_void};

    pub type Quad = WasiF128;

    /// The WASI binary128 ABI's two words and aligned output slot.
    #[repr(C, align(16))]
    #[derive(Clone, Copy, Debug)]
    pub struct WasiF128 {
        pub low: u64,
        pub high: u64,
    }

    // SAFETY: Clang's wasm32 C ABI splits binary128 arguments into low/high i64
    // words and returns binary128 through a first, 16-byte-aligned out pointer.
    // These symbols are the WASI libc and compiler-rt scalar operations.
    #[link(name = "c-printscan-long-double", kind = "static")]
    unsafe extern "C" {
        fn __addtf3(out: *mut WasiF128, a: u64, b: u64, c: u64, d: u64);
        fn __subtf3(out: *mut WasiF128, a: u64, b: u64, c: u64, d: u64);
        fn __multf3(out: *mut WasiF128, a: u64, b: u64, c: u64, d: u64);
        fn __floatunditf(out: *mut WasiF128, value: u64);
        fn __floatditf(out: *mut WasiF128, value: i64);
        fn __floattitf(out: *mut WasiF128, low: u64, high: u64);
        fn __fixunstfdi(low: u64, high: u64) -> u64;
        fn __fixtfdi(low: u64, high: u64) -> i64;
        fn __extendsftf2(out: *mut WasiF128, value: f32);
        fn __extenddftf2(out: *mut WasiF128, value: f64);
        fn __trunctfsf2(low: u64, high: u64) -> f32;
        fn __trunctfdf2(low: u64, high: u64) -> f64;
        fn frexpl(out: *mut WasiF128, low: u64, high: u64, exponent: *mut c_int);
        fn ldexpl(out: *mut WasiF128, low: u64, high: u64, exponent: c_int);
        fn truncl(out: *mut WasiF128, low: u64, high: u64);
        fn floorl(out: *mut WasiF128, low: u64, high: u64);
        fn nearbyintl(out: *mut WasiF128, low: u64, high: u64);
        fn sinl(out: *mut WasiF128, low: u64, high: u64);
        fn copysignl(out: *mut WasiF128, a: u64, b: u64, c: u64, d: u64);
        fn fmaxl(out: *mut WasiF128, a: u64, b: u64, c: u64, d: u64);
        fn fminl(out: *mut WasiF128, a: u64, b: u64, c: u64, d: u64);
        fn strtof(text: *const c_char, end: *mut *mut c_char) -> f32;
        fn strtod(text: *const c_char, end: *mut *mut c_char) -> f64;
        fn strtold(out: *mut WasiF128, text: *const c_char, end: *mut *mut c_char);
        // WASI C variadics pass one pointer to the aligned argument area.
        #[link_name = "vsnprintf"]
        fn snprintf_words(
            out: *mut u8,
            size: usize,
            format: *const c_char,
            vars: *const c_void,
        ) -> c_int;
    }

    impl WasiF128 {
        const ZERO: Self = Self { low: 0, high: 0 };

        #[inline]
        pub fn sin(self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: The initialized binary128 words pass by value. The separate
            // result slot is live and 16-byte aligned for the WASI C return ABI.
            unsafe { sinl(&mut out, self.low, self.high) };
            out
        }

        #[inline]
        pub fn from_float(value: f32) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Live aligned binary128 result slot and a scalar f32 argument.
            unsafe { __extendsftf2(&mut out, value) };
            out
        }

        #[inline]
        pub fn from_double(value: f64) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Live aligned binary128 result slot and a scalar f64 argument.
            unsafe { __extenddftf2(&mut out, value) };
            out
        }

        #[inline]
        pub fn to_float(self) -> f32 {
            // SAFETY: The host conversion takes binary128 as two initialized words.
            unsafe { __trunctfsf2(self.low, self.high) }
        }

        #[inline]
        pub fn to_double(self) -> f64 {
            // SAFETY: The host conversion takes binary128 as two initialized words.
            unsafe { __trunctfdf2(self.low, self.high) }
        }

        #[inline]
        pub fn from_unsigned(value: u64) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Live aligned binary128 result slot, disjoint from the input.
            unsafe { __floatunditf(&mut out, value) };
            out
        }

        #[inline]
        pub fn from_signed128(value: i128) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: The signed integer is split into its two ABI words.
            // The separate binary128 result slot is live and aligned.
            unsafe { __floattitf(&mut out, value as u64, (value >> 64) as u64) };
            out
        }

        #[inline]
        pub fn from_signed(value: i64) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: A live aligned result is disjoint from the scalar input.
            unsafe { __floatditf(&mut out, value) };
            out
        }

        #[inline]
        pub fn to_signed(self) -> i64 {
            // SAFETY: By-value words supply the C ABI. The caller checks that
            // the value is in the signed integer's range before conversion.
            unsafe { __fixtfdi(self.low, self.high) }
        }

        #[inline]
        pub fn to_unsigned(self) -> u64 {
            // SAFETY: By-value words supply the C ABI. The bridge computes this
            // cast only for nonnegative values below 2^64.
            unsafe { __fixunstfdi(self.low, self.high) }
        }

        #[inline]
        pub fn add_extended(self, rhs: Self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: The two binary128 arguments are passed as copied words and
            // the aligned writable result is a separate local.
            unsafe { __addtf3(&mut out, self.low, self.high, rhs.low, rhs.high) };
            out
        }

        #[inline]
        pub fn sub_extended(self, rhs: Self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: The two binary128 arguments are passed as copied words and
            // the aligned writable result is a separate local.
            unsafe { __subtf3(&mut out, self.low, self.high, rhs.low, rhs.high) };
            out
        }

        #[inline]
        pub fn mul_extended(self, rhs: Self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Operands are passed as copied words and the writable
            // binary128 result is a separate aligned local.
            unsafe { __multf3(&mut out, self.low, self.high, rhs.low, rhs.high) };
            out
        }

        #[inline]
        pub fn frexp(self, exponent: &mut i32) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Both out pointers are to distinct live initialized storage;
            // neither escapes libc. The scalar is passed as two copied words.
            unsafe { frexpl(&mut out, self.low, self.high, exponent) };
            out
        }

        #[inline]
        pub fn ldexp(self, exponent: i32) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Result is live, aligned and disjoint from the by-value words.
            unsafe { ldexpl(&mut out, self.low, self.high, exponent) };
            out
        }

        #[inline]
        pub fn trunc(self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Result is live, aligned and disjoint from the by-value words.
            unsafe { truncl(&mut out, self.low, self.high) };
            out
        }

        #[inline]
        pub fn floor(self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Result is live, aligned and disjoint from the by-value words.
            unsafe { floorl(&mut out, self.low, self.high) };
            out
        }

        #[inline]
        pub fn nearby_int(self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Result is live, aligned and disjoint from the by-value words.
            unsafe { nearbyintl(&mut out, self.low, self.high) };
            out
        }

        #[inline]
        pub fn copy_sign(self, rhs: Self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Each scalar is copied into two ABI words. The separate
            // aligned result is written synchronously by libc.
            unsafe { copysignl(&mut out, self.low, self.high, rhs.low, rhs.high) };
            out
        }

        #[inline]
        pub fn maximum(self, rhs: Self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Each scalar is copied into two ABI words. The separate
            // aligned result is written synchronously by libc.
            unsafe { fmaxl(&mut out, self.low, self.high, rhs.low, rhs.high) };
            out
        }

        #[inline]
        pub fn minimum(self, rhs: Self) -> Self {
            let mut out = Self::ZERO;
            // SAFETY: Each scalar is copied into two ABI words. The separate
            // aligned result is written synchronously by libc.
            unsafe { fminl(&mut out, self.low, self.high, rhs.low, rhs.high) };
            out
        }
    }

    #[derive(Clone, Copy)]
    pub enum ExtendedFormat {
        Hex,
        Decimal20,
        Decimal21,
    }

    #[inline]
    pub fn scan_float_value(text: &CStr) -> (f32, usize) {
        let mut end = std::ptr::null_mut();
        // SAFETY: NUL-terminated input and disjoint writable end slot are live for
        // the call. libc cannot retain either and returns an in-string end pointer.
        let value = unsafe { strtof(text.as_ptr(), &mut end) };
        (value, end.addr() - text.as_ptr().addr())
    }

    #[inline]
    pub fn scan_double_value(text: &CStr) -> (f64, usize) {
        let mut end = std::ptr::null_mut();
        // SAFETY: NUL-terminated input and disjoint writable end slot are live for
        // the call. libc cannot retain either and returns an in-string end pointer.
        let value = unsafe { strtod(text.as_ptr(), &mut end) };
        (value, end.addr() - text.as_ptr().addr())
    }

    #[inline]
    pub fn scan_long_double(text: &CStr) -> (WasiF128, usize) {
        let mut end = std::ptr::null_mut();
        let mut value = WasiF128::ZERO;
        // SAFETY: NUL-terminated text, aligned binary128 result and end slot are
        // disjoint and live. libc retains none and returns an in-string end pointer.
        unsafe { strtold(&mut value, text.as_ptr(), &mut end) };
        (value, end.addr() - text.as_ptr().addr())
    }

    #[inline]
    pub fn format_extended(
        buffer: &mut [u8; 64],
        value: WasiF128,
        format: ExtendedFormat,
    ) -> usize {
        let format = match format {
            ExtendedFormat::Hex => c"%La",
            ExtendedFormat::Decimal20 => c"%.20Lg",
            ExtendedFormat::Decimal21 => c"%.21Lg",
        };
        // SAFETY: value is one live, 16-byte-aligned binary128 variadic argument.
        // The format reads exactly that value. Output is bounded and disjoint.
        let length = unsafe {
            snprintf_words(
                buffer.as_mut_ptr(),
                buffer.len(),
                format.as_ptr(),
                std::ptr::from_ref(&value).cast(),
            )
        };
        assert!(length >= 0 && (length as usize) < buffer.len());
        length as usize
    }

    #[inline]
    pub fn format_double_hex(buffer: &mut [u8; 64], value: f64) -> usize {
        // SAFETY: The argument area contains one naturally aligned IEEE double.
        // The static format reads just that value. Output is bounded and disjoint.
        let length = unsafe {
            snprintf_words(
                buffer.as_mut_ptr(),
                buffer.len(),
                c"%a".as_ptr(),
                std::ptr::from_ref(&value).cast(),
            )
        };
        assert!(length >= 0 && (length as usize) < buffer.len());
        length as usize
    }

    #[inline]
    pub fn format_extended_precision(
        buffer: &mut [u8; 64],
        value: WasiF128,
        digits: c_int,
    ) -> usize {
        #[repr(C)]
        struct Arguments {
            digits: c_int,
            padding: [u8; 12],
            value: WasiF128,
        }
        let arguments = Arguments {
            digits,
            padding: [0; 12],
            value,
        };
        // SAFETY: The live aligned C argument area contains the i32 precision
        // followed by the binary128 value at offset 16. The static format reads
        // just those arguments. Output is writable, bounded and disjoint.
        let length = unsafe {
            snprintf_words(
                buffer.as_mut_ptr(),
                buffer.len(),
                c"%.*Lg".as_ptr(),
                std::ptr::from_ref(&arguments).cast(),
            )
        };
        assert!(length >= 0 && (length as usize) < buffer.len());
        length as usize
    }

    #[inline]
    pub fn format_payload(buffer: &mut [u8; 24], value: u64) -> usize {
        // SAFETY: The argument area contains one aligned unsigned long long.
        // The static format reads just that value. Output is bounded and disjoint.
        let length = unsafe {
            snprintf_words(
                buffer.as_mut_ptr(),
                buffer.len(),
                c"(0x%llx)".as_ptr(),
                std::ptr::from_ref(&value).cast(),
            )
        };
        assert!(length >= 0 && (length as usize) < buffer.len());
        length as usize
    }
}
