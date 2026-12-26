use std::ffi::CStr;

pub use super::ir_symbol_model_h::*;

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TypeKind(pub u8);

impl TypeKind {
    pub const Void: Self = Self(0);
    pub const I1: Self = Self(1);
    pub const I8: Self = Self(2);
    pub const U8: Self = Self(3);
    pub const I16: Self = Self(4);
    pub const U16: Self = Self(5);
    pub const I32: Self = Self(6);
    pub const U32: Self = Self(7);
    pub const I64: Self = Self(8);
    pub const I128: Self = Self(9);
    pub const F32: Self = Self(10);
    pub const F64: Self = Self(11);
    pub const F80: Self = Self(12);
    pub const Ptr: Self = Self(13);
    pub const V128: Self = Self(14);
    pub const Obj: Self = Self(15);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Opcode(pub u8);

impl Opcode {
    pub const Const: Self = Self(0);
    pub const Copy: Self = Self(1);
    pub const Phi: Self = Self(2);
    pub const Addr: Self = Self(3);
    pub const Load: Self = Self(4);
    pub const AtomicLoad: Self = Self(5);
    pub const Index: Self = Self(6);
    pub const Unary: Self = Self(7);
    pub const Binary: Self = Self(8);
    pub const Compare: Self = Self(9);
    pub const Select: Self = Self(10);
    pub const Convert: Self = Self(11);
    pub const Vector: Self = Self(12);
    pub const AtomicAddFetch: Self = Self(13);
    pub const AtomicExchange: Self = Self(14);
    pub const AtomicCompareExchange: Self = Self(15);
    pub const VaArg: Self = Self(16);
    pub const StackAlloc: Self = Self(17);
    pub const StackSave: Self = Self(18);
    pub const FrameAddress: Self = Self(19);
    pub const ReadMxcsr: Self = Self(20);
    pub const Call: Self = Self(21);
    pub const Exception: Self = Self(22);
    pub const ExceptionSelector: Self = Self(23);
    pub const Asm: Self = Self(24);
    pub const Store: Self = Self(25);
    pub const AtomicStore: Self = Self(26);
    pub const AtomicThreadFence: Self = Self(27);
    pub const AtomicSignalFence: Self = Self(28);
    pub const VaStart: Self = Self(29);
    pub const StackRestore: Self = Self(30);
    pub const WriteMxcsr: Self = Self(31);
    pub const CopyObject: Self = Self(32);
    pub const ZeroInit: Self = Self(33);
    pub const EhTry: Self = Self(34);
    pub const EhCleanup: Self = Self(35);
    pub const EhCatch: Self = Self(36);
    pub const EhFilter: Self = Self(37);
    pub const EhCatchAll: Self = Self(38);
    pub const EhEnd: Self = Self(39);
    pub const Throw: Self = Self(40);
    pub const Resume: Self = Self(41);
    pub const Jump: Self = Self(42);
    pub const Branch: Self = Self(43);
    pub const Switch: Self = Self(44);
    pub const IndirectJump: Self = Self(45);
    pub const Return: Self = Self(46);
    pub const Unreachable: Self = Self(47);
    // Single Wasm memory, measured in the target's page count type.
    pub const MemorySize: Self = Self(48);
    pub const MemoryGrow: Self = Self(49);
    pub const FenvBinary: Self = Self(50);
    pub const FenvCompare: Self = Self(51);
    pub const FenvCompareSignal: Self = Self(52);
    pub const FenvConvert: Self = Self(53);
    pub const FusedMultiplyAdd: Self = Self(54);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnaryOp(pub u8);

impl UnaryOp {
    pub const Neg: Self = Self(0);
    pub const Not: Self = Self(1);
    pub const BitNot: Self = Self(2);
    pub const ByteSwap: Self = Self(3);
    pub const CountTrailingZeros: Self = Self(4);
    pub const CountLeadingZeros: Self = Self(5);
    pub const Sqrt: Self = Self(6);
    pub const CountOnes: Self = Self(7);
    pub const IsConstant: Self = Self(8);
    pub const Floor: Self = Self(9);
    pub const Ceil: Self = Self(10);
    pub const Truncate: Self = Self(11);
    /// To the nearest integral value, a half to the even one.
    pub const Nearest: Self = Self(12);
}
impl UnaryOp {
    /// Whether the operation gives the integral value of a float in some direction.
    pub fn rounds(self) -> bool {
        (Self::Floor..=Self::Nearest).contains(&self)
    }
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BinaryOp(pub u8);

impl BinaryOp {
    pub const Add: Self = Self(0);

    pub const Sub: Self = Self(1);

    pub const Mul: Self = Self(2);

    pub const Div: Self = Self(3);

    pub const Mod: Self = Self(4);

    pub const UDiv: Self = Self(5);

    pub const UMod: Self = Self(6);

    pub const And: Self = Self(7);

    pub const Or: Self = Self(8);

    pub const Xor: Self = Self(9);

    pub const Shl: Self = Self(10);

    pub const Shr: Self = Self(11);

    pub const UShr: Self = Self(12);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ComparePredicate(pub u8);

impl ComparePredicate {
    pub const Eq: Self = Self(0);

    pub const Ne: Self = Self(1);

    pub const Lt: Self = Self(2);

    pub const Le: Self = Self(3);

    pub const Gt: Self = Self(4);

    pub const Ge: Self = Self(5);

    pub const Ult: Self = Self(6);

    pub const Ule: Self = Self(7);

    pub const Ugt: Self = Self(8);

    pub const Uge: Self = Self(9);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConvertOp(pub u8);

impl ConvertOp {
    pub const SExt: Self = Self(0);

    pub const ZExt: Self = Self(1);

    pub const Trunc: Self = Self(2);

    pub const SIToFP: Self = Self(3);

    pub const UIToFP: Self = Self(4);

    pub const FPToSI: Self = Self(5);

    pub const FPToUI: Self = Self(6);

    pub const FPExt: Self = Self(7);

    pub const FPTrunc: Self = Self(8);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MemoryOrder(pub u8);

impl MemoryOrder {
    pub const Relaxed: Self = Self(0);

    pub const Consume: Self = Self(1);

    pub const Acquire: Self = Self(2);

    pub const Release: Self = Self(3);

    pub const AcqRel: Self = Self(4);

