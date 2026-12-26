//! The lowered program: the owned, typed LowIR that lowering builds.
//! [`convert`] states it in the shared LowIR model and [`text`] writes it.
//!
//! A listing keeps each function's ranges in flat arenas. Native lowering
//! reuses these arenas as scratch after each procedure, retaining shared
//! bodies and just the names and signatures that need the complete unit.
//! In both cases the headers remain in print order.

pub mod convert;
pub mod hostimport;
pub mod refs;
pub mod text;

use crate::configuration::Platform;
use crate::types::Bits;
use urc_lowir::lowir_types_h::{
    TypeKind, VectorOp, VectorShape, shape_of, vector_result_type, vector_scalar_kind,
};

/// A LowIR scalar type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ty {
    Void,
    I1,
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    I128,
    F32,
    F64,
    Ptr,
    /// An object slot; its size and alignment are the function's next
    /// [`Program::objs`] entry.
    Obj,
    /// Sixteen bytes in a vector register: the operands and results of
    /// [`Inst::Vector`], loaded from and stored to a vector's object.
    V128,
}

impl Ty {
    /// The type of `usize` on platform `on`. (LowIR's 64-bit integers have
    /// no sign.)
    pub fn word(on: Platform) -> Ty {
        match on.word() {
            4 => Ty::U32,
            _ => Ty::I64,
        }
    }

    /// The bytes of a scalar in memory; none of an object or nothing.
    pub fn size(self, on: Platform) -> u64 {
        match self {
            Ty::Void | Ty::Obj => 0,
            Ty::I1 | Ty::I8 | Ty::U8 => 1,
            Ty::I16 | Ty::U16 => 2,
            Ty::I32 | Ty::U32 | Ty::F32 => 4,
            Ty::Ptr => on.word(),
            Ty::I64 | Ty::F64 => 8,
            Ty::I128 | Ty::V128 => 16,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Ty::Void => "void",
            Ty::I1 => "i1",
            Ty::I8 => "i8",
            Ty::U8 => "u8",
            Ty::I16 => "i16",
            Ty::U16 => "u16",
            Ty::I32 => "i32",
            Ty::U32 => "u32",
            Ty::I64 => "i64",
            Ty::I128 => "i128",
            Ty::F32 => "f32",
            Ty::F64 => "f64",
            Ty::Ptr => "ptr",
            Ty::Obj => "obj",
            Ty::V128 => "v128",
        }
    }

    /// The storage width in bits; a bool occupies a byte.
    pub fn bits(self, on: Platform) -> u32 {
        match self {
            Ty::Void => 0,
            Ty::I1 | Ty::I8 | Ty::U8 => 8,
            Ty::I16 | Ty::U16 => 16,
            Ty::I32 | Ty::U32 | Ty::F32 => 32,
            Ty::Ptr => 8 * on.word() as u32,
            Ty::I64 | Ty::F64 => 64,
            Ty::I128 | Ty::V128 => 128,
            Ty::Obj => 0,
        }
    }
}

/// An operation of the LowIR library over 128-bit vectors, stated for a
/// `simd_*` intrinsic in place of its lanes' scalar operations
/// ([`crate::lower`]'s `simdvector`), and its immediate byte, zero where
/// it has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VecOp {
    pub op: VectorOp,
    pub immediate: u8,
}

impl VecOp {
    pub fn new(op: VectorOp) -> VecOp {
        VecOp { op, immediate: 0 }
    }

    pub fn with(op: VectorOp, immediate: u8) -> VecOp {
        VecOp { op, immediate }
    }

    /// The number of its operands besides an immediate.
    pub fn arity(self) -> usize {
        match shape_of(self.op) {
            VectorShape::Zero => 0,
            VectorShape::Binary | VectorShape::BinaryImmediate | VectorShape::Test => 2,
            _ => 1,
        }
    }

    pub fn takes_immediate(self) -> bool {
        let shape = shape_of(self.op);
        shape == VectorShape::BinaryImmediate || shape == VectorShape::UnaryImmediate
    }

    /// The operands' type.
    pub fn operand(self) -> Ty {
        match shape_of(self.op) {
            VectorShape::FromScalar => native(vector_scalar_kind(self.op)),
            _ => Ty::V128,
        }
    }

    /// The result's type.
    pub fn result(self) -> Ty {
        native(vector_result_type(self.op).kind())
    }
}

/// The library's fused multiply-add of `f64` lanes (`double`) or `f32`
/// lanes.
pub fn fused(double: bool) -> VectorOp {
    match double {
        true => VectorOp::Fmaddpd,
        false => VectorOp::Fmaddps,
    }
}

/// The type of a vector operation's scalar or vector of the library's
/// `kind`.
fn native(kind: TypeKind) -> Ty {
    match kind {
        TypeKind::I32 => Ty::I32,
        TypeKind::I64 => Ty::I64,
        TypeKind::F32 => Ty::F32,
        TypeKind::F64 => Ty::F64,
        _ => Ty::V128,
    }
}

/// A procedure symbol: `rg.<DefId>` for a Rust function, or one of the
/// reserved helper and runtime symbols.
pub type Sym = u32;

pub const SYM_REM_F32: Sym = u32::MAX - 1;
pub const SYM_REM_F64: Sym = u32::MAX - 2;
pub const SYM_ABORT: Sym = u32::MAX - 3;
pub const SYM_MAIN: Sym = u32::MAX - 4;
/// The host unwinder's `_Unwind_Resume`, which an unwinding body's
/// resume block calls.
pub const SYM_UNWIND_RESUME: Sym = u32::MAX - 5;
/// The first destructor glue symbol: `rg.drop.N` is `SYM_DROP + N`.
pub const SYM_DROP: Sym = 1 << 31;

/// The first instance symbol: `rg.D.iB` is `SYM_INST + N` for the
/// program's instance `N`.
pub const SYM_INST: Sym = 1 << 30;

/// The first closure symbol: `rg.closure.N` is `SYM_CLOSURE + C` for
/// closure `C` of source position `N`.
pub const SYM_CLOSURE: Sym = 1 << 29;

/// The first intrinsic procedure symbol, below the closures:
/// `rg.intrinsic.NAME.tN` is `SYM_INTRINSIC + K` for the program's
/// intrinsic `K` ([`Symbols::intrinsics`]).
pub const SYM_INTRINSIC: Sym = SYM_CLOSURE - (1 << 16);

