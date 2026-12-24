use super::lowir_model_h;
pub use super::registers_h::*;
use std::ffi::CStr;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Op(pub u8);

impl Op {
    pub const Mov: Self = Self(0);
    pub const Load: Self = Self(1);
    pub const Store: Self = Self(2);
    pub const Lea: Self = Self(3);
    pub const Add: Self = Self(4);
    pub const Sub: Self = Self(5);
    pub const And: Self = Self(6);
    pub const Or: Self = Self(7);
    pub const Xor: Self = Self(8);
    pub const Adc: Self = Self(9);
    pub const Sbb: Self = Self(10);
    pub const Imul: Self = Self(11);
    pub const Neg: Self = Self(12);
    pub const Not: Self = Self(13);
    pub const Bswap: Self = Self(14);
    pub const Bsf: Self = Self(15);
    pub const Bsr: Self = Self(16);
    pub const Popcnt: Self = Self(17);
    pub const Shl: Self = Self(18);
    pub const Shr: Self = Self(19);
    pub const Sar: Self = Self(20);
    pub const Rol: Self = Self(21);
    pub const Ror: Self = Self(22);
    pub const Cmp: Self = Self(23);
    pub const Test: Self = Self(24);
    pub const Bt: Self = Self(25);
    pub const Setcc: Self = Self(26);
    pub const Cmov: Self = Self(27);
    pub const Movzx: Self = Self(28);
    pub const Sext: Self = Self(29);
    pub const Zext: Self = Self(30);
    pub const Cqo: Self = Self(31);
    pub const Idiv: Self = Self(32);
    pub const Div: Self = Self(33);
    pub const Jcc: Self = Self(34);
    pub const Jmp: Self = Self(35);
    pub const Call: Self = Self(36);
    pub const TailJump: Self = Self(37);
    pub const CopyBytes: Self = Self(38);
    pub const ZeroBytes: Self = Self(39);
    pub const Ret: Self = Self(40);
    pub const FMov: Self = Self(41);
    pub const FAdd: Self = Self(42);
    pub const FSub: Self = Self(43);
    pub const FMul: Self = Self(44);
    pub const FDiv: Self = Self(45);
    pub const FNeg: Self = Self(46);
    pub const FAbs: Self = Self(47);
    pub const Vector: Self = Self(48);
    pub const FCmp: Self = Self(49);
    pub const FSetcc: Self = Self(50);
    pub const Convert: Self = Self(51);
    pub const FRet: Self = Self(52);
    pub const FStp: Self = Self(53);
    pub const Wide: Self = Self(54);
    pub const WideSetcc: Self = Self(55);
    pub const WideCmpBranch: Self = Self(56);
    pub const LockXadd: Self = Self(57);
    pub const LockAdd: Self = Self(58);
    pub const Xchg: Self = Self(59);
    pub const LockCmpxchg: Self = Self(60);
    pub const LockCmpxchg16b: Self = Self(61);
    pub const Mfence: Self = Self(62);
    pub const VaStart: Self = Self(63);
    pub const VaArg: Self = Self(64);
    pub const StackAlloc: Self = Self(65);
    pub const StackSave: Self = Self(66);
    pub const ReadMxcsr: Self = Self(67);
    pub const WriteMxcsr: Self = Self(68);
    pub const StackRestore: Self = Self(69);
    pub const EhPush: Self = Self(70);
    pub const EhPop: Self = Self(71);
    pub const Throw: Self = Self(72);
    pub const Resume: Self = Self(73);
    pub const LoadException: Self = Self(74);
    pub const EhMark: Self = Self(75);
    pub const EhCatch: Self = Self(76);
    pub const LoadSelector: Self = Self(77);
    pub const Landing: Self = Self(78);
    pub const EhSelect: Self = Self(79);
    pub const CatchAll: Self = Self(80);
    pub const TlsAddr: Self = Self(81);
    pub const Exit: Self = Self(82);
    pub const Trap: Self = Self(83);
    pub const JumpTable: Self = Self(84);
    pub const MulWide: Self = Self(85);
    pub const ImulWide: Self = Self(86);
    pub const Asm: Self = Self(87);
    pub const Prologue: Self = Self(88);
    pub const IndirectJump: Self = Self(89);
    pub const Nop: Self = Self(90);
}

