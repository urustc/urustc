//! Frozen x86-64 SysV long double representation and host-library operations.
//! Rust has no x87 scalar/ABI. Ten initialized bytes hold the value; padding is
//! never observed. Every assembly operation balances its x87 stack. No compiler
//! implementation is linked; only the original libc scanners/formatter are used.
use std::ffi::{CStr, c_char, c_int};

#[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
compile_error!("the frozen long double ABI requires x86-64 Linux SysV");

#[derive(Clone, Copy, Debug)]
pub struct LongDouble(pub [u8; 10]);

// SAFETY: Exact host libc ABIs. strtold is symbol-only because Rust cannot
// express the x87 return type. snprintf's variadic arguments are supplied below.
unsafe extern "C" {
    #[link_name = "strtold"]
    fn strtold_symbol();
    fn snprintf(out: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
}

impl LongDouble {
    pub const PRECISION: u32 = 64;
    pub const ZERO: Self = Self([0; 10]);
    pub const MIN_POSITIVE: Self = Self([0, 0, 0, 0, 0, 0, 0, 128, 1, 0]);
    pub const TWO_TO_64: Self = Self([0, 0, 0, 0, 0, 0, 0, 128, 63, 64]);

    pub fn from_raw_words(low: u64, high: u64) -> Self {
        Self::from_words(low, high as u16)
    }

    pub fn raw_words(self) -> (u64, u64) {
        let (low, high) = self.words();
        (low, u64::from(high))
    }

    pub fn is_sign_negative(self) -> bool {
        self.words().1 >> 15 != 0
    }

    pub fn infinity(negative: bool) -> Self {
        Self::from_words(1 << 63, 0x7fff | (u16::from(negative) << 15))
    }

    pub fn from_words(low: u64, high: u16) -> Self {
        let mut bytes = [0; 10];
        bytes[..8].copy_from_slice(&low.to_le_bytes());
        bytes[8..].copy_from_slice(&high.to_le_bytes());
        Self(bytes)
    }

    pub fn words(self) -> (u64, u16) {
        (
            u64::from_le_bytes(self.0[..8].try_into().unwrap()),
            u16::from_le_bytes(self.0[8..].try_into().unwrap()),
        )
    }

    pub fn from_float(value: f32) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Disjoint live scalar input and ten-byte output; fld/fstp
        // perform the source widening and balance st(0); no pointers escape.
        unsafe {
            std::arch::asm!("fld dword ptr [{input}]", "fstp tbyte ptr [{out}]", input = in(reg) &value, out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn from_double(value: f64) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Live eight-byte input and separate ten-byte output, exactly
        // bounded accesses, balanced x87 stack and no retained pointers.
        unsafe {
            std::arch::asm!("fld qword ptr [{input}]", "fstp tbyte ptr [{out}]", input = in(reg) &value, out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn to_float(self) -> f32 {
        let mut out = 0f32;
        // SAFETY: Live ten-byte input and separate four-byte output. x87
        // narrowing uses the current host rounding mode, as the source cast.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fstp dword ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) &mut out, out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn to_double(self) -> f64 {
        let mut out = 0f64;
        // SAFETY: Live ten-byte input and separate eight-byte output; balanced
        // x87 stack. The returned Rust scalar has the pinned IEEE representation.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fstp qword ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) &mut out, out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn from_unsigned(value: u64) -> Self {
        let signed = value as i64;
        let correction = Self::from_words(1 << 63, 16383 + 64); // 2^64
        let mut out = Self([0; 10]);
        // SAFETY: fild reads a live i64, conditionally adds exact 2^64 for the
        // unsigned conversion, and writes ten distinct output bytes. Both
        // branches leave x87 empty; labels are local and no pointer escapes.
        unsafe {
            std::arch::asm!(
            "fild qword ptr [{input}]", "test {value}, {value}", "jns 2f",
            "fld tbyte ptr [{correction}]", "faddp st(1), st(0)", "2:",
            "fstp tbyte ptr [{out}]", input = in(reg) &signed, value = in(reg) value,
            correction = in(reg) correction.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(),
            out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn mul_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Each input is ten initialized live bytes, output is disjoint;
        // two pushes and two pops implement one x87 multiply without contraction.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "fmulp st(1), st(0)", "fstp tbyte ptr [{out}]", left = in(reg) self.0.as_ptr(), right = in(reg) rhs.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn add_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Disjoint bounded input/output byte arrays; two x87 pushes
        // and pops implement the original addition at extended precision.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "faddp st(1), st(0)", "fstp tbyte ptr [{out}]", left = in(reg) self.0.as_ptr(), right = in(reg) rhs.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn negated(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: fld/fchs/fstp balance st(0), operate on initialized bounded
        // arrays and retain no pointer. This is the source unary minus.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fchs", "fstp tbyte ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn abs(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Exact live ten-byte input/output and balanced x87 stack;
        // fabs preserves all source magnitude bits without a Rust float cast.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fabs", "fstp tbyte ptr [{out}]", input = in(reg) self.0.as_ptr(), out = in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    /// None for unordered, otherwise the same x87 relation as C++ comparisons.
    pub fn compare(self, rhs: Self) -> Option<std::cmp::Ordering> {
        let (unordered, below, equal): (u8, u8, u8);
        // SAFETY: Both ten-byte inputs remain live. Compare left against right,
        // pop both registers, and capture flags before any flag-changing op.
        // Byte outputs cannot alias inputs until all reads finish (lateout).
        unsafe {
            std::arch::asm!(
            "fld tbyte ptr [{right}]", "fld tbyte ptr [{left}]", "fucomip st(0), st(1)", "fstp st(0)",
            "setp {unordered}", "setb {below}", "sete {equal}",
            left = in(reg) self.0.as_ptr(), right = in(reg) rhs.0.as_ptr(),
            unordered = lateout(reg_byte) unordered, below = lateout(reg_byte) below, equal = lateout(reg_byte) equal,
            out("st(0)") _, out("st(1)") _, options(nostack));
        }
        if unordered != 0 {
            None
        } else if equal != 0 {
            Some(std::cmp::Ordering::Equal)
        } else if below != 0 {
            Some(std::cmp::Ordering::Less)
        } else {
            Some(std::cmp::Ordering::Greater)
        }
    }

    pub fn is_infinite(self) -> bool {
        let (low, high) = self.words();
        high & 0x7fff == 0x7fff && low == 1 << 63
    }
}

pub fn scan_float(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_float_value(text);
    (LongDouble::from_float(value), end)
}

pub fn scan_float_value(text: &CStr) -> (f32, usize) {
    crate::host_float::scan_float_with_end(text)
}

pub fn scan_double(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_double_value(text);
    (LongDouble::from_double(value), end)
}

pub fn scan_double_value(text: &CStr) -> (f64, usize) {
    crate::host_float::scan_double_with_end(text)
}

pub fn scan_long_double(text: &CStr) -> (LongDouble, usize) {
    let mut end = std::ptr::null_mut::<c_char>();
    let mut out = LongDouble([0; 10]);
    // SAFETY: SysV text/end arguments are in rdi/rsi. libc preserves r12
    // addressing ten output bytes; fstp stores/pops its x87 return. Both output
    // slots and the input are disjoint/live. clobber_abi accounts for the call;
    // stack/red-zone effects are declared by omitting nostack. No pointer escapes.
    unsafe {
        std::arch::asm!("call {scanner}", "fstp tbyte ptr [r12]", scanner = sym strtold_symbol,
        in("rdi") text.as_ptr(), in("rsi") &mut end, in("r12") out.0.as_mut_ptr(), clobber_abi("C"));
    }
    (out, end.addr() - text.as_ptr().addr())
}

#[derive(Clone, Copy)]
pub enum ExtendedFormat {
    Hex,
    Decimal20,
    Decimal21,
}

pub fn format_extended(buffer: &mut [u8; 64], value: LongDouble, format: ExtendedFormat) -> usize {
    let format = match format {
        ExtendedFormat::Hex => c"%La",
        ExtendedFormat::Decimal20 => c"%.20Lg",
        ExtendedFormat::Decimal21 => c"%.21Lg",
    };
    let length: c_int;
    // SAFETY: SysV variadic long double is a 16-byte aligned stack argument.
    // Reserve 16 bytes on the already call-aligned stack, copy the initialized
    // ten value bytes and zero padding, then restore rsp exactly. r12 addresses
    // live input across preparation; output is a separate 64-byte array. al=0
    // declares no SSE varargs. snprintf is bounded and retains no pointer;
    // clobber_abi covers caller-saved registers and x87; stack use is declared.
    unsafe {
        std::arch::asm!(
        "sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax",
        "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "xor eax, eax",
        "call {formatter}", "add rsp, 16", formatter = sym snprintf,
        in("rdi") buffer.as_mut_ptr(), in("rsi") buffer.len(), in("rdx") format.as_ptr(),
        in("r12") value.0.as_ptr(), lateout("eax") length, clobber_abi("C"));
    }
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

pub fn format_double_hex(buffer: &mut [u8; 64], value: f64) -> usize {
    crate::host_float::format_double(buffer, value, crate::host_float::DoubleFormat::Hex)
}

/// Host snprintf("%.*Lg", digits, value), needed by MIR's precision loop.
pub fn format_extended_precision(buffer: &mut [u8; 64], value: LongDouble, digits: c_int) -> usize {
    let length: c_int;
    // SAFETY: SysV long double is a sixteen-byte stack vararg. The initialized
    // ten-byte input is copied with zero padding into that distinct aligned
    // slot; rsp is restored after the call. rcx supplies the promoted int
    // precision, al=0 declares no SSE varargs. snprintf bounds output to the
    // live 64-byte array and retains no pointer. clobber_abi covers the call;
    // stack/red-zone use is declared by omitting nostack. x87 stays balanced.
    unsafe {
        std::arch::asm!(
            "sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax",
            "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "xor eax, eax",
            "call {formatter}", "add rsp, 16", formatter = sym snprintf,
            in("rdi") buffer.as_mut_ptr(), in("rsi") buffer.len(), in("rdx") c"%.*Lg".as_ptr(),
            in("ecx") digits, in("r12") value.0.as_ptr(), lateout("eax") length, clobber_abi("C"));
    }
    assert!(length >= 0 && (length as usize) < buffer.len());
    length as usize
}

pub fn format_payload(buffer: &mut [u8; 24], value: u64) -> usize {
    crate::host_float::format_payload(buffer, value)
}

// SAFETY: Symbol identities only. The exact SysV long-double calling convention
// is supplied below; these are host libm/libgcc operations, not compiler code.
#[link(name = "m")]
unsafe extern "C" {
    #[link_name = "truncl"]
    fn truncl_symbol();
    #[link_name = "ldexpl"]
    fn ldexpl_symbol();
    #[link_name = "floorl"]
    fn floorl_symbol();
    #[link_name = "frexpl"]
    fn frexpl_symbol();
    #[link_name = "sinl"]
    fn sinl_symbol();
}
// SAFETY: Symbol-only host arithmetic runtime declaration; called with its
// long-double stack argument and u64 register result below.
#[link(name = "gcc_s")]
unsafe extern "C" {
    #[link_name = "__fixunsxfdi"]
    fn fixunsxfdi_symbol();
}

impl LongDouble {
    pub fn sin(self) -> Self {
        let mut out = Self::ZERO;
        // SAFETY: SysV sinl takes a 16-byte aligned stack argument. Copy the
        // initialized ten bytes and zero the padding. r12/r13 survive the
        // call. Store and pop st(0) into the disjoint output and restore rsp.
        unsafe {
            std::arch::asm!(
                "sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax",
                "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax",
                "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16",
                func = sym sinl_symbol, in("r12") self.0.as_ptr(),
                in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }

    pub fn floor(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV floorl takes one padded, aligned long-double stack
        // argument and returns in st(0). The input and output are disjoint
        // initialized ten-byte records; pop the result and restore rsp.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym floorl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }

    pub fn frexp(self, exponent: &mut i32) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV frexpl takes the padded long double on the aligned
        // stack and a disjoint live writable int pointer in rdi, retaining
        // neither. Store/pop the x87 result and restore rsp exactly.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym frexpl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), in("rdi") exponent, clobber_abi("C"));
        }
        out
    }

    pub fn from_signed(value: i64) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: fild reads exactly one initialized live i64; fstp writes ten
        // disjoint local bytes and pops its result. The source int64 cast is
        // exact in x87 extended precision; no pointer or reference escapes.
        unsafe {
            std::arch::asm!("fild qword ptr [{input}]", "fstp tbyte ptr [{out}]", input=in(reg) &value, out=in(reg) out.0.as_mut_ptr(), out("st(0)") _, options(nostack));
        }
        out
    }

    pub fn sub_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Two initialized ten-byte inputs and disjoint ten-byte output;
        // two pushes/two pops balance x87. No reference or pointer escapes.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "fsubp st(1), st(0)", "fstp tbyte ptr [{out}]", left=in(reg) self.0.as_ptr(), right=in(reg) rhs.0.as_ptr(), out=in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn div_extended(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Live bounded input/output byte arrays, no overlap or retained
        // pointers. The two loads and stores/pops leave the x87 stack balanced.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{left}]", "fld tbyte ptr [{right}]", "fdivp st(1), st(0)", "fstp tbyte ptr [{out}]", left=in(reg) self.0.as_ptr(), right=in(reg) rhs.0.as_ptr(), out=in(reg) out.0.as_mut_ptr(), out("st(0)") _, out("st(1)") _, options(nostack));
        }
        out
    }

    pub fn trunc(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV long double occupies a 16-byte aligned stack slot. Copy
        // ten initialized bytes and zero padding, call host truncl, pop its x87
        // return into a separate live ten-byte output, restore rsp exactly.
        // r12/r13 survive the call; clobber_abi covers caller-saved registers.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym truncl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }

    pub fn ldexp(self, exponent: i32) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Exact SysV ldexpl ABI: initialized padded long double on the
        // aligned stack, int in edi, x87 return stored/popped to disjoint output.
        // Restore rsp; callee preserves r12/r13 and retains no pointers.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym ldexpl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), in("edi") exponent, clobber_abi("C"));
        }
        out
    }

    /// C++ cast on values already checked to be in int64's representable range.
    pub fn to_signed(self) -> i64 {
        let mut out = 0i64;
        // SAFETY: Bounded live ten-byte input and distinct eight-byte output;
        // fisttp truncates independently of rounding mode, balances x87. The
        // pinned host supports SSE3; callers check finite int64 range first.
        unsafe {
            std::arch::asm!("fld tbyte ptr [{input}]", "fisttp qword ptr [{out}]", input=in(reg) self.0.as_ptr(), out=in(reg) &mut out, out("st(0)") _, options(nostack));
        }
        out
    }

    /// C++ cast on values already checked to be in uint64's representable range.
    pub fn to_unsigned(self) -> u64 {
        let out: u64;
        // SAFETY: Initialized padded SysV stack argument to the host conversion
        // runtime; result is u64 in rax. Restore rsp, declare all call clobbers,
        // retain no pointer. Callers check finite uint64 range before conversion.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "add rsp, 16", func=sym fixunsxfdi_symbol, in("r12") self.0.as_ptr(), lateout("rax") out, clobber_abi("C"));
        }
        out
    }
}

// SAFETY: Symbol identity only; the SysV x87 ABI is supplied by nearby_int.
// This is the host libm operation used by the frozen constant interpreter.
#[link(name = "m")]
unsafe extern "C" {
    #[link_name = "nearbyintl"]
    fn nearbyintl_symbol();
}
impl LongDouble {
    pub fn nearby_int(self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Copy the initialized ten-byte argument to a padded aligned
        // SysV stack slot, call host nearbyintl, pop its x87 result into the
        // disjoint output, and restore rsp; r12/r13 survive and C clobbers are
        // declared. No pointer escapes or aliased reference is retained.
        unsafe {
            std::arch::asm!("sub rsp, 16", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "call {func}", "fstp tbyte ptr [r13]", "add rsp, 16", func=sym nearbyintl_symbol, in("r12") self.0.as_ptr(), in("r13") out.0.as_mut_ptr(), clobber_abi("C"));
        }
        out
    }
}

// SAFETY: Symbol-only host libm entry points. The two padded x87 arguments and
// returned st(0) value use the SysV ABI supplied by the wrappers below.
#[link(name = "m")]
unsafe extern "C" {
    #[link_name = "copysignl"]
    fn copysignl_symbol();
    #[link_name = "fmaxl"]
    fn fmaxl_symbol();
    #[link_name = "fminl"]
    fn fminl_symbol();
}
impl LongDouble {
    pub fn copy_sign(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Copy two disjoint initialized ten-byte arguments into padded
        // aligned stack slots, call the host ABI, pop st(0) into separate output
        // and restore rsp. Callee preserves r12-r14; all C clobbers are declared.
        unsafe {
            std::arch::asm!("sub rsp, 32", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "mov rax, qword ptr [r13]", "mov qword ptr [rsp + 16], rax", "movzx eax, word ptr [r13 + 8]", "mov qword ptr [rsp + 24], rax", "call {func}", "fstp tbyte ptr [r14]", "add rsp, 32",func=sym copysignl_symbol,in("r12")self.0.as_ptr(),in("r13")rhs.0.as_ptr(),in("r14")out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
    pub fn maximum(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: The two padded SysV stack arguments copy initialized disjoint
        // inputs; output is separate. Pop the host x87 result and restore rsp,
        // retaining no pointer and declaring caller-saved register clobbers.
        unsafe {
            std::arch::asm!("sub rsp, 32", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "mov rax, qword ptr [r13]", "mov qword ptr [rsp + 16], rax", "movzx eax, word ptr [r13 + 8]", "mov qword ptr [rsp + 24], rax", "call {func}", "fstp tbyte ptr [r14]", "add rsp, 32",func=sym fmaxl_symbol,in("r12")self.0.as_ptr(),in("r13")rhs.0.as_ptr(),in("r14")out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
    pub fn minimum(self, rhs: Self) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: Exact two-long-double SysV argument layout, separate bounded
        // output, balanced x87 stack and restored rsp. Callee preserves r12-r14
        // and no argument pointer survives this synchronous host call.
        unsafe {
            std::arch::asm!("sub rsp, 32", "mov rax, qword ptr [r12]", "mov qword ptr [rsp], rax", "movzx eax, word ptr [r12 + 8]", "mov qword ptr [rsp + 8], rax", "mov rax, qword ptr [r13]", "mov qword ptr [rsp + 16], rax", "movzx eax, word ptr [r13 + 8]", "mov qword ptr [rsp + 24], rax", "call {func}", "fstp tbyte ptr [r14]", "add rsp, 32",func=sym fminl_symbol,in("r12")self.0.as_ptr(),in("r13")rhs.0.as_ptr(),in("r14")out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
}

// SAFETY: only a symbol identity is used by the ABI-explicit assembly below.
// This host arithmetic runtime is not compiler implementation code.
#[link(name = "gcc_s")]
unsafe extern "C" {
    #[link_name = "__floattixf"]
    fn floattixf_symbol();
}
impl LongDouble {
    pub fn from_signed128(value: i128) -> Self {
        let mut out = Self([0; 10]);
        // SAFETY: SysV passes the low/high halves of __int128 in rdi/rsi and
        // returns long double in st(0). clobber_abi covers the host call. r12
        // preserves the live, separate ten-byte destination across that call;
        // fstp writes exactly ten bytes and balances x87. No pointer is retained.
        unsafe {
            std::arch::asm!("call {convert}","fstp tbyte ptr [r12]",convert=sym floattixf_symbol,
            in("rdi") value as u64,in("rsi") (value>>64) as i64,in("r12") out.0.as_mut_ptr(),clobber_abi("C"));
        }
        out
    }
}