/// Whether `sym` is an intrinsic procedure.
pub fn is_intrinsic(sym: Sym) -> bool {
    (SYM_INTRINSIC..SYM_CLOSURE).contains(&sym)
}

/// The first float kernel symbol, below the intrinsic procedures:
/// `SYM_FLOAT + K` is [`FLOAT_KERNELS`] entry `K`, a C library function
/// `@NAME` or the program's `rg.powi.f32`/`rg.powi.f64` helper.
pub const SYM_FLOAT: Sym = SYM_INTRINSIC - 128;

/// Whether `sym` is a float kernel.
pub fn is_float(sym: Sym) -> bool {
    (SYM_FLOAT..SYM_FLOAT + FLOAT_KERNELS.len() as u32).contains(&sym)
}

/// The float intrinsics a call lowers to a kernel: the declared
/// intrinsic, its kernel's C name (`powi` the program's helper), the
/// float type and the arity.
pub const FLOAT_KERNELS: [(&str, &str, Ty, u8); 32] = [
    ("floorf32", "floorf", Ty::F32, 1),
    ("floorf64", "floor", Ty::F64, 1),
    ("ceilf32", "ceilf", Ty::F32, 1),
    ("ceilf64", "ceil", Ty::F64, 1),
    ("truncf32", "truncf", Ty::F32, 1),
    ("truncf64", "trunc", Ty::F64, 1),
    ("roundf32", "roundf", Ty::F32, 1),
    ("roundf64", "round", Ty::F64, 1),
    ("round_ties_even_f32", "roundevenf", Ty::F32, 1),
    ("round_ties_even_f64", "roundeven", Ty::F64, 1),
    ("sqrtf32", "sqrtf", Ty::F32, 1),
    ("sqrtf64", "sqrt", Ty::F64, 1),
    ("fmaf32", "fmaf", Ty::F32, 3),
    ("fmaf64", "fma", Ty::F64, 3),
    ("expf32", "expf", Ty::F32, 1),
    ("expf64", "exp", Ty::F64, 1),
    ("exp2f32", "exp2f", Ty::F32, 1),
    ("exp2f64", "exp2", Ty::F64, 1),
    ("logf32", "logf", Ty::F32, 1),
    ("logf64", "log", Ty::F64, 1),
    ("log10f32", "log10f", Ty::F32, 1),
    ("log10f64", "log10", Ty::F64, 1),
    ("log2f32", "log2f", Ty::F32, 1),
    ("log2f64", "log2", Ty::F64, 1),
    ("powf32", "powf", Ty::F32, 2),
    ("powf64", "pow", Ty::F64, 2),
    ("sinf32", "sinf", Ty::F32, 1),
    ("sinf64", "sin", Ty::F64, 1),
    ("cosf32", "cosf", Ty::F32, 1),
    ("cosf64", "cos", Ty::F64, 1),
    ("powif32", "powi", Ty::F32, 2),
    ("powif64", "powi", Ty::F64, 2),
];

/// The first memory kernel symbol, after the float kernels:
/// `SYM_MEMORY + K` is [`MEMORY_KERNELS`] entry `K`, a C library
/// function `@NAME`.
pub const SYM_MEMORY: Sym = SYM_FLOAT + FLOAT_KERNELS.len() as u32;

/// Whether `sym` is a memory kernel.
pub fn is_memory(sym: Sym) -> bool {
    (SYM_MEMORY..SYM_MEMORY + MEMORY_KERNELS.len() as u32).contains(&sym)
}

/// The C library's memory functions that a copy, a fill or a comparison
/// of a length the unit does not unroll calls: the name, the parameters
/// before the length, and the result.
pub const MEMORY_KERNELS: [(&str, [Ty; 2], Ty); 4] = [
    ("memcpy", [Ty::Ptr, Ty::Ptr], Ty::Ptr),
    ("memmove", [Ty::Ptr, Ty::Ptr], Ty::Ptr),
    ("memset", [Ty::Ptr, Ty::I32], Ty::Ptr),
    ("memcmp", [Ty::Ptr, Ty::Ptr], Ty::I32),
];

/// The parameters and the result of memory kernel `sym` on platform `on`,
/// whose lengths are words.
pub fn memory_signature(sym: Sym, on: Platform) -> ([Ty; 3], Ty) {
    let (_, [to, from], result) = MEMORY_KERNELS[(sym - SYM_MEMORY) as usize];
    ([to, from, Ty::word(on)], result)
}
/// [`MEMORY_KERNELS`]' entries.
pub const MEMCPY: usize = 0;
pub const MEMMOVE: usize = 1;
pub const MEMSET: usize = 2;
pub const MEMCMP: usize = 3;

/// The first soft-float function symbol, after the memory kernels:
/// `SYM_SOFT + K` is [`SOFT_KERNELS`] entry `K`, a function `@NAME` of the
/// compiler runtime or the C library.
pub const SYM_SOFT: Sym = SYM_MEMORY + MEMORY_KERNELS.len() as u32;

/// Whether `sym` is a soft-float function.
pub fn is_soft(sym: Sym) -> bool {
    (SYM_SOFT..SYM_SOFT + SOFT_KERNELS.len() as u32).contains(&sym)
}

/// What a soft-float function takes or gives: an `f16`, an `f128` or a
/// scalar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft {
    Half,
    Quad,
    Native(Ty),
}

const HALF: Soft = Soft::Half;
const QUAD: Soft = Soft::Quad;
const SINGLE: Soft = Soft::Native(Ty::F32);
const DOUBLE: Soft = Soft::Native(Ty::F64);
const ORDER: Soft = Soft::Native(Ty::I32);
const WHOLE: Soft = Soft::Native(Ty::I128);