pub const kOpCount: u32 = Op::Nop.0 as u32 + 1;

pub fn spelling_Op(op: Op) -> &'static CStr {
    static kOps: [&CStr; kOpCount as usize] = [
        c"mov",
        c"load",
        c"store",
        c"lea",
        c"add",
        c"sub",
        c"and",
        c"or",
        c"xor",
        c"adc",
        c"sbb",
        c"imul",
        c"neg",
        c"not",
        c"bswap",
        c"bsf",
        c"bsr",
        c"popcnt",
        c"shl",
        c"shr",
        c"sar",
        c"rol",
        c"ror",
        c"cmp",
        c"test",
        c"bt",
        c"set",
        c"cmov",
        c"movzx",
        c"sext",
        c"zext",
        c"cqo",
        c"idiv",
        c"div",
        c"j",
        c"jmp",
        c"call",
        c"tail_jump",
        c"copy_bytes",
        c"zero_bytes",
        c"ret",
        c"fmov",
        c"fadd",
        c"fsub",
        c"fmul",
        c"fdiv",
        c"fneg",
        c"fabs",
        c"vector",
        c"fcmp",
        c"f",
        c"",
        c"fret",
        c"fstp",
        c"",
        c"set",
        c"cmp_branch",
        c"lock_xadd",
        c"lock_add",
        c"xchg",
        c"lock_cmpxchg",
        c"lock_cmpxchg16b",
        c"mfence",
        c"va_start",
        c"va_arg",
        c"stack_alloc",
        c"stack_save",
        c"read_mxcsr",
        c"write_mxcsr",
        c"stack_restore",
        c"eh_push",
        c"eh_pop",
        c"throw",
        c"resume",
        c"load_exception",
        c"eh_mark",
        c"eh_catch",
        c"load_selector",
        c"landing",
        c"eh_select",
        c"catch_all",
        c"tls_addr",
        c"exit",
        c"trap",
        c"jump_table",
        c"mul",
        c"imul",
        c"asm",
        c"prologue",
        c"indirect_jump",
        c"",
    ];
    kOps[op.0 as usize]
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConvKind(pub u8);

impl ConvKind {
    pub const SIToFP: Self = Self(0);
    pub const UIToFP: Self = Self(1);
    pub const FPToSI: Self = Self(2);
    pub const FPToUI: Self = Self(3);
    pub const FPExt: Self = Self(4);
    pub const FPTrunc: Self = Self(5);
}

pub const kConvKindCount: u32 = ConvKind::FPTrunc.0 as u32 + 1;

pub fn convert_op(kind: ConvKind) -> lowir_model_h::ConvertOp {
    lowir_model_h::ConvertOp((kind.0 as u32 + lowir_model_h::ConvertOp::SIToFP.0 as u32) as u8)
}

pub fn conv_kind(op: lowir_model_h::ConvertOp, kind: &mut ConvKind) -> bool {
    if op < lowir_model_h::ConvertOp::SIToFP {
        return false;
    }
    *kind = ConvKind((op.0 as u32 - lowir_model_h::ConvertOp::SIToFP.0 as u32) as u8);
    true
}

pub fn spelling_ConvKind(kind: ConvKind) -> &'static CStr {
    lowir_model_h::spelling_ConvertOp(convert_op(kind))
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WideOp(pub u8);

impl WideOp {
    pub const Move: Self = Self(0);
    pub const Add: Self = Self(1);
    pub const Sub: Self = Self(2);
    pub const Mul: Self = Self(3);
    pub const And: Self = Self(4);
    pub const Or: Self = Self(5);
    pub const Xor: Self = Self(6);
    pub const Shl: Self = Self(7);
    pub const Shr: Self = Self(8);
    pub const Sar: Self = Self(9);
    pub const Neg: Self = Self(10);
    pub const Not: Self = Self(11);
    pub const SExt: Self = Self(12);
    pub const ZExt: Self = Self(13);
    pub const Div: Self = Self(14);
    pub const UDiv: Self = Self(15);
    pub const Mod: Self = Self(16);
    pub const UMod: Self = Self(17);
}

