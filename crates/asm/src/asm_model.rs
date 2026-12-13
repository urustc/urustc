//! Translation of dev/src/asm_model.h.
use std::ffi::CStr;
pub const kNoId: u32 = 0xffffffff;
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dialect(pub u8);
impl Dialect {
    pub const Att: Self = Self(0);
    pub const Intel: Self = Self(1);
    pub const AArch64: Self = Self(2);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegisterBank(pub u8);
impl RegisterBank {
    pub const Gpr: Self = Self(0);
    pub const Vector: Self = Self(1);
    pub const Mask: Self = Self(2);
    pub const X87: Self = Self(3);
    pub const Mmx: Self = Self(4);
    pub const Tile: Self = Self(5);
    pub const Segment: Self = Self(6);
    pub const Control: Self = Self(7);
    pub const Debug: Self = Self(8);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Memory(pub u8);
impl Memory {
    pub const None: Self = Self(0);
    pub const Read: Self = Self(1);
    pub const Write: Self = Self(2);
    pub const ReadWrite: Self = Self(3);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Format(pub u8);
impl Format {
    pub const Default: Self = Self(0);
    pub const Bare: Self = Self(1);
    pub const Negated: Self = Self(2);
    pub const Label: Self = Self(3);
    pub const Suffix: Self = Self(4);
    pub const Address: Self = Self(5);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PieceKind(pub u8);
impl PieceKind {
    pub const Text: Self = Self(0);
    pub const Operand: Self = Self(1);
    pub const Unique: Self = Self(2);
    pub const Environment: Self = Self(3);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FunctionUnwind(pub u8);
impl FunctionUnwind {
    pub const None: Self = Self(0);
    pub const Initial: Self = Self(1);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record(pub u8);
impl Record {
    pub const Operand: Self = Self(0);
    pub const Alternative: Self = Self(1);
    pub const Group: Self = Self(2);
    pub const Range: Self = Self(3);
    pub const Clobber: Self = Self(4);
    pub const Text: Self = Self(5);
    pub const Use: Self = Self(6);
    pub const Unique: Self = Self(7);
    pub const Environment: Self = Self(8);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImmediateKind(pub u8);
impl ImmediateKind {
    pub const IntegerRange: Self = Self(0);
    pub const FloatBits: Self = Self(1);
    pub const Relocatable: Self = Self(2);
    pub const ArmAdd: Self = Self(3);
    pub const ArmSub: Self = Self(4);
    pub const ArmLogical32: Self = Self(5);
    pub const ArmLogical64: Self = Self(6);
}
pub const AL_REGISTER: u8 = 1;
pub const AL_MEMORY: u8 = 2;
pub const AL_IMMEDIATE: u8 = 4;
pub const AL_SYMBOL: u8 = 8;
pub const AL_LABEL: u8 = 16;
pub const AO_READ: u8 = 1;
pub const AO_WRITE: u8 = 2;
pub const AO_COMMUTATIVE: u8 = 4;
pub const AO_FLAG: u8 = 8;
pub const AO_VOLATILE: u8 = 16;
pub const AO_NO_MEMORY: u8 = 32;
pub const AO_EXIT_TAG: u8 = 64;
pub const AP_SIDE_EFFECT: u16 = 1;
pub const AP_DUPLICABLE: u16 = 2;
pub const AP_STACK: u16 = 4;
pub const AP_RED_ZONE: u16 = 8;
pub const AP_UNWIND: u16 = 16;
pub const AP_NORETURN: u16 = 32;
pub const AP_INLINE_COST_SMALL: u16 = 64;
pub const AS_CONDITION_FLAGS: u32 = 1;
pub const AS_X87_STATUS: u32 = 2;
pub const AS_MXCSR_STATUS: u32 = 4;
pub const AS_X87_CONTROL: u32 = 8;
pub const AS_MXCSR_CONTROL: u32 = 16;
pub const AS_DIRECTION_FLAG: u32 = 32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Bits {
    pub low: u64,
    pub high: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SymbolReference {
    pub symbol: u32,
    pub addend: i64,
}
impl Default for SymbolReference {
    fn default() -> Self {
        Self {
            symbol: kNoId,
            addend: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Register {
    pub bank: RegisterBank,
    pub number: u8,
    pub bits: u16,
    pub offset: u8,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RegisterGroup {
    pub first_register: u32,
    pub register_count: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Immediate {
    pub kind: ImmediateKind,
    pub is_signed: bool,
    pub low: Bits,
    pub high: Bits,
}
impl Default for Immediate {
    fn default() -> Self {
        Self {
            kind: ImmediateKind::IntegerRange,
            is_signed: false,
            low: Default::default(),
            high: Default::default(),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Alternative {
    pub first_group: u32,
    pub first_immediate: u32,
    pub matching: u32,
    pub group_count: u16,
    pub immediate_count: u16,
    pub locations: u8,
    pub early_write: bool,
}
impl Default for Alternative {
    fn default() -> Self {
        Self {
            first_group: 0,
            first_immediate: 0,
            matching: kNoId,
            group_count: 0,
            immediate_count: 0,
            locations: 0,
            early_write: false,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Operand {
    pub input: u32,
    pub output: u32,
    pub first_alternative: u32,
    pub alternative_count: u16,
    pub flags: u8,
    pub input_storage: bool,
    pub condition: u8,
}
impl Default for Operand {
    fn default() -> Self {
        Self {
            input: kNoId,
            output: kNoId,
            first_alternative: 0,
            alternative_count: 0,
            flags: 0,
            input_storage: false,
            condition: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub kind: PieceKind,
    pub format: Format,
    pub bits: u16,
    pub offset: u8,
    pub operand: u32,
    pub first: u32,
    pub count: u32,
}
impl Default for Piece {
    fn default() -> Self {
        Self {
            kind: PieceKind::Text,
            format: Format::Default,
            bits: 0,
            offset: 0,
            operand: kNoId,
            first: 0,
            count: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Template {
    pub dialect: Dialect,
    pub memory: Memory,
    pub properties: u16,
    pub first_operand: u32,
    pub operand_count: u32,
    pub argument_count: u32,
    pub environment: u32,
    pub first_piece: u32,
    pub piece_count: u32,
    pub first_clobber: u32,
    pub clobber_count: u32,
    pub state_read: u32,
    pub state_write: u32,
}
impl Default for Template {
    fn default() -> Self {
        Self {
            dialect: Dialect::Att,
            memory: Memory::ReadWrite,
            properties: AP_SIDE_EFFECT | AP_STACK | AP_RED_ZONE,
            first_operand: 0,
            operand_count: 0,
            argument_count: 0,
            environment: 0,
            first_piece: 0,
            piece_count: 0,
            first_clobber: 0,
            clobber_count: 0,
            state_read: 0,
            state_write: AS_CONDITION_FLAGS | AS_X87_STATUS | AS_MXCSR_STATUS,
        }
    }
}
pub const kFunctionUnwindCount: u32 = FunctionUnwind::Initial.0 as u32 + 1;
pub fn spelling_FunctionUnwind(value: FunctionUnwind) -> &'static CStr {
    const WORDS: [&CStr; 2] = [c"none", c"initial"];
    WORDS[value.0 as usize]
}
pub fn from_spelling_FunctionUnwind(text: &[u8], value: &mut FunctionUnwind) -> bool {
    find_spelling(
        text,
        kFunctionUnwindCount,
        value,
        |i| FunctionUnwind(i as u8),
        spelling_FunctionUnwind,
    )
}
pub const kRecordCount: u32 = Record::Environment.0 as u32 + 1;
pub fn spelling_Record(value: Record) -> &'static CStr {
    const WORDS: [&CStr; 9] = [
        c"operand",
        c"alternative",
        c"group",
        c"range",
        c"clobber",
        c"text",
        c"use",
        c"unique",
        c"environment",
    ];
    WORDS[value.0 as usize]
}
pub fn from_spelling_Record(text: &[u8], value: &mut Record) -> bool {
    find_spelling(
        text,
        kRecordCount,
        value,
        |i| Record(i as u8),
        spelling_Record,
    )
}
pub const kDialectCount: u32 = Dialect::AArch64.0 as u32 + 1;
pub fn spelling_Dialect(value: Dialect) -> &'static CStr {
    const WORDS: [&CStr; kDialectCount as usize] = [c"att", c"intel", c"aarch64"];
    WORDS[value.0 as usize]
}
pub fn from_spelling_Dialect(text: &[u8], value: &mut Dialect) -> bool {
    find_spelling(
        text,
        kDialectCount,
        value,
        |i| Dialect(i as u8),
        spelling_Dialect,
    )
}
pub const kMemoryCount: u32 = Memory::ReadWrite.0 as u32 + 1;
pub fn spelling_Memory(value: Memory) -> &'static CStr {
    const WORDS: [&CStr; 4] = [c"none", c"read", c"write", c"readwrite"];
    WORDS[value.0 as usize]
}
pub fn from_spelling_Memory(text: &[u8], value: &mut Memory) -> bool {
    find_spelling(
        text,
        kMemoryCount,
        value,
        |i| Memory(i as u8),
        spelling_Memory,
    )
}
pub fn find_spelling<E>(
    text: &[u8],
    count: u32,
    value: &mut E,
    cast: impl Fn(u32) -> E,
    spelling: impl Fn(E) -> &'static CStr,
) -> bool {
    for i in 0..count {
        let word = spelling(cast(i));
        if word.to_bytes().len() == text.len() && word.to_bytes() == text {
            *value = cast(i);
            return true;
        }
    }
    false
}