/// The functions that compute with `f16` and `f128`, which the target
/// does not: the name, the parameters and the result.
pub const SOFT_KERNELS: [(&str, &[Soft], Soft); 38] = [
    ("__extendhfsf2", &[HALF], SINGLE),
    ("__truncsfhf2", &[SINGLE], HALF),
    ("__truncdfhf2", &[DOUBLE], HALF),
    ("__trunctfhf2", &[QUAD], HALF),
    ("__extendsftf2", &[SINGLE], QUAD),
    ("__extenddftf2", &[DOUBLE], QUAD),
    ("__trunctfsf2", &[QUAD], SINGLE),
    ("__trunctfdf2", &[QUAD], DOUBLE),
    ("__addtf3", &[QUAD, QUAD], QUAD),
    ("__subtf3", &[QUAD, QUAD], QUAD),
    ("__multf3", &[QUAD, QUAD], QUAD),
    ("__divtf3", &[QUAD, QUAD], QUAD),
    ("fmodf128", &[QUAD, QUAD], QUAD),
    ("__eqtf2", &[QUAD, QUAD], ORDER),
    ("__lttf2", &[QUAD, QUAD], ORDER),
    ("__letf2", &[QUAD, QUAD], ORDER),
    ("__gttf2", &[QUAD, QUAD], ORDER),
    ("__getf2", &[QUAD, QUAD], ORDER),
    ("__floattitf", &[WHOLE], QUAD),
    ("__floatuntitf", &[WHOLE], QUAD),
    ("__fixtfti", &[QUAD], WHOLE),
    ("__fixunstfti", &[QUAD], WHOLE),
    ("floorf128", &[QUAD], QUAD),
    ("ceilf128", &[QUAD], QUAD),
    ("truncf128", &[QUAD], QUAD),
    ("roundf128", &[QUAD], QUAD),
    ("roundevenf128", &[QUAD], QUAD),
    ("sqrtf128", &[QUAD], QUAD),
    ("fmaf128", &[QUAD, QUAD, QUAD], QUAD),
    ("expf128", &[QUAD], QUAD),
    ("exp2f128", &[QUAD], QUAD),
    ("logf128", &[QUAD], QUAD),
    ("log10f128", &[QUAD], QUAD),
    ("log2f128", &[QUAD], QUAD),
    ("powf128", &[QUAD, QUAD], QUAD),
    ("sinf128", &[QUAD], QUAD),
    ("cosf128", &[QUAD], QUAD),
    ("__powitf2", &[QUAD, ORDER], QUAD),
];

/// The instance definition of a closure call adapter:
/// `rg.closure.adapter.K.iB` is an instance of `ADAPTER_DEF + K` for call
/// trait `K` (`Fn` 0, `FnMut` 1, `FnOnce` 2). Never a symbol itself.
pub const ADAPTER_DEF: u32 = u32::MAX - 16;

/// Whether `sym` is a closure's body.
pub fn is_closure(sym: Sym) -> bool {
    (SYM_CLOSURE..SYM_INST).contains(&sym)
}

/// Whether `sym` is a generic instance.
pub fn is_instance(sym: Sym) -> bool {
    (SYM_INST..SYM_DROP).contains(&sym)
}

/// The first virtual call shim symbol: `rg.virtual.S.K` is `SYM_VIRTUAL
/// + N` for the program's shim `N`.
pub const SYM_VIRTUAL: Sym = (1 << 31) | (1 << 30);

/// A global id naming vtable `N` (`@rg.vtable.N`) rather than a data
/// global: `TABLE + N`.
pub const TABLE: u32 = 1 << 31;

/// Whether `sym` is destructor glue.
pub fn is_glue(sym: Sym) -> bool {
    (SYM_DROP..SYM_VIRTUAL).contains(&sym)
}

/// A virtual shim's shape word for a callable object's shim
/// `rg.callable.virtual.N` and for a callable target `rg.callable.target.N`
/// ([`Symbols::virtuals`]).
pub const CALLABLE_VIRTUAL: u32 = u32::MAX;
pub const CALLABLE_TARGET: u32 = u32::MAX - 1;
/// A virtual shim's shape word for a tracked procedure's reification
/// shim `rg.reified.N`.
pub const REIFIED: u32 = u32::MAX - 2;

/// Whether `sym` is a virtual call shim.
pub fn is_virtual(sym: Sym) -> bool {
    (SYM_VIRTUAL..SYM_UNWIND_RESUME).contains(&sym)
}

/// An instruction operand: 8 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    Temp(u32),
    Param(u32),
    /// An integer literal whose bits fit 32 bits.
    Int(u32),
    /// A wide integer or floating literal in [`Program::lits`].
    Lit(u32),
    /// A function symbol (the callee of a direct call).
    Sym(Sym),
    /// Read-only data global `@rg.data.N` as an address operand (`load
    /// TY @rg.data.N`).
    Data(u32),
    /// The null pointer constant `nullptr` (a `ptr` operand).
    Null,
    /// Object slot `$sN` passed or returned whole across a C-ABI
    /// boundary.
    Slot(u32),
    /// Object call result `%oN` of a C-ABI call, an address a `copyobj`
    /// reads.
    Obj(u32),
}

/// The x86-64 psABI classes of a C-ABI object's eightbytes, the first
/// eightbyte's in the low [`Classes::SLOT`] bits: `1` INTEGER, `2` SSE,
/// `3` none (no member), `4` SSEUP (a SIMD vector's upper half);
/// [`Classes::UNSTATED`] for an object passed in memory without classes
/// (larger than 16 bytes), [`Classes::MEMORY`] for one of at most 16
/// bytes with a misaligned member, stated `memory`, and
/// [`Classes::SSE256`] or [`Classes::SSE512`] for a wide vector's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes(pub u16);

impl Classes {
    pub const UNSTATED: Classes = Classes(0);
    pub const MEMORY: Classes = Classes(0x8000);
    /// One 256-bit (512-bit) vector register's object, stated `sse256`
    /// (`sse512`).
    pub const SSE256: Classes = Classes(0x4000);
    pub const SSE512: Classes = Classes(0x2000);
    /// A parameter that is the address of the caller's copy: no object of
    /// the boundary, so never stated.
    pub const INDIRECT: Classes = Classes(0x1000);
    /// The mark of a shape ([`Classes::shape`]) instead of classes.
    const SHAPE: u16 = 0x800;
    pub const INTEGER: u8 = 1;
    pub const SSE: u8 = 2;
    pub const NONE: u8 = 3;
    pub const SSEUP: u8 = 4;
    /// The bits of one eightbyte's class.
    pub const SLOT: u32 = 4;

    /// The classes of eightbytes `classes` (a zero class is none).
    pub fn of(classes: &[u8]) -> Classes {
        let mut bits = 0;
        for (at, &class) in classes.iter().enumerate() {
            let class = if class == 0 { Classes::NONE } else { class };
            bits |= u16::from(class) << (Classes::SLOT * at as u32);
        }
        Classes(bits)
    }

    /// What AArch64's convention asks of an object: that it is `count`
    /// (one to four) members of `element` and nothing else, or
    /// [`Element::Mixed`] with no count.
    pub const fn shape(element: Element, count: u8) -> Classes {
        Classes(Classes::SHAPE | (element as u16) << 3 | count as u16)
    }