pub const kWideOpCount: u32 = WideOp::UMod.0 as u32 + 1;

pub fn spelling_WideOp(op: WideOp) -> &'static CStr {
    static kWideOps: [&CStr; kWideOpCount as usize] = [
        c"mov", c"add", c"sub", c"mul", c"and", c"or", c"xor", c"shl", c"shr", c"sar", c"neg",
        c"not", c"sext", c"zext", c"div", c"udiv", c"mod", c"umod",
    ];
    kWideOps[op.0 as usize]
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InstFlag(pub u16);

pub const MF_VARIADIC: InstFlag = InstFlag(1);
pub const MF_UNWIND_NO: InstFlag = InstFlag(2);
pub const MF_NORETURN: InstFlag = InstFlag(4);
pub const MF_VOLATILE: InstFlag = InstFlag(8);
pub const MF_COPY_DYNAMIC: InstFlag = InstFlag(16);
pub const MF_STRLEN_PREFIX: InstFlag = InstFlag(32);
pub const MF_FRAMELESS: InstFlag = InstFlag(64);
pub const MF_COLD: InstFlag = InstFlag(128);
pub const MF_SIGNALING_COMPARE: InstFlag = InstFlag(256);

pub fn call_fact_spelling(flag: InstFlag) -> Option<&'static CStr> {
    match flag {
        MF_VARIADIC => Some(c"variadic"),
        MF_UNWIND_NO => Some(c"unwind=no"),
        MF_NORETURN => Some(c"returns=noreturn"),
        MF_STRLEN_PREFIX => Some(c"strlen_prefix=16"),
        _ => None,
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OperandKind(pub u8);

impl OperandKind {
    pub const None: Self = Self(0);
    pub const Reg: Self = Self(1);
    pub const Imm: Self = Self(2);
    pub const FImm: Self = Self(3);
    pub const Mem: Self = Self(4);
    pub const Symbol: Self = Self(5);
    pub const Label: Self = Self(6);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SymbolAccess(pub u8);

impl SymbolAccess {
    pub const Direct: Self = Self(0);
    pub const Got: Self = Self(1);
    pub const TlsLocal: Self = Self(2);
    pub const TlsInitial: Self = Self(3);
    pub const PcRelative: Self = Self(4);
    pub const TlsDescriptor: Self = Self(5);

    /// Whether it computes the address in the thread's own storage.
    pub fn is_thread_local(self) -> bool {
        matches!(
            self,
            Self::TlsLocal | Self::TlsInitial | Self::TlsDescriptor
        )
    }
}

pub const kSymbolAccessCount: u32 = SymbolAccess::TlsDescriptor.0 as u32 + 1;

pub fn spelling_SymbolAccess(op: SymbolAccess) -> &'static CStr {
    static kAccesses: [&CStr; kSymbolAccessCount as usize] =
        [c"", c"got", c"tpoff", c"gottpoff", c"pcrel", c"tlsdesc"];
    kAccesses[op.0 as usize]
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BindingKind(pub u8);

impl BindingKind {
    pub const ParamSlot: Self = Self(0);
    pub const Slot: Self = Self(1);
    pub const Temp: Self = Self(2);
}

pub const kBindingKindCount: u32 = BindingKind::Temp.0 as u32 + 1;

pub fn spelling_BindingKind(kind: BindingKind) -> &'static CStr {
    static kBindings: [&CStr; kBindingKindCount as usize] = [c"param-slot", c"slot", c"temp"];
    kBindings[kind.0 as usize]
}

pub fn sigil(kind: BindingKind) -> i8 {
    lowir_model_h::sigil(if kind == BindingKind::Slot {
        lowir_model_h::ValueKind::Slot
    } else {
        lowir_model_h::ValueKind::Temp
    })
}