    pub const SeqCst: Self = Self(5);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InstructionFlag(pub u8);

pub const IF_VOLATILE: InstructionFlag = InstructionFlag(1);

pub const IF_SIGNATURE: InstructionFlag = InstructionFlag(2);

pub const IF_COPY_ELISION: InstructionFlag = InstructionFlag(4);

pub const IF_SELECTOR: InstructionFlag = InstructionFlag(8);

pub const IF_EXACT: InstructionFlag = InstructionFlag(16);

pub const IF_NO_WRAP: InstructionFlag = InstructionFlag(32);

pub const IF_TYPED: InstructionFlag = InstructionFlag(64);

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ValueKind(pub u8);

impl ValueKind {
    pub const None: Self = Self(0);

    pub const Temp: Self = Self(1);

    pub const Slot: Self = Self(2);

    pub const Symbol: Self = Self(3);

    pub const Block: Self = Self(4);

    pub const Integer: Self = Self(5);

    pub const Float: Self = Self(6);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NamedLiteral(pub u8);

impl NamedLiteral {
    pub const Nullptr: Self = Self(0);

    pub const Infinity: Self = Self(1);

    pub const QuietNaN: Self = Self(2);

    pub const SignalingNaN: Self = Self(3);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Keyword(pub u8);

impl Keyword {
    pub const Declare: Self = Self(0);
    pub const Global: Self = Self(1);
    pub const Function: Self = Self(2);
    pub const Alias: Self = Self(3);
    pub const Object: Self = Self(4);
    pub const Slot: Self = Self(5);
    pub const Block: Self = Self(6);
    pub const Zero: Self = Self(7);
    pub const As: Self = Self(8);
    pub const DebugType: Self = Self(9);
    pub const DebugScope: Self = Self(10);
    pub const DebugLocal: Self = Self(11);
    pub const Assembly: Self = Self(12);
    pub const EquivalentEntry: Self = Self(13);
    pub const AssemblyFunction: Self = Self(14);
    pub const AssemblyGlobal: Self = Self(15);
    pub const CodeLabel: Self = Self(16);
    pub const Target: Self = Self(17);
    pub const ExceptionAbi: Self = Self(18);
    pub const Import: Self = Self(19);
    pub const Export: Self = Self(20);
    pub const Tail: Self = Self(21);
    pub const Unaligned: Self = Self(22);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GlobalInit(pub u8);

impl GlobalInit {
    pub const None: Self = Self(0);

    pub const Zero: Self = Self(1);

    pub const Constant: Self = Self(2);

    pub const Address: Self = Self(3);

    pub const Data: Self = Self(4);
}

/// Fixed-underlying C++ byte enum; unnamed byte values remain representable.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DataItemKind(pub u8);

impl DataItemKind {
    pub const Scalar: Self = Self(0);

    pub const Address: Self = Self(1);

    pub const Zero: Self = Self(2);

    pub const UnalignedAddress: Self = Self(3);
}

pub const kTypeKindCount: u32 = TypeKind::Obj.0 as u32 + 1;

pub const kOpcodeCount: u32 = Opcode::FusedMultiplyAdd.0 as u32 + 1;

pub const kUnaryOpCount: u32 = UnaryOp::Nearest.0 as u32 + 1;

pub const kBinaryOpCount: u32 = BinaryOp::UShr.0 as u32 + 1;

pub const kComparePredicateCount: u32 = ComparePredicate::Uge.0 as u32 + 1;

pub const kConvertOpCount: u32 = ConvertOp::FPTrunc.0 as u32 + 1;

pub const kMemoryOrderCount: u32 = MemoryOrder::SeqCst.0 as u32 + 1;

pub const kValueKindCount: u32 = ValueKind::Float.0 as u32 + 1;

pub const kNamedLiteralCount: u32 = NamedLiteral::SignalingNaN.0 as u32 + 1;

pub const kKeywordCount: u32 = Keyword::Unaligned.0 as u32 + 1;

pub fn spelling_TypeKind(value: TypeKind) -> &'static CStr {
    static kTypeKinds: [&CStr; kTypeKindCount as usize] = [
        c"void", c"i1", c"i8", c"u8", c"i16", c"u16", c"i32", c"u32", c"i64", c"i128", c"f32",
        c"f64", c"f80", c"ptr", c"v128", c"obj",
    ];
    kTypeKinds[value.0 as usize]
}

pub const fn spelling_Opcode(value: Opcode) -> &'static CStr {
    static kOpcodes: [&CStr; kOpcodeCount as usize] = [
        c"const",
        c"copy",
        c"phi",
        c"addr",
        c"load",
        c"atomic_load",
        c"index",
        c"unary",
        c"binary",
        c"cmp",
        c"select",
        c"convert",
        c"vector",
        c"atomic_add_fetch",
        c"atomic_exchange",
        c"atomic_compare_exchange",
        c"va_arg",
        c"stack_alloc",
        c"stack_save",
        c"frame_address",
        c"read_mxcsr",
        c"call",
        c"exception",
        c"exception_selector",
        c"asm",
        c"store",
        c"atomic_store",
        c"atomic_thread_fence",
        c"atomic_signal_fence",
        c"va_start",
        c"stack_restore",
        c"write_mxcsr",
        c"copyobj",
        c"zeroinit",
        c"eh_try",
        c"eh_cleanup",
        c"eh_catch",
        c"eh_filter",
        c"eh_catch_all",
        c"eh_end",
        c"throw",
        c"resume",
        c"jump",
        c"branch",
        c"switch",
        c"indirect_jump",
        c"return",
        c"unreachable",
        c"memory_size",
        c"memory_grow",
        c"fenv_binary",
        c"fenv_cmp",
        c"fenv_cmp_signal",
        c"fenv_convert",
        c"fma",
    ];
    kOpcodes[value.0 as usize]
}

pub const fn spelling_UnaryOp(value: UnaryOp) -> &'static CStr {
    static kUnaryOps: [&CStr; kUnaryOpCount as usize] = [
        c"neg",
        c"not",
        c"bitnot",
        c"bswap",
        c"ctz",
        c"clz",
        c"sqrt",
        c"popcount",
        c"isconstant",
        c"floor",
        c"ceil",
        c"ftrunc",
        c"nearest",
    ];
    kUnaryOps[value.0 as usize]
}

pub const fn spelling_BinaryOp(value: BinaryOp) -> &'static CStr {
    static kBinaryOps: [&CStr; kBinaryOpCount as usize] = [
        c"add", c"sub", c"mul", c"div", c"mod", c"udiv", c"umod", c"and", c"or", c"xor", c"shl",
        c"shr", c"ushr",
    ];
    kBinaryOps[value.0 as usize]
}

pub const fn spelling_ComparePredicate(value: ComparePredicate) -> &'static CStr {
    static kComparePredicates: [&CStr; kComparePredicateCount as usize] = [
        c"eq", c"ne", c"lt", c"le", c"gt", c"ge", c"ult", c"ule", c"ugt", c"uge",
    ];
    kComparePredicates[value.0 as usize]
}

pub const fn spelling_ConvertOp(value: ConvertOp) -> &'static CStr {
    static kConvertOps: [&CStr; kConvertOpCount as usize] = [
        c"sext", c"zext", c"trunc", c"sitofp", c"uitofp", c"fptosi", c"fptoui", c"fpext",
        c"fptrunc",
    ];
    kConvertOps[value.0 as usize]
}

pub fn spelling_NamedLiteral(value: NamedLiteral) -> &'static CStr {
    static kNamedLiterals: [&CStr; kNamedLiteralCount as usize] =
        [c"nullptr", c"inf", c"nan", c"snan"];
    kNamedLiterals[value.0 as usize]
}

pub fn spelling_Keyword(value: Keyword) -> &'static CStr {
    static kKeywords: [&CStr; kKeywordCount as usize] = [
        c"declare",
        c"global",
        c"function",
        c"alias",
        c"object",
        c"slot",
        c"block",
        c"zero",
        c"as",
        c"debug_type",
        c"debug_scope",
        c"debug_local",
        c"assembly",
        c"equivalent_entry",
        c"assembly_function",
        c"assembly_global",
        c"code_label",
        c"target",
        c"exception_abi",
        c"import",
        c"export",
        c"tail",
        c"unaligned",
    ];
    kKeywords[value.0 as usize]
}

detail::spelling_parser!(
    from_spelling_TypeKind,
    TypeKind,
    spelling_TypeKind,
    0,
    TypeKind::Obj.0 as u32
);
detail::spelling_parser!(
    from_spelling_Opcode,
    Opcode,
    spelling_Opcode,
    0,
    kOpcodeCount
);
detail::spelling_parser!(
    from_spelling_UnaryOp,
    UnaryOp,
    spelling_UnaryOp,
    0,
    kUnaryOpCount
);
detail::spelling_parser!(
    from_spelling_BinaryOp,
    BinaryOp,
    spelling_BinaryOp,
    0,
    kBinaryOpCount
);
detail::spelling_parser!(
    from_spelling_ComparePredicate,
    ComparePredicate,
    spelling_ComparePredicate,
    0,
    kComparePredicateCount
);
detail::spelling_parser!(
    from_spelling_ConvertOp,
    ConvertOp,
    spelling_ConvertOp,
    0,
    kConvertOpCount
);
detail::spelling_parser!(
    from_spelling_Keyword,
    Keyword,
    spelling_Keyword,
    0,
    kKeywordCount
);

/// C++'s 8/8/48-bit fields in the pinned little-endian 64-bit storage unit.
/// Accessors preserve field widths; writes truncate just as bitfield assignment.
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct Type(pub u64);
impl Type {
    /// Types accepted as phi results by validation and slot promotion.
    #[inline]
    pub fn is_phi_type(self) -> bool {
        matches!(
            self.kind(),
            TypeKind::I1
                | TypeKind::I8
                | TypeKind::U8
                | TypeKind::I16
                | TypeKind::U16
                | TypeKind::I32
                | TypeKind::U32
                | TypeKind::I64
                | TypeKind::F32
                | TypeKind::F64
                | TypeKind::Ptr
                | TypeKind::V128
        )
    }