    /// The element and count of a [`Classes::shape`].
    pub fn shaped(self) -> Option<(Element, u8)> {
        if self.0 & !0xff != Classes::SHAPE {
            return None;
        }
        let elements = [
            Element::Mixed,
            Element::F16,
            Element::F32,
            Element::F64,
            Element::F128,
            Element::V128,
        ];
        let element = elements[usize::from(self.0 >> 3 & 0x1f)];
        Some((element, (self.0 & 7) as u8))
    }

    /// The `_`-joined spelling (`integer_sse`, or `memory`), if any is
    /// stated.
    pub fn spell(self, out: &mut String) -> bool {
        let mut bits = self.0;
        if bits == 0 {
            return false;
        }
        if let Some((element, count)) = self.shaped() {
            out.push_str(element.name());
            if count != 0 {
                out.push('x');
                out.push(char::from(b'0' + count));
            }
            return true;
        }
        for (whole, spelled) in [
            (Classes::MEMORY, "memory"),
            (Classes::SSE256, "sse256"),
            (Classes::SSE512, "sse512"),
        ] {
            if self == whole {
                out.push_str(spelled);
                return true;
            }
        }
        let mut first = true;
        while bits != 0 {
            if !first {
                out.push('_');
            }
            first = false;
            out.push_str(match (bits & 0xf) as u8 {
                Classes::INTEGER => "integer",
                Classes::SSE => "sse",
                Classes::SSEUP => "sseup",
                _ => "none",
            });
            bits >>= Classes::SLOT;
        }
        true
    }
}

/// What an AArch64 object's members are ([`Classes::shape`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Element {
    Mixed,
    F16,
    F32,
    F64,
    F128,
    V128,
}

impl Element {
    pub fn name(self) -> &'static str {
        match self {
            Element::Mixed => "mixed",
            Element::F16 => "f16",
            Element::F32 => "f32",
            Element::F64 => "f64",
            Element::F128 => "f128",
            Element::V128 => "v128",
        }
    }

    pub fn size(self) -> u64 {
        match self {
            Element::Mixed => 0,
            Element::F16 => 2,
            Element::F32 => 4,
            Element::F64 => 8,
            Element::F128 | Element::V128 => 16,
        }
    }
}

/// A C-ABI object boundary: a whole `obj<SIZExALIGN>` parameter, result
/// or argument and its classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjAbi {
    pub size: u64,
    pub align: u32,
    pub classes: Classes,
}

/// A function's C-ABI facts: its `obj` parameters' boundaries from
/// [`Program::abi_objs`]`[objs]` in order, its `obj` result's, and
/// whether it is variadic.
#[derive(Clone, Copy, Debug)]
pub struct FnAbi {
    pub objs: u32,
    pub ret: Option<ObjAbi>,
    pub variadic: bool,
}

/// A call's C-ABI facts: its `obj` result's boundary, an indirect
/// signature's `obj` parameters' from [`Program::abi_objs`]`[objs]`, the
/// signature's variadic arity, and what the call states of its arguments
/// past the fixed parameters, `(argument, fact)` in
/// [`Program::tails`]`[tails.0..tails.1]`; `fixed` counts an indirect
/// signature's parameters.
#[derive(Clone, Copy, Debug)]
pub struct CallAbi {
    pub ret: Option<ObjAbi>,
    pub objs: u32,
    pub variadic: bool,
    pub fixed: u32,
    pub tails: (u32, u32),
}

/// What a call states of an argument past its fixed parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailFact {
    /// The classes of an object.
    Object(Classes),
    /// The type of a scalar, which a literal in its place does not tell.
    Scalar(Ty),
}

/// A literal's spelling class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LitKind {
    Int,
    F32,
    F64,
}

