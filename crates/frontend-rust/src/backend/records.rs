//! The program records a translation fills before a [`super::Module`]
//! hands them over: plain data in the layouts of the public LowIR C
//! interface, whose numbers [`super::values`] names.

/// No symbol, block or next instruction.
pub const NO_ID: u32 = u32::MAX;

/// `LowirLiteral`: 128 bits of an integer or a float's bits.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Literal {
    pub low: u64,
    pub high: u64,
}

/// `CppgmDataItem`: one item of a global's initializer.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct DataItem {
    pub ty: u64,
    pub bits: Literal,
    pub amount: i64,
    pub symbol: u32,
    pub kind: u32,
}

/// `CppgmParameter`: a boundary's parameter and its metadata.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Parameter {
    pub ty: u64,
    pub object_bytes: u64,
    pub pass: u8,
    pub alias: u8,
    pub classes: u8,
    pub shape_element: u8,
    pub shape_count: u16,
    pub(super) reserved: u16,
}

/// `CppgmBoundary`: a boundary's other metadata.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Boundary {
    pub arity: u8,
    pub effects: u8,
    pub unwind: u8,
    pub returns: u8,
    pub facts: u8,
    pub result_classes: u8,
    pub result_shape_element: u8,
    pub(super) reserved: u8,
    pub result_shape_count: u16,
    pub(super) reserved2: u16,
}

/// `CppgmAsmRegister`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct AsmRegister {
    pub bank: u8,
    pub number: u8,
    pub bits: u16,
    pub offset: u8,
    pub(super) reserved: [u8; 3],
}

/// `CppgmAsmGroup`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct AsmGroup {
    pub first_register: u32,
    pub register_count: u16,
    pub(super) reserved: u16,
}

/// `CppgmAsmImmediate`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct AsmImmediate {
    pub kind: u8,
    pub is_signed: u8,
    pub(super) reserved: [u8; 6],
    pub low: Literal,
    pub high: Literal,
}

/// `CppgmAsmAlternative`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct AsmAlternative {
    pub first_group: u32,
    pub first_immediate: u32,
    pub matching: u32,
    pub group_count: u16,
    pub immediate_count: u16,
    pub locations: u8,
    pub early_write: u8,
    pub(super) reserved: u16,
}

/// `CppgmAsmOperand`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct AsmOperand {
    pub ty: u64,
    pub input: u32,
    pub output: u32,
    pub first_alternative: u32,
    pub alternative_count: u16,
    pub flags: u8,
    pub input_storage: u8,
    pub condition: u8,
    pub(super) reserved: [u8; 7],
}

/// `CppgmAsmPiece`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct AsmPiece {
    pub kind: u8,
    pub format: u8,
    pub bits: u16,
    pub offset: u8,
    pub(super) reserved: [u8; 3],
    pub operand: u32,
    pub first: u32,
    pub count: u32,
}

/// One assembly template in the producer's own arrays.
#[derive(Default)]
pub struct Assembly<'a> {
    pub dialect: u8,
    pub memory: u8,
    pub properties: u16,
    pub state_read: u32,
    pub state_write: u32,
    pub argument_count: u32,
    pub text: &'a [u8],
    pub operands: &'a [AsmOperand],
    pub alternatives: &'a [AsmAlternative],
    pub groups: &'a [AsmGroup],
    pub registers: &'a [AsmRegister],
    pub immediates: &'a [AsmImmediate],
    pub pieces: &'a [AsmPiece],
    pub clobbers: &'a [AsmRegister],
}