    pub fn kind_bits(&self) -> u64 {
        self.0 & 0xff
    }
    pub fn align_log2(&self) -> u64 {
        (self.0 >> 8) & 0xff
    }
    pub fn bytes(&self) -> u64 {
        self.0 >> 16
    }
    pub fn set_kind_bits(&mut self, value: u64) {
        self.0 = (self.0 & !0xff) | (value & 0xff);
    }
    pub fn set_align_log2(&mut self, value: u64) {
        self.0 = (self.0 & !0xff00) | ((value & 0xff) << 8);
    }
    pub fn set_bytes(&mut self, value: u64) {
        self.0 = (self.0 & 0xffff) | ((value & 0xffffffffffff) << 16);
    }
    pub fn kind(&self) -> TypeKind {
        TypeKind(self.kind_bits() as u8)
    }
    pub fn scalar(kind: TypeKind) -> Self {
        let mut r#type = Self(0);
        r#type.set_kind_bits(kind.0 as u64);
        r#type.set_align_log2(0);
        r#type.set_bytes(0);
        r#type
    }
    pub fn pointer(bytes: u32) -> Self {
        let mut t = Self::scalar(TypeKind::Ptr);
        t.set_bytes(if bytes == 8 { 0 } else { bytes as u64 });
        t
    }
    pub fn pointer_bytes(&self) -> u32 {
        if self.bytes() == 0 {
            8
        } else {
            self.bytes() as u32
        }
    }

    pub fn object(bytes: u64, align_log2: u32) -> Self {
        let mut r#type = Self(0);
        r#type.set_kind_bits(TypeKind::Obj.0 as u64);
        r#type.set_align_log2(align_log2 as u64);
        r#type.set_bytes(bytes);
        r#type
    }
    pub fn is_void(&self) -> bool {
        self.kind() == TypeKind::Void
    }
    pub fn is_integer(&self) -> bool {
        self.kind() >= TypeKind::I1 && self.kind() <= TypeKind::I128
    }
    pub fn is_float(&self) -> bool {
        self.kind() >= TypeKind::F32 && self.kind() <= TypeKind::F80
    }
    pub fn is_pointer(&self) -> bool {
        self.kind() == TypeKind::Ptr
    }
    pub fn is_vector(&self) -> bool {
        self.kind() == TypeKind::V128
    }
    pub fn is_object(&self) -> bool {
        self.kind() == TypeKind::Obj
    }
}
impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        self.kind_bits() == other.kind_bits()
            && self.align_log2() == other.align_log2()
            && self.bytes() == other.bytes()
    }
}
impl Eq for Type {}
const _: () = assert!(std::mem::size_of::<Type>() == 8);
const _: () = assert!(std::mem::align_of::<Type>() == 8);
const _: () = assert!(cfg!(target_endian = "little"));