/// A wide literal: 20 bytes.
#[derive(Clone, Copy, Debug)]
pub struct Lit {
    pub bits: Bits,
    pub kind: LitKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    BitNot,
    /// The zero bits below the lowest set bit of a `u32` or `i64`; an
    /// unspecified value of a zero operand.
    Ctz,
    /// The zero bits above the highest set bit, as [`UnOp::Ctz`].
    Clz,
    /// The bytes of a 16-, 32- or 64-bit integer in reverse order.
    Bswap,
    /// The square root of a float, without the C library's `errno`.
    Sqrt,
    /// The integral value of a float below it, above it, toward zero and
    /// nearest (a half to the even one), where the platform has an
    /// instruction ([`Platform::rounds`]).
    Floor,
    Ceil,
    Truncate,
    Nearest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    UDiv,
    UMod,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    UShr,
    /// `add nowrap`, `sub nowrap` and `mul nowrap`: the exact result fits the
    /// type at its signedness, where `i64` is signed.
    AddNoWrap,
    SubNoWrap,
    MulNoWrap,
    /// `div exact` and `shr exact`: a division without a remainder.
    DivExact,
    ShrExact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pred {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Ult,
    Ule,
    Ugt,
    Uge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvOp {
    Sext,
    Zext,
    Trunc,
    SiToFp,
    UiToFp,
    FpToSi,
    FpToUi,
    FpExt,
    FpTrunc,
    /// `trunc exact`: a truncation that loses no set bit (the atomic
    /// extrema select their mask from a comparison's truth value).
    TruncExact,
}

/// One instruction: 24 bytes (unit test `records_are_compact`). `dst` is
/// the temporary the instruction defines.
#[derive(Clone, Copy, Debug)]
pub enum Inst {
    Unary {
        dst: u32,
        op: UnOp,
        ty: Ty,
        a: Operand,
    },
    Binary {
        dst: u32,
        op: BinOp,
        ty: Ty,
        a: Operand,
        b: Operand,
    },
    Cmp {
        dst: u32,
        pred: Pred,
        ty: Ty,
        a: Operand,
        b: Operand,
    },
    Convert {
        dst: u32,
        op: ConvOp,
        to: Ty,
        from: Ty,
        a: Operand,
    },
    Copy {
        dst: u32,
        ty: Ty,
        a: Operand,
    },
    /// Pointer `a`, which is not null.
    NonNull {
        dst: u32,
        a: Operand,
    },
    Load {
        dst: u32,
        ty: Ty,
        slot: u32,
    },
    Store {
        ty: Ty,
        value: Operand,
        slot: u32,
    },
    Addr {
        dst: u32,
        sym: Sym,
    },
    /// `%dst = addr @rg.data.N` of read-only data global `data`.
    DataAddr {
        dst: u32,
        data: u32,
    },
    /// `%dst = addr $slot`.
    SlotAddr {
        dst: u32,
        slot: u32,
    },
    /// `%dst = index u8 base, offset`: the address `offset` bytes on.
    Index {
        dst: u32,
        base: Operand,
        offset: Operand,
    },
    /// `%dst = index inbounds u8 base, offset`: the same in one allocation
    /// with `base`, or `base` itself.
    Element {
        dst: u32,
        base: Operand,
        offset: Operand,
    },
    /// `%dst = index ty base, offset`: the address `offset` elements of
    /// `ty` on (the volatile object transfers).
    IndexOf {
        dst: u32,
        ty: Ty,
        base: Operand,
        offset: Operand,
    },
    /// `%dst = vector OP a[, b][, immediate]`: [`VecOp`]; operands past
    /// its arity are unused.
    Vector {
        dst: u32,
        op: VecOp,
        a: Operand,
        b: Operand,
    },
    /// The product of `args[0]` and `args[1]` plus `args[2]`, rounded once
    /// (operands of [`Program::args`]): of the scalar type `ty`, or of the
    /// lanes of a `v128`, which are `f64` where `double`.
    Fused {
        dst: u32,
        ty: Ty,
        double: bool,
        args: u32,
    },
    /// `%dst = memory_size`, or `memory_grow more`: the pages, a `u32`, of
    /// the WebAssembly module's memory, before it has `more`. It is all ones
    /// if there cannot be so many.
    Pages {
        dst: u32,
        more: Option<Operand>,
    },
    /// `%dst = load ty ptr`.
    LoadPtr {
        dst: u32,
        ty: Ty,
        ptr: Operand,
    },
    /// `store ty value, ptr`.
    StorePtr {
        ty: Ty,
        value: Operand,
        ptr: Operand,
    },
    /// `copyobj SIZExALIGN src, dst` with [`Program::objs`] entry `obj`.
    CopyObj {
        obj: u32,
        src: Operand,
        dst: Operand,
    },
    /// `%dst = load volatile ty ptr`.
    LoadVolatile {
        dst: u32,
        ty: Ty,
        ptr: Operand,
    },
    /// `store volatile ty value, ptr`.
    StoreVolatile {
        ty: Ty,
        value: Operand,
        ptr: Operand,
    },
    /// `va_start list`: the C argument list at `list` starts at this
    /// variadic function's first further argument.
    VaStart {
        list: Operand,
    },
    /// `%dst = va_arg ty list`: the next argument of the C list at
    /// `list`, which moves on.
    VaArg {
        dst: u32,
        ty: Ty,
        list: Operand,
    },
    /// An atomic operation in [`Program::atomics`]; `dst` is unused for
    /// a store.
    Atomic {
        dst: u32,
        at: u32,
    },
    /// `asm @asmN(ptr)`: assembly block `asm` of [`Program::assemblies`]
    /// over one pointer operand (`black_box`); a fence's block takes
    /// none and ignores `ptr`.
    Asm {
        asm: u32,
        ptr: Operand,
    },
    /// `asm @asmN(args)`: inline assembly block `asm`
    /// ([`Assembly::Inline`]) over [`Program::args`]`[args..args +
    /// count]`.
    AsmCall {
        asm: u32,
        args: u32,
        count: u32,
    },
    /// A call site in [`Program::calls`]; `dst` is unused for `void`.
    Call {
        dst: u32,
        ret: Ty,
        call: u32,
    },
    /// `eh_try ^handler`: pushes a catch-style handler record (a hosted
    /// build's `catch_unwind` under `--panic=unwind`; `shared/lowir.md`,
    /// Exception Instructions).
    EhTry {
        handler: u32,
    },
    /// `eh_cleanup ^handler`: pushes a cleanup handler record (the
    /// landing pads in an unwinding body).
    EhCleanup {
        handler: u32,
    },
    /// `eh_end`: pops the innermost handler record on the normal path.
    EhEnd,
    /// `eh_catch_all, selector`: a handler clause matching every
    /// exception.
    EhCatchAll {
        selector: u32,
    },
    /// `%tN = exception ty`: the current exception's payload.
    Exception {
        dst: u32,
        ty: Ty,
    },
}

/// An atomic operation's kind (`shared/lowir.md`, Memory and
/// Addressing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomicKind {
    /// `atomic_load ty ptr, order`.
    Load,
    /// `atomic_store ty a, ptr, order`.
    Store,
    /// `atomic_exchange ty ptr, a, order`.
    Exchange,
    /// `atomic_compare_exchange ty ptr, a (the expected pointer), b,
    /// order, failure`.
    CompareExchange,
    /// `atomic_add_fetch ty ptr, a, order`.
    AddFetch,
    /// `atomic_thread_fence order`, without operands.
    Fence,
}

impl AtomicKind {
    /// Whether the operation has a result.
    pub fn defines(self) -> bool {
        !matches!(self, AtomicKind::Store | AtomicKind::Fence)
    }
}

/// An atomic operation's operands and orders (GNU encoding).
#[derive(Clone, Copy, Debug)]
pub struct AtomicOp {
    pub kind: AtomicKind,
    pub ty: Ty,
    pub ptr: Operand,
    pub a: Operand,
    pub b: Operand,
    pub order: u8,
    pub failure: u8,
}

/// A module-level assembly block `@asmN`: the reference's `black_box`
/// block, one read-write pointer operand in any general-purpose
/// register but `rbx`, `rbp` and `rsp`, an empty Intel template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assembly {
    BlackBox,
    /// A sequentially consistent fence (`atomic_fence::<SeqCst>`): the
    /// reference's `mfence` block, without operands.
    Fence,
    /// Any other fence: the reference's empty block, a compiler
    /// barrier.
    Barrier,
    /// AArch64's instruction barrier, its spin-loop hint
    /// (`llvm.aarch64.isb`).
    Isb,
    /// A spin-loop hint (core's `llvm.x86.sse2.pause`): the reference's
    /// `pause` block, without operands.
    Pause,
    /// A source `asm!` block: [`Program::inline_asms`]`[N]`, one per
    /// lowered block.
    Inline(u32),
}

/// An assembly block's invocation outside a function's blocks: its
/// block and arguments `args..args + count` of [`Program::args`].
#[derive(Clone, Copy, Debug)]
pub struct AsmUse {
    pub asm: u32,
    pub args: u32,
    pub count: u32,
}

/// What an assembly template is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsmDialect {
    Intel,
    Att,
    AArch64,
}

impl AsmDialect {
    /// That of the templates the compiler writes for `platform`: for
    /// WebAssembly, which has no registers, empty ones that take their
    /// operands in x86-64's, as the C++ frontend's do.
    pub fn of(platform: Platform) -> AsmDialect {
        match platform {
            Platform::X86_64Linux | Platform::Wasm32Wasi => AsmDialect::Intel,
            Platform::AArch64Linux => AsmDialect::AArch64,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            AsmDialect::Intel => "intel",
            AsmDialect::Att => "att",
            AsmDialect::AArch64 => "aarch64",
        }
    }
}

/// The names LowIR has for the general registers by number, those that only
/// AArch64 has among them.
pub const REGISTERS: [&str; 31] = [
    "rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13",
    "r14", "r15", "r16", "r17", "r18", "r19", "r20", "r21", "r22", "r23", "r24", "r25", "r26",
    "r27", "r28", "r29", "r30",
];

/// The vector registers' names.
pub const XMM: [&str; 32] = [
    "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6", "xmm7", "xmm8", "xmm9", "xmm10",
    "xmm11", "xmm12", "xmm13", "xmm14", "xmm15", "xmm16", "xmm17", "xmm18", "xmm19", "xmm20",
    "xmm21", "xmm22", "xmm23", "xmm24", "xmm25", "xmm26", "xmm27", "xmm28", "xmm29", "xmm30",
    "xmm31",
];

/// A source inline assembly template ([`crate::lower`]'s `asm`): the
/// backend's `assembly` definition (cppgm, "Assembly templates").
#[derive(Clone, Debug)]
pub struct InlineAsm {
    pub dialect: AsmDialect,
    /// The memory effect: `none`, `read` or `readwrite`.
    pub memory: &'static str,
    /// Property bits: side effect (1) or duplicable (2), stack (4), red
    /// zone (8), no return (32).
    pub properties: u8,
    /// State-read bits: the x87 and MXCSR controls (24), or none (a
    /// module block's).
    pub state_read: u8,
    /// State-write bits: flags, x87 and MXCSR status (7), or none.
    pub state_write: u8,
    /// The invocation's argument count.
    pub args: u32,
    pub operands: Vec<AsmOperand>,
    /// The registers clobbered outside any operand, one `clobber` line
    /// per bit: `st(0)`..`st(7)` (bits 0-7), `mm0`..`mm7` (8-15),
    /// `tmm0`..`tmm7` (16-23).
    pub clobbers: u32,
    pub pieces: Vec<AsmPiece>,
}

/// An assembly template's operand: its value type (`None` for a vector,
/// sized by `bytes`), its input and output-address argument indices
/// ([`crate::names::NONE`] for none), access bits (read 1, write 2),
/// whether its input argument addresses the value's storage, whether it
/// is written early, and its register choices.
#[derive(Clone, Copy, Debug)]
pub struct AsmOperand {
    pub ty: Option<Ty>,
    /// A vector operand's bytes (16 for `v128`; 8, 32 or 64 for an `obj<N
    /// x N>` in its `xmm` group), or a half float's 2.
    pub bytes: u8,
    pub input: u32,
    pub output: u32,
    pub access: u8,
    pub storage: bool,
    pub early: bool,
    pub regs: AsmRegs,
}

/// An operand's register groups.
#[derive(Clone, Copy, Debug)]
pub enum AsmRegs {
    /// The 13 allocatable general registers (`rbx`, `rbp`, `rsp` kept).
    General,
    /// `reg_abcd`'s allocatable `rax`, `rcx` and `rdx` (`rbx` kept).
    Abcd,
    /// `xmm0` .. `xmm15` (also a `ymm_reg` operand's, its view widened,
    /// as the reference writes them).
    Xmm,
    /// `zmm_reg`'s `xmm0` .. `xmm31`.
    Zmm,
    /// `kreg`'s `k1` .. `k7`.
    Kreg,
    /// AArch64's `x0` .. `x28` and its first `n` vector registers.
    ArmGeneral,
    ArmVector(u8),
    /// One register, by its 64-bit name.
    Fixed(&'static str),
    /// A `const` operand's immediate (alternative kind 4, an `i128`
    /// argument).
    Immediate,
    /// A `sym` operand's symbol (alternative kind 8, a function or global
    /// symbol argument).
    Symbol,
    /// A `label` operand's exit (alternative kind 16, its number as an
    /// `i32` argument).
    Label,
    /// The output that receives the number of the exit taken, which no
    /// register holds and the template does not name.
    Exit,
}

impl AsmRegs {
    /// The registers of `platform` that can hold any pointer
    /// ([`AsmDialect::of`]).
    pub fn general(platform: Platform) -> AsmRegs {
        match platform {
            Platform::X86_64Linux | Platform::Wasm32Wasi => AsmRegs::General,
            Platform::AArch64Linux => AsmRegs::ArmGeneral,
        }
    }

    /// The form of the operand's uses in the template: 1 for a bare value,
    /// 3 for a label, 0 for a register.
    pub fn form(self) -> u8 {
        match self {
            AsmRegs::Immediate | AsmRegs::Symbol => 1,
            AsmRegs::Label => 3,
            _ => 0,
        }
    }
}

/// A template piece: text, or an operand's register at `bits` (0 for
/// the operand's own view) from bit `shift` (8: `ah`'s high byte).
#[derive(Clone, Debug)]
pub enum AsmPiece {
    Text(Box<str>),
    Use { operand: u32, bits: u16, shift: u8 },
}

/// A call's callee and arguments: 24 bytes. An indirect call's signature
/// types start at `sig` in [`Program::types`], one per argument.
#[derive(Clone, Copy, Debug)]
pub struct CallSite {
    pub callee: Operand,
    pub args: u32,
    pub count: u32,
    /// `u32::MAX` for a direct call.
    pub sig: u32,
    pub noreturn: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    Jump(u32),
    Branch { cond: Operand, then: u32, els: u32 },
    Return { ty: Ty, value: Operand },
    ReturnVoid,
    Unreachable,
}

/// A block: its label, instructions `first..end` and terminator.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub label: u32,
    pub first: u32,
    pub end: u32,
    pub term: Term,
}