pub fn integer_bits(kind: TypeKind) -> u32 {
    match kind {
        TypeKind::I1 => 1,
        TypeKind::I8 | TypeKind::U8 => 8,
        TypeKind::I16 | TypeKind::U16 => 16,
        TypeKind::I32 | TypeKind::U32 => 32,
        TypeKind::I64 => 64,
        TypeKind::I128 => 128,
        _ => 0,
    }
}
pub fn is_unsigned(kind: TypeKind) -> bool {
    kind == TypeKind::U8 || kind == TypeKind::U16 || kind == TypeKind::U32
}
pub fn float_rank(kind: TypeKind) -> u32 {
    if kind == TypeKind::F32 {
        1
    } else if kind == TypeKind::F64 {
        2
    } else if kind == TypeKind::F80 {
        3
    } else {
        0
    }
}
/// As in C++, object alignment queries require align_log2 < 32 (1u shift).
pub fn data_alignment(r#type: Type) -> u32 {
    match r#type.kind() {
        TypeKind::Void | TypeKind::I1 | TypeKind::I8 | TypeKind::U8 => 1,
        TypeKind::I16 | TypeKind::U16 => 2,
        TypeKind::I32 | TypeKind::U32 | TypeKind::F32 => 4,
        TypeKind::Ptr => r#type.pointer_bytes(),
        TypeKind::I128 | TypeKind::F80 | TypeKind::V128 => 16,
        TypeKind::Obj => 1u32 << r#type.align_log2(),
        _ => 8,
    }
}
pub fn is_terminator(op: Opcode) -> bool {
    op >= Opcode::Throw && op <= Opcode::Unreachable
}
pub fn defines_value(op: Opcode) -> bool {
    op <= Opcode::ExceptionSelector || (op >= Opcode::MemorySize && op <= Opcode::FusedMultiplyAdd)
}
pub fn is_fenv_compare(op: Opcode) -> bool {
    op == Opcode::FenvCompare || op == Opcode::FenvCompareSignal
}
pub fn is_compare(op: Opcode) -> bool {
    op == Opcode::Compare || is_fenv_compare(op)
}
pub fn is_conversion(op: Opcode) -> bool {
    op == Opcode::Convert || op == Opcode::FenvConvert
}
pub fn is_floating_conversion(op: ConvertOp) -> bool {
    op >= ConvertOp::SIToFP
}
pub fn is_eh_marker(op: Opcode) -> bool {
    op >= Opcode::EhTry && op <= Opcode::EhEnd
}
pub fn swapped(predicate: ComparePredicate) -> ComparePredicate {
    static kSwapped: [ComparePredicate; kComparePredicateCount as usize] = [
        ComparePredicate::Eq,
        ComparePredicate::Ne,
        ComparePredicate::Gt,
        ComparePredicate::Ge,
        ComparePredicate::Lt,
        ComparePredicate::Le,
        ComparePredicate::Ugt,
        ComparePredicate::Uge,
        ComparePredicate::Ult,
        ComparePredicate::Ule,
    ];
    kSwapped[predicate.0 as usize]
}
pub fn inverted(predicate: ComparePredicate) -> ComparePredicate {
    static kInverted: [ComparePredicate; kComparePredicateCount as usize] = [
        ComparePredicate::Ne,
        ComparePredicate::Eq,
        ComparePredicate::Ge,
        ComparePredicate::Gt,
        ComparePredicate::Le,
        ComparePredicate::Lt,
        ComparePredicate::Uge,
        ComparePredicate::Ugt,
        ComparePredicate::Ule,
        ComparePredicate::Ult,
    ];
    kInverted[predicate.0 as usize]
}
pub fn spelling_InstructionFlag(flag: InstructionFlag) -> Option<&'static CStr> {
    match flag {
        IF_VOLATILE => Some(c"volatile"),
        IF_EXACT => Some(c"exact"),
        IF_NO_WRAP => Some(c"nowrap"),
        IF_TYPED => Some(c"typed"),
        IF_NONNULL => Some(c"nonnull"),
        _ => None,
    }
}
pub fn from_spelling_InstructionFlag(
    text: &[u8],
    length: usize,
    flag: &mut InstructionFlag,
) -> bool {
    let words = [IF_VOLATILE, IF_EXACT, IF_NO_WRAP, IF_TYPED, IF_NONNULL];
    let mut i = 0u32;
    while i < 5 {
        if detail::same_spelling(
            spelling_InstructionFlag(words[i as usize]).unwrap(),
            text,
            length,
        ) {
            *flag = words[i as usize];
            return true;
        }
        i += 1;
    }
    false
}
pub fn sigil(kind: ValueKind) -> i8 {
    static kSigils: [i8; kValueKindCount as usize] =
        [0, b'%' as i8, b'$' as i8, b'@' as i8, b'^' as i8, 0, 0];
    kSigils[kind.0 as usize]
}
pub fn value_kind_of_sigil(c: i8) -> ValueKind {
    if c == b'%' as i8 {
        ValueKind::Temp
    } else if c == b'$' as i8 {
        ValueKind::Slot
    } else if c == b'@' as i8 {
        ValueKind::Symbol
    } else if c == b'^' as i8 {
        ValueKind::Block
    } else {
        ValueKind::None
    }
}
pub fn alternate_spelling(literal: NamedLiteral) -> Option<&'static CStr> {
    static kAlternates: [Option<&CStr>; kNamedLiteralCount as usize] =
        [None, Some(c"INFINITY"), Some(c"NAN"), Some(c"SNAN")];
    kAlternates[literal.0 as usize]
}
pub fn from_spelling_NamedLiteral(text: &[u8], length: usize, literal: &mut NamedLiteral) -> bool {
    let mut i = 0u32;
    while i < kNamedLiteralCount {
        let candidate = NamedLiteral(i as u8);
        let alternate = alternate_spelling(candidate);
        if detail::same_spelling(spelling_NamedLiteral(candidate), text, length)
            || (alternate.is_some() && detail::same_spelling(alternate.unwrap(), text, length))
        {
            *literal = candidate;
            return true;
        }
        i += 1;
    }
    false
}
pub fn float_suffix_kind(suffix: &[u8], length: usize) -> TypeKind {
    if length == 0 {
        return TypeKind::Void;
    }
    if length == 1 && (suffix[0] == b'f' || suffix[0] == b'F') {
        return TypeKind::F32;
    }
    if length == 1 && (suffix[0] == b'l' || suffix[0] == b'L') {
        return TypeKind::F80;
    }
    TypeKind::Obj
}
pub fn float_suffix(kind: TypeKind) -> &'static CStr {
    if kind == TypeKind::F32 {
        c"f"
    } else if kind == TypeKind::F80 {
        c"L"
    } else {
        c""
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VectorShape(pub u8);

impl VectorShape {
    pub const Binary: Self = Self(0);
    pub const Unary: Self = Self(1);
    pub const BinaryImmediate: Self = Self(2);
    pub const UnaryImmediate: Self = Self(3);
    pub const Blend: Self = Self(4);
    pub const Mask: Self = Self(5);
    pub const Test: Self = Self(6);
    pub const Zero: Self = Self(7);
    pub const FromScalar: Self = Self(8);
    pub const ToScalar: Self = Self(9);
    /// Three vectors: the product of the first two and the sum with the
    /// third, rounded once.
    pub const Fused: Self = Self(10);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VectorOp(pub u8);

impl VectorOp {
    pub const Addps: Self = Self(0);
    pub const Addpd: Self = Self(1);
    pub const Addss: Self = Self(2);
    pub const Addsd: Self = Self(3);
    pub const Subps: Self = Self(4);
    pub const Subpd: Self = Self(5);
    pub const Subss: Self = Self(6);
    pub const Subsd: Self = Self(7);
    pub const Mulps: Self = Self(8);
    pub const Mulpd: Self = Self(9);
    pub const Mulss: Self = Self(10);
    pub const Mulsd: Self = Self(11);
    pub const Divps: Self = Self(12);
    pub const Divpd: Self = Self(13);
    pub const Divss: Self = Self(14);
    pub const Divsd: Self = Self(15);
    pub const Minps: Self = Self(16);
    pub const Minpd: Self = Self(17);
    pub const Minss: Self = Self(18);
    pub const Minsd: Self = Self(19);
    pub const Maxps: Self = Self(20);
    pub const Maxpd: Self = Self(21);
    pub const Maxss: Self = Self(22);
    pub const Maxsd: Self = Self(23);
    pub const Andps: Self = Self(24);
    pub const Andpd: Self = Self(25);
    pub const Andnps: Self = Self(26);
    pub const Andnpd: Self = Self(27);
    pub const Orps: Self = Self(28);
    pub const Orpd: Self = Self(29);
    pub const Xorps: Self = Self(30);
    pub const Xorpd: Self = Self(31);
    pub const Sqrtss: Self = Self(32);
    pub const Sqrtsd: Self = Self(33);
    pub const Rcpss: Self = Self(34);
    pub const Rsqrtss: Self = Self(35);
    pub const Cvtss2sd: Self = Self(36);
    pub const Cvtsd2ss: Self = Self(37);
    pub const Movss: Self = Self(38);
    pub const Movsd: Self = Self(39);
    pub const Movhlps: Self = Self(40);
    pub const Movlhps: Self = Self(41);
    pub const Unpcklps: Self = Self(42);
    pub const Unpcklpd: Self = Self(43);
    pub const Unpckhps: Self = Self(44);
    pub const Unpckhpd: Self = Self(45);
    pub const Addsubps: Self = Self(46);
    pub const Addsubpd: Self = Self(47);
    pub const Haddps: Self = Self(48);
    pub const Haddpd: Self = Self(49);
    pub const Hsubps: Self = Self(50);
    pub const Hsubpd: Self = Self(51);
    pub const Paddb: Self = Self(52);
    pub const Paddw: Self = Self(53);
    pub const Paddd: Self = Self(54);
    pub const Paddq: Self = Self(55);
    pub const Psubb: Self = Self(56);
    pub const Psubw: Self = Self(57);
    pub const Psubd: Self = Self(58);
    pub const Psubq: Self = Self(59);
    pub const Paddsb: Self = Self(60);
    pub const Paddsw: Self = Self(61);
    pub const Paddusb: Self = Self(62);
    pub const Paddusw: Self = Self(63);
    pub const Psubsb: Self = Self(64);
    pub const Psubsw: Self = Self(65);
    pub const Psubusb: Self = Self(66);
    pub const Psubusw: Self = Self(67);
    pub const Pavgb: Self = Self(68);
    pub const Pavgw: Self = Self(69);
    pub const Pmullw: Self = Self(70);
    pub const Pmulld: Self = Self(71);
    pub const Pmulhw: Self = Self(72);
    pub const Pmulhuw: Self = Self(73);
    pub const Pmulhrsw: Self = Self(74);
    pub const Pmuludq: Self = Self(75);
    pub const Pmuldq: Self = Self(76);
    pub const Pmaddwd: Self = Self(77);
    pub const Pmaddubsw: Self = Self(78);
    pub const Psadbw: Self = Self(79);
    pub const Pmaxsb: Self = Self(80);
    pub const Pmaxsw: Self = Self(81);
    pub const Pmaxsd: Self = Self(82);
    pub const Pmaxub: Self = Self(83);
    pub const Pmaxuw: Self = Self(84);
    pub const Pmaxud: Self = Self(85);
    pub const Pminsb: Self = Self(86);
    pub const Pminsw: Self = Self(87);
    pub const Pminsd: Self = Self(88);
    pub const Pminub: Self = Self(89);
    pub const Pminuw: Self = Self(90);
    pub const Pminud: Self = Self(91);
    pub const Pand: Self = Self(92);
    pub const Pandn: Self = Self(93);
    pub const Por: Self = Self(94);
    pub const Pxor: Self = Self(95);
    pub const Pcmpeqb: Self = Self(96);
    pub const Pcmpeqw: Self = Self(97);
    pub const Pcmpeqd: Self = Self(98);
    pub const Pcmpeqq: Self = Self(99);
    pub const Pcmpgtb: Self = Self(100);
    pub const Pcmpgtw: Self = Self(101);
    pub const Pcmpgtd: Self = Self(102);
    pub const Pcmpgtq: Self = Self(103);
    pub const Psllw: Self = Self(104);
    pub const Pslld: Self = Self(105);
    pub const Psllq: Self = Self(106);
    pub const Psrlw: Self = Self(107);
    pub const Psrld: Self = Self(108);
    pub const Psrlq: Self = Self(109);
    pub const Psraw: Self = Self(110);
    pub const Psrad: Self = Self(111);
    pub const Packsswb: Self = Self(112);
    pub const Packssdw: Self = Self(113);
    pub const Packuswb: Self = Self(114);
    pub const Packusdw: Self = Self(115);
    pub const Punpcklbw: Self = Self(116);
    pub const Punpcklwd: Self = Self(117);
    pub const Punpckldq: Self = Self(118);
    pub const Punpcklqdq: Self = Self(119);
    pub const Punpckhbw: Self = Self(120);
    pub const Punpckhwd: Self = Self(121);
    pub const Punpckhdq: Self = Self(122);
    pub const Punpckhqdq: Self = Self(123);
    pub const Pshufb: Self = Self(124);
    pub const Psignb: Self = Self(125);
    pub const Psignw: Self = Self(126);
    pub const Psignd: Self = Self(127);
    pub const Phaddw: Self = Self(128);
    pub const Phaddd: Self = Self(129);
    pub const Phaddsw: Self = Self(130);
    pub const Phsubw: Self = Self(131);
    pub const Phsubd: Self = Self(132);
    pub const Phsubsw: Self = Self(133);
    pub const Sqrtps: Self = Self(134);
    pub const Sqrtpd: Self = Self(135);
    pub const Rcpps: Self = Self(136);
    pub const Rsqrtps: Self = Self(137);
    pub const Movshdup: Self = Self(138);
    pub const Movsldup: Self = Self(139);
    pub const Movddup: Self = Self(140);
    pub const Phminposuw: Self = Self(141);
    pub const Pabsb: Self = Self(142);
    pub const Pabsw: Self = Self(143);
    pub const Pabsd: Self = Self(144);
    pub const Pmovsxbw: Self = Self(145);
    pub const Pmovsxbd: Self = Self(146);
    pub const Pmovsxbq: Self = Self(147);
    pub const Pmovsxwd: Self = Self(148);
    pub const Pmovsxwq: Self = Self(149);
    pub const Pmovsxdq: Self = Self(150);
    pub const Pmovzxbw: Self = Self(151);
    pub const Pmovzxbd: Self = Self(152);
    pub const Pmovzxbq: Self = Self(153);
    pub const Pmovzxwd: Self = Self(154);
    pub const Pmovzxwq: Self = Self(155);
    pub const Pmovzxdq: Self = Self(156);
    pub const Cvtdq2ps: Self = Self(157);
    pub const Cvtdq2pd: Self = Self(158);
    pub const Cvtps2dq: Self = Self(159);
    pub const Cvttps2dq: Self = Self(160);
    pub const Cvtpd2dq: Self = Self(161);
    pub const Cvttpd2dq: Self = Self(162);
    pub const Cvtps2pd: Self = Self(163);
    pub const Cvtpd2ps: Self = Self(164);
    pub const Cmpps: Self = Self(165);
    pub const Cmppd: Self = Self(166);
    pub const Cmpss: Self = Self(167);
    pub const Cmpsd: Self = Self(168);
    pub const Shufps: Self = Self(169);
    pub const Shufpd: Self = Self(170);
    pub const Palignr: Self = Self(171);
    pub const Blendps: Self = Self(172);
    pub const Blendpd: Self = Self(173);
    pub const Pblendw: Self = Self(174);
    pub const Pclmulqdq: Self = Self(175);
    pub const Dpps: Self = Self(176);
    pub const Dppd: Self = Self(177);
    pub const Insertps: Self = Self(178);
    pub const Roundps: Self = Self(179);
    pub const Roundpd: Self = Self(180);
    pub const Roundss: Self = Self(181);
    pub const Roundsd: Self = Self(182);
    pub const Pshufd: Self = Self(183);
    pub const Pshuflw: Self = Self(184);
    pub const Pshufhw: Self = Self(185);
    pub const Psllwi: Self = Self(186);
    pub const Pslldi: Self = Self(187);
    pub const Psllqi: Self = Self(188);
    pub const Psrlwi: Self = Self(189);
    pub const Psrldi: Self = Self(190);
    pub const Psrlqi: Self = Self(191);
    pub const Psrawi: Self = Self(192);
    pub const Psradi: Self = Self(193);
    pub const Pslldq: Self = Self(194);
    pub const Psrldq: Self = Self(195);
    pub const Blendvps: Self = Self(196);
    pub const Blendvpd: Self = Self(197);
    pub const Pblendvb: Self = Self(198);
    pub const Movmskps: Self = Self(199);
    pub const Movmskpd: Self = Self(200);
    pub const Pmovmskb: Self = Self(201);
    pub const Ptestz: Self = Self(202);
    pub const Ptestc: Self = Self(203);
    pub const Ptestnzc: Self = Self(204);
    pub const Pzero: Self = Self(205);
    pub const Fromf32: Self = Self(206);
    pub const Fromf64: Self = Self(207);
    pub const Fromi32: Self = Self(208);
    pub const Fromi64: Self = Self(209);
    pub const Tof32: Self = Self(210);
    pub const Tof64: Self = Self(211);
    pub const Toi32: Self = Self(212);
    pub const Toi64: Self = Self(213);
    pub const Fmaddps: Self = Self(214);
    pub const Fmaddpd: Self = Self(215);
}

pub const kVectorOpCount: u32 = VectorOp::Fmaddpd.0 as u32 + 1;

pub fn spelling_VectorOp(op: VectorOp) -> &'static CStr {
    static kVectorOps: [&CStr; kVectorOpCount as usize] = [
        c"addps",
        c"addpd",
        c"addss",
        c"addsd",
        c"subps",
        c"subpd",
        c"subss",
        c"subsd",
        c"mulps",
        c"mulpd",
        c"mulss",
        c"mulsd",
        c"divps",
        c"divpd",
        c"divss",
        c"divsd",
        c"minps",
        c"minpd",
        c"minss",
        c"minsd",
        c"maxps",
        c"maxpd",
        c"maxss",
        c"maxsd",
        c"andps",
        c"andpd",
        c"andnps",
        c"andnpd",
        c"orps",
        c"orpd",
        c"xorps",
        c"xorpd",
        c"sqrtss",
        c"sqrtsd",
        c"rcpss",
        c"rsqrtss",
        c"cvtss2sd",
        c"cvtsd2ss",
        c"movss",
        c"movsd",
        c"movhlps",
        c"movlhps",
        c"unpcklps",
        c"unpcklpd",
        c"unpckhps",
        c"unpckhpd",
        c"addsubps",
        c"addsubpd",
        c"haddps",
        c"haddpd",
        c"hsubps",
        c"hsubpd",
        c"paddb",
        c"paddw",
        c"paddd",
        c"paddq",
        c"psubb",
        c"psubw",
        c"psubd",
        c"psubq",
        c"paddsb",
        c"paddsw",
        c"paddusb",
        c"paddusw",
        c"psubsb",
        c"psubsw",
        c"psubusb",
        c"psubusw",
        c"pavgb",
        c"pavgw",
        c"pmullw",
        c"pmulld",
        c"pmulhw",
        c"pmulhuw",
        c"pmulhrsw",
        c"pmuludq",
        c"pmuldq",
        c"pmaddwd",
        c"pmaddubsw",
        c"psadbw",
        c"pmaxsb",
        c"pmaxsw",
        c"pmaxsd",
        c"pmaxub",
        c"pmaxuw",
        c"pmaxud",
        c"pminsb",
        c"pminsw",
        c"pminsd",
        c"pminub",
        c"pminuw",
        c"pminud",
        c"pand",
        c"pandn",
        c"por",
        c"pxor",
        c"pcmpeqb",
        c"pcmpeqw",
        c"pcmpeqd",
        c"pcmpeqq",
        c"pcmpgtb",
        c"pcmpgtw",
        c"pcmpgtd",
        c"pcmpgtq",
        c"psllw",
        c"pslld",
        c"psllq",
        c"psrlw",
        c"psrld",
        c"psrlq",
        c"psraw",
        c"psrad",
        c"packsswb",
        c"packssdw",
        c"packuswb",
        c"packusdw",
        c"punpcklbw",
        c"punpcklwd",
        c"punpckldq",
        c"punpcklqdq",
        c"punpckhbw",
        c"punpckhwd",
        c"punpckhdq",
        c"punpckhqdq",
        c"pshufb",
        c"psignb",
        c"psignw",
        c"psignd",
        c"phaddw",
        c"phaddd",
        c"phaddsw",
        c"phsubw",
        c"phsubd",
        c"phsubsw",
        c"sqrtps",
        c"sqrtpd",
        c"rcpps",
        c"rsqrtps",
        c"movshdup",
        c"movsldup",
        c"movddup",
        c"phminposuw",
        c"pabsb",
        c"pabsw",
        c"pabsd",
        c"pmovsxbw",
        c"pmovsxbd",
        c"pmovsxbq",
        c"pmovsxwd",
        c"pmovsxwq",
        c"pmovsxdq",
        c"pmovzxbw",
        c"pmovzxbd",
        c"pmovzxbq",
        c"pmovzxwd",
        c"pmovzxwq",
        c"pmovzxdq",
        c"cvtdq2ps",
        c"cvtdq2pd",
        c"cvtps2dq",
        c"cvttps2dq",
        c"cvtpd2dq",
        c"cvttpd2dq",
        c"cvtps2pd",
        c"cvtpd2ps",
        c"cmpps",
        c"cmppd",
        c"cmpss",
        c"cmpsd",
        c"shufps",
        c"shufpd",
        c"palignr",
        c"blendps",
        c"blendpd",
        c"pblendw",
        c"pclmulqdq",
        c"dpps",
        c"dppd",
        c"insertps",
        c"roundps",
        c"roundpd",
        c"roundss",
        c"roundsd",
        c"pshufd",
        c"pshuflw",
        c"pshufhw",
        c"psllwi",
        c"pslldi",
        c"psllqi",
        c"psrlwi",
        c"psrldi",
        c"psrlqi",
        c"psrawi",
        c"psradi",
        c"pslldq",
        c"psrldq",
        c"blendvps",
        c"blendvpd",
        c"pblendvb",
        c"movmskps",
        c"movmskpd",
        c"pmovmskb",
        c"ptestz",
        c"ptestc",
        c"ptestnzc",
        c"pzero",
        c"fromf32",
        c"fromf64",
        c"fromi32",
        c"fromi64",
        c"tof32",
        c"tof64",
        c"toi32",
        c"toi64",
        c"fmaddps",
        c"fmaddpd",
    ];
    kVectorOps[op.0 as usize]
}

pub fn vector_commutes(op: VectorOp) -> bool {
    match op {
        VectorOp::Addps
        | VectorOp::Addpd
        | VectorOp::Mulps
        | VectorOp::Mulpd
        | VectorOp::Andps
        | VectorOp::Andpd
        | VectorOp::Orps
        | VectorOp::Orpd
        | VectorOp::Xorps
        | VectorOp::Xorpd
        | VectorOp::Pand
        | VectorOp::Por
        | VectorOp::Pxor => true,
        _ => {
            (op >= VectorOp::Paddb && op <= VectorOp::Paddq)
                || (op >= VectorOp::Paddsb && op <= VectorOp::Paddusw)
                || (op >= VectorOp::Pavgb && op <= VectorOp::Pmulhuw)
                || (op >= VectorOp::Pmaxsb && op <= VectorOp::Pminud)
                || (op >= VectorOp::Pcmpeqb && op <= VectorOp::Pcmpeqq)
                || op == VectorOp::Pmuludq
                || op == VectorOp::Pmuldq
                || op == VectorOp::Pmaddwd
        }
    }
}
pub fn shape_of(op: VectorOp) -> VectorShape {
    if op == VectorOp::Roundps || op == VectorOp::Roundpd {
        return VectorShape::UnaryImmediate;
    }
    if op >= VectorOp::Fmaddps {
        return VectorShape::Fused;
    }
    if op >= VectorOp::Tof32 {
        return VectorShape::ToScalar;
    }
    if op >= VectorOp::Fromf32 {
        return VectorShape::FromScalar;
    }
    if op >= VectorOp::Pzero {
        return VectorShape::Zero;
    }
    if op >= VectorOp::Ptestz {
        return VectorShape::Test;
    }
    if op >= VectorOp::Movmskps {
        return VectorShape::Mask;
    }
    if op >= VectorOp::Blendvps {
        return VectorShape::Blend;
    }
    if op >= VectorOp::Pshufd {
        return VectorShape::UnaryImmediate;
    }
    if op >= VectorOp::Cmpps {
        return VectorShape::BinaryImmediate;
    }
    if op >= VectorOp::Sqrtps {
        return VectorShape::Unary;
    }
    VectorShape::Binary
}
/// Whether every x86-64 processor has the operation (SSE2). Any other is
/// only for code that runs after a test of the processor's features, so it
/// may not move ahead of a branch.
pub fn vector_is_baseline(op: VectorOp) -> bool {
    let within = |first: VectorOp, last: VectorOp| op >= first && op <= last;
    !(matches!(
        op,
        VectorOp::Pmulld
            | VectorOp::Pmulhrsw
            | VectorOp::Pmuldq
            | VectorOp::Pmaddubsw
            | VectorOp::Pmaxsb
            | VectorOp::Pmaxsd
            | VectorOp::Pmaxuw
            | VectorOp::Pmaxud
            | VectorOp::Pminsb
            | VectorOp::Pminsd
            | VectorOp::Pminuw
            | VectorOp::Pminud
            | VectorOp::Pcmpeqq
            | VectorOp::Pcmpgtq
            | VectorOp::Packusdw
    ) || within(VectorOp::Addsubps, VectorOp::Hsubpd)
        || within(VectorOp::Pshufb, VectorOp::Phsubsw)
        || within(VectorOp::Movshdup, VectorOp::Pmovzxdq)
        || within(VectorOp::Palignr, VectorOp::Roundsd)
        || within(VectorOp::Blendvps, VectorOp::Pblendvb)
        || within(VectorOp::Ptestz, VectorOp::Ptestnzc)
        || op >= VectorOp::Fmaddps)
}
/// Whether the AArch64 backend selects the operation. Every Armv8-A processor
/// has the NEON instructions that it takes. The others are those that only
/// x86 builtins make: the scalar arithmetic of SSE's low lane and most of
/// what follows SSE2.
pub fn vector_on_aarch64(op: VectorOp) -> bool {
    let within = |first: VectorOp, last: VectorOp| op >= first && op <= last;
    match shape_of(op) {
        VectorShape::Blend | VectorShape::Test | VectorShape::Fused => return false,
        VectorShape::Mask | VectorShape::Zero => return true,
        VectorShape::FromScalar | VectorShape::ToScalar => return true,
        _ => {}
    }
    !(matches!(
        op,
        VectorOp::Addss
            | VectorOp::Addsd
            | VectorOp::Subss
            | VectorOp::Subsd
            | VectorOp::Mulss
            | VectorOp::Mulsd
            | VectorOp::Divss
            | VectorOp::Divsd
            | VectorOp::Minss
            | VectorOp::Minsd
            | VectorOp::Maxss
            | VectorOp::Maxsd
            | VectorOp::Sqrtss
            | VectorOp::Sqrtsd
            | VectorOp::Rcpss
            | VectorOp::Rsqrtss
            | VectorOp::Rcpps
            | VectorOp::Rsqrtps
            | VectorOp::Cvtss2sd
            | VectorOp::Cvtsd2ss
            | VectorOp::Cvtps2dq
            | VectorOp::Cvttps2dq
            | VectorOp::Cvtpd2dq
            | VectorOp::Cvttpd2dq
            | VectorOp::Cmpss
            | VectorOp::Cmpsd
            | VectorOp::Roundss
            | VectorOp::Roundsd
            | VectorOp::Pmulhw
            | VectorOp::Pmulhuw
            | VectorOp::Pmulhrsw
            | VectorOp::Pmuldq
            | VectorOp::Pmaddubsw
            | VectorOp::Psadbw
            | VectorOp::Pclmulqdq
            | VectorOp::Dpps
            | VectorOp::Dppd
            | VectorOp::Insertps
            | VectorOp::Phminposuw
    ) || within(VectorOp::Addsubps, VectorOp::Hsubpd)
        || within(VectorOp::Psignb, VectorOp::Phsubsw)
        || within(VectorOp::Movshdup, VectorOp::Movddup))
}
pub fn vector_scalar_kind(op: VectorOp) -> TypeKind {
    match op {
        VectorOp::Fromf32 | VectorOp::Tof32 => TypeKind::F32,
        VectorOp::Fromf64 | VectorOp::Tof64 => TypeKind::F64,
        VectorOp::Fromi32 | VectorOp::Toi32 => TypeKind::I32,
        _ => TypeKind::I64,
    }
}
pub fn vector_result_type(op: VectorOp) -> Type {
    let shape = shape_of(op);
    if shape == VectorShape::Mask || shape == VectorShape::Test {
        return Type::scalar(TypeKind::I32);
    }
    Type::scalar(if shape == VectorShape::ToScalar {
        vector_scalar_kind(op)
    } else {
        TypeKind::V128
    })
}
detail::spelling_parser!(
    from_spelling_VectorOp,
    VectorOp,
    spelling_VectorOp,
    0,
    kVectorOpCount
);

pub const IF_NONNULL: InstructionFlag = InstructionFlag(128);
pub fn storage_bytes(t: Type) -> u64 {
    if t.is_object() {
        return t.bytes();
    }
    if t.kind() == TypeKind::Void {
        return 0;
    }
    if t.kind() == TypeKind::V128 {
        return 16;
    }
    data_alignment(t) as u64
}
pub fn is_stack_instruction(op: Opcode) -> bool {
    op == Opcode::StackAlloc || op == Opcode::StackSave || op == Opcode::StackRestore
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct IndexBounds(pub u8);
impl IndexBounds {
    pub const None: Self = Self(0);
    pub const InBounds: Self = Self(1);
}
pub const kIndexBoundsCount: u32 = IndexBounds::InBounds.0 as u32 + 1;
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExceptionAbi(pub u8);
impl ExceptionAbi {
    pub const Opaque: Self = Self(0);
    pub const Cxx: Self = Self(1);
}
pub const kExceptionAbiCount: u32 = ExceptionAbi::Cxx.0 as u32 + 1;

pub fn spelling_IndexBounds(bounds: IndexBounds) -> &'static CStr {
    const WORDS: [&CStr; 2] = [c"", c"inbounds"];
    WORDS[bounds.0 as usize]
}
pub fn from_spelling_IndexBounds(text: &[u8], length: usize, bounds: &mut IndexBounds) -> bool {
    if !detail::same_spelling(spelling_IndexBounds(IndexBounds::InBounds), text, length) {
        return false;
    }
    *bounds = IndexBounds::InBounds;
    true
}
pub fn spelling_ExceptionAbi(abi: ExceptionAbi) -> &'static CStr {
    const WORDS: [&CStr; 2] = [c"opaque", c"cxx"];
    WORDS[abi.0 as usize]
}
detail::spelling_parser!(
    from_spelling_ExceptionAbi,
    ExceptionAbi,
    spelling_ExceptionAbi,
    0,
    kExceptionAbiCount
);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BranchPrediction(pub u8);
impl BranchPrediction {
    pub const None: Self = Self(0);
    pub const Likely: Self = Self(1);
    pub const Unlikely: Self = Self(2);
}
pub const kBranchPredictionCount: u32 = 3;
pub fn spelling_BranchPrediction(prediction: BranchPrediction) -> &'static CStr {
    const WORDS: [&CStr; 3] = [c"", c"likely", c"unlikely"];
    WORDS[prediction.0 as usize]
}
detail::spelling_parser!(
    from_spelling_BranchPrediction,
    BranchPrediction,
    spelling_BranchPrediction,
    1,
    kBranchPredictionCount
);
pub fn inverted_BranchPrediction(prediction: BranchPrediction) -> BranchPrediction {
    if prediction == BranchPrediction::Likely {
        BranchPrediction::Unlikely
    } else if prediction == BranchPrediction::Unlikely {
        BranchPrediction::Likely
    } else {
        BranchPrediction::None
    }
}

// The all-zero values that `std::mem::zeroed()` gave these byte and word
// records, as safe constants (compat::zeroed).
impl crate::compat::zeroed::Zeroed for TypeKind {
    const ZEROED: Self = Self(0);
}
impl crate::compat::zeroed::Zeroed for ValueKind {
    const ZEROED: Self = Self(0);
}
impl crate::compat::zeroed::Zeroed for Type {
    const ZEROED: Self = Self(0);
}