/// A function or declaration in print order.
#[derive(Clone, Copy, Debug)]
pub struct Function {
    pub sym: Sym,
    /// Parameter types at `params..params + param_count` in
    /// [`Program::types`]; slot types follow at `slots`.
    pub params: u32,
    pub param_count: u32,
    pub slots: u32,
    pub slot_count: u32,
    pub ret: Ty,
    /// The object descriptors of the [`Ty::Obj`] slots, in slot order,
    /// from this index of [`Program::objs`].
    pub objs: u32,
    pub noreturn: bool,
    pub entry: bool,
    /// Blocks `blocks..blocks_end`; a declaration has none.
    pub blocks: u32,
    pub blocks_end: u32,
    pub declare: bool,
    /// Its C-ABI facts in [`Program::fn_abis`], or `u32::MAX`.
    pub abi: u32,
    /// Whether a declaration is weak (`[binding=weak]`): an
    /// `extern_weak` static's function target.
    pub weak: bool,
}

/// A read-only data global `@rg.data.N`: an object of `size` bytes at
/// `align` whose items are `items..items_end` of [`Program::data`].
#[derive(Clone, Copy, Debug)]
pub struct Global {
    pub size: u64,
    pub align: u32,
    pub items: u32,
    pub items_end: u32,
    /// Whether the entry stores into it (a relocation at an unaligned
    /// offset); other globals are read-only.
    pub writable: bool,
    /// Whether every thread has its own (a `#[thread_local]` static).
    pub thread_local: bool,
    /// The vtable it is (`@rg.vtable.N`), or `u32::MAX` for a data
    /// global, numbered among the data globals.
    pub table: u32,
    /// Its linker name in [`Symbols::globals`] (a library's published
    /// static, an imported static), or `u32::MAX` for a numbered
    /// global.
    pub name: u32,
    /// Whether it is another crate's, declared without contents.
    pub declare: bool,
    /// Whether a declaration is weak (`[binding=weak]`): an
    /// `extern_weak` static's data target.
    pub weak: bool,
}

/// One item of a structured global: a scalar's unsigned bits at its
/// storage width, a run of zero bytes, or a pointer relocation to a data
/// global (`ptr addr @rg.data.N [+ ADDEND]`) or a procedure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataItem {
    Scalar { ty: Ty, bits: Bits },
    Zero(u64),
    Addr { global: u32, addend: u64 },
    Function(Sym),
}

/// The spellings of symbols other than the internal `rg.` numbering.
#[derive(Default)]
pub struct Symbols {
    /// The prefix of internal symbols (`rg.N`, `rg.data.N` and the
    /// remainder helpers): a library's `rgc$NAME$DISAMBIGUATOR$internal$`,
    /// where each part is `LEN_HEX` of its bytes; empty in a program.
    pub internal: String,
    /// The procedures with their own linker names: exported, public and
    /// foreign functions.
    pub named: crate::names::FxMap<Sym, String>,
    /// Per instance symbol, its definition and concrete body index.
    pub instances: Vec<(u32, u32)>,
    /// The instances shared between crates
    /// ([`crate::monomorphization::share`]): the crate that defines each,
    /// a place in `sharers`, and its key.
    pub shared: crate::names::FxMap<Sym, (u32, u64)>,
    /// The symbol prefixes of the crates that share instances with the
    /// unit, its own first.
    pub sharers: Vec<String>,
    /// The provider symbols of imported definitions with instances: an
    /// instance is `SYMBOL.iN`.
    pub imported: crate::names::FxMap<u32, String>,
    /// Per virtual call shim, its object shape and slot.
    pub virtuals: Vec<(u32, u32)>,
    /// Per closure, its number: its source position, or with a providing
    /// crate its place among the unit's closures.
    pub closures: Vec<u32>,
    /// The numbers of a hosted library's own functions; those of others are
    /// their definitions.
    pub declarations: Option<std::sync::Arc<crate::metadata::numbers::Declarations>>,
    /// Per intrinsic helper procedure, its name and its number `N` in
    /// `rg.intrinsic.NAME.tN`: the order of its first demand (the naming
    /// rule), not of its making (a constant's helper is made while it is
    /// evaluated, `function-pointers`).
    pub intrinsics: Vec<(&'static str, u32)>,
    /// The named globals' linker names ([`Global::name`]).
    pub globals: Vec<String>,
    /// The exact linker names (the unit's exported and foreign ones and
    /// its crate graph's published function and static symbols, used or
    /// not) spelled like a generated symbol (`rg.` or the internal
    /// prefix): a generated name one holds is respelled
    /// `rg.internal.K.NAME`. An object spelling's `K` skips only the
    /// names the program spells instead.
    pub reserved: crate::names::FxSet<String>,
}

/// A whole LowIR program.
#[derive(Default)]
pub struct Program {
    pub platform: Platform,
    pub(crate) native: Option<Box<convert::Bodies>>,
    pub symbols: Symbols,
    /// What the attributes of the unit's functions ask of the backend,
    /// by definition ([`crate::lints::linkage::HINT_INLINE`] and the
    /// others): a function and each of its instances carry them as
    /// `inline_hint`, `force_inline`, `no_inline` and `cold`.
    pub hints: crate::names::FxMap<u32, u8>,
    /// The object section `#[link_section]` names for each definition
    /// that has one, and for the globals of the statics among them.
    pub sections: crate::names::FxMap<u32, Box<str>>,
    pub global_sections: crate::names::FxMap<u32, Box<str>>,
    /// The declarations calls of a memory function ([`MEMORY_KERNELS`])
    /// reach: their C linkage makes the name the C library's to the
    /// backend, which then expands a call of a length it finds constant,
    /// and none unwinds.
    pub c_library: crate::names::FxMap<Sym, ()>,
    /// What definitions' pointer parameters point to, each by its type's
    /// index in [`Program::types`], in increasing order.
    pub param_facts: Vec<(u32, ParamFact)>,
    /// The definitions whose pointer result is never null.
    pub nonnull_results: crate::names::FxMap<Sym, ()>,
    /// Whether the unit states its object's bindings (`--emit-object`,
    /// or the text of the same unit, `--emit-lowir --object-view`): in a
    /// program, which no other unit's code can name the unnamed parts
    /// of, the procedures and globals without a linker name of their
    /// own bind internally, so the backend may inline one into its
    /// callers and drop it, or drop one nothing reaches. The course's
    /// LowIR text states none of this.
    pub object_view: bool,
    /// Whether the unit is a program: its entry is lowered.
    pub rooted: bool,
    /// The `global_asm!` blocks' invocations, printed after the functions
    /// as `assembly_global` lines.
    pub assembly_globals: Vec<AsmUse>,
    /// The naked functions' bodies by function index: each a
    /// declaration followed by its `assembly_function`.
    pub assembly_functions: crate::names::FxMap<u32, AsmUse>,
    /// Data globals in demand order, printed before the functions.
    pub globals: Vec<Global>,
    /// Assembly blocks in first-use order, printed after the globals.
    pub assemblies: Vec<Assembly>,
    /// The source inline assembly templates ([`Assembly::Inline`]).
    pub inline_asms: Vec<InlineAsm>,
    pub data: Vec<DataItem>,
    pub functions: Vec<Function>,
    pub blocks: Vec<Block>,
    pub insts: Vec<Inst>,
    pub calls: Vec<CallSite>,
    pub args: Vec<Operand>,
    pub lits: Vec<Lit>,
    pub types: Vec<Ty>,
    /// Object `(size, align)` descriptors of slots and transfers.
    pub objs: Vec<(u64, u32)>,
    /// The atomic operations ([`Inst::Atomic`]).
    pub atomics: Vec<AtomicOp>,
    /// The C-ABI object boundaries of functions and calls.
    pub abi_objs: Vec<ObjAbi>,
    pub fn_abis: Vec<FnAbi>,
    /// The C-ABI calls' facts, by increasing call index.
    pub call_abis: Vec<(u32, CallAbi)>,
    pub tails: Vec<(u32, TailFact)>,
    /// A library's evaluated scalar constants' little-endian value
    /// images, by definition, for its metadata; not printed.
    pub constants: crate::names::FxMap<u32, Vec<u8>>,
    /// The shared references to statics those images hold, by
    /// definition: each one's offset, target static and addend (`pub
    /// static FIELD: &u8 = &HIDDEN[1].values[2];`); not printed.
    pub static_pointers: crate::names::FxMap<u32, Vec<(u64, u32, u64)>>,
    /// A library's statics its body templates may read: those its unit
    /// defines under their path names, and foreign ones; not printed.
    pub statics: crate::names::FxMap<u32, ()>,
    /// What the names of the nested ones are numbered by; not printed.
    pub unnumbered: crate::metadata::export::Unnumbered,
    /// A source core's concrete functions its unit defines under their
    /// symbols for its clients to call; not printed.
    pub provided: crate::names::FxMap<u32, ()>,
    /// The functions and globals, by index, that name a procedure the
    /// unit could not make ([`refs`]); not printed.
    pub dead_functions: crate::names::FxMap<u32, ()>,
    pub dead_globals: crate::names::FxMap<u32, ()>,
}

/// What a pointer parameter is known to point to while the callee runs,
/// with a number of bytes that is not zero, if one is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamFact {
    /// The object the result is written to, which nothing else names.
    Result(u64),
    /// The object the result is written to, in a signature that states it
    /// for the calling convention only.
    Place,
    /// Bytes no other operand of the callee and nothing it loads names.
    Unaliased(u64),
    /// Bytes that may be read.
    Readable(u64),
}

impl ParamFact {
    pub fn bytes(self) -> u64 {
        match self {
            ParamFact::Place => 0,
            ParamFact::Result(bytes) | ParamFact::Unaliased(bytes) | ParamFact::Readable(bytes) => {
                bytes
            }
        }
    }
}

impl Program {
    /// The facts of the `count` parameters from type `first`, by their
    /// types' indices.
    pub fn facts_of(&self, first: u32, count: u32) -> &[(u32, ParamFact)] {
        let start = self.param_facts.partition_point(|&(at, _)| at < first);
        let facts = &self.param_facts[start..];
        &facts[..facts.partition_point(|&(at, _)| at < first + count)]
    }

    /// What procedure `sym`'s attributes ask of the backend: its
    /// definition's entry in [`Program::hints`], for a function or one
    /// of its instances, and nothing for any other procedure.
    pub fn hints_of(&self, sym: Sym) -> u8 {
        if self.hints.is_empty() {
            return 0;
        }
        self.hints
            .get(&self.definition_of(sym))
            .copied()
            .unwrap_or(0)
    }

    /// The section procedure `sym` is placed in, its definition's.
    pub fn section_of(&self, sym: Sym) -> Option<&str> {
        if self.sections.is_empty() {
            return None;
        }
        self.sections.get(&self.definition_of(sym)).map(|s| &**s)
    }

    /// The definition procedure `sym` is, or is an instance of.
    fn definition_of(&self, sym: Sym) -> u32 {
        match is_instance(sym) {
            true => self.symbols.instances[(sym - SYM_INST) as usize].0,
            false => sym,
        }
    }

    /// Whether the unit is a program whose unnamed parts bind
    /// internally ([`Program::object_view`]).
    fn private(&self) -> bool {
        self.object_view && self.rooted
    }

    /// Whether defined procedure `f` binds internally as an unnamed
    /// part of a program's object.
    pub fn private_function(&self, f: &Function) -> bool {
        !f.declare
            && !f.entry
            && !f.weak
            && !self.symbols.named.contains_key(&f.sym)
            && self.private()
    }

    /// Whether defined global `g` binds internally as an unnamed part of
    /// a program's object.
    pub fn private_global(&self, g: &Global) -> bool {
        !g.declare && g.name == u32::MAX && self.private()
    }

    /// An integer literal operand holding `bits`.
    pub fn int(&mut self, bits: u128) -> Operand {
        match u32::try_from(bits) {
            Ok(small) => Operand::Int(small),
            Err(_) => self.lit(bits, LitKind::Int),
        }
    }

    pub fn lit(&mut self, bits: u128, kind: LitKind) -> Operand {
        let at = self.lits.len() as u32;
        self.lits.push(Lit {
            bits: Bits::new(bits),
            kind,
        });
        Operand::Lit(at)
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, CallSite, Inst, Lit, Operand};

    #[test]
    fn records_are_compact() {
        assert_eq!(std::mem::size_of::<Operand>(), 8);
        assert_eq!(std::mem::size_of::<Option<Operand>>(), 8);
        assert_eq!(std::mem::size_of::<Inst>(), 24);
        assert_eq!(std::mem::size_of::<CallSite>(), 24);
        assert_eq!(std::mem::size_of::<Lit>(), 20);
        assert_eq!(std::mem::size_of::<Block>(), 28);
    }
}
