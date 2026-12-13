//! Translation of dev/src/lowir_records.h.
use super::ir_symbol_model_h::ParameterMetadata;
use super::lowir_local_model_h::SlotKind;
use super::lowir_types_h::*;
pub type SymbolId = u32;
pub type SignatureId = u32;
pub type TempId = u32;
pub type SlotId = u32;
pub type BlockId = u32;
pub type InstId = u32;

pub const kNoId: u32 = 0xffffffff;

/// Literal bits, with the same low/high words as the C++ record.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Literal {
    pub low: u64,
    pub high: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Value {
    pub kind: ValueKind,
    pub float_kind: TypeKind,
    // Explicit C projection of C++ padding: foreign construction validates it.
    // Keeping it initialized also preserves the bytes across Rust value moves.
    pub reserved: u16,
    pub index: u32,
}

impl Value {
    #[inline]
    pub fn none() -> Self {
        Self::make(ValueKind::None, 0)
    }

    #[inline]
    pub fn temp(id: TempId) -> Self {
        Self::make(ValueKind::Temp, id)
    }

    #[inline]
    pub fn slot(id: SlotId) -> Self {
        Self::make(ValueKind::Slot, id)
    }

    #[inline]
    pub fn symbol(id: SymbolId) -> Self {
        Self::make(ValueKind::Symbol, id)
    }

    #[inline]
    pub fn block(id: BlockId) -> Self {
        Self::make(ValueKind::Block, id)
    }

    #[inline]
    pub fn is(&self, k: ValueKind) -> bool {
        self.kind == k
    }

    #[inline]
    pub fn is_literal(&self) -> bool {
        self.kind == ValueKind::Integer || self.kind == ValueKind::Float
    }
}

impl PartialEq for Value {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.float_kind == other.float_kind && self.index == other.index
    }
}

impl Eq for Value {}

impl Value {
    #[inline]
    pub fn make(kind: ValueKind, index: u32) -> Self {
        Self {
            kind,
            float_kind: TypeKind::Void,
            reserved: 0,
            index,
        }
    }
}

/// Opcode-specific operand/extra/immediate meanings remain in instruction.h.
/// Records have no default initialization; each producer supplies its fields.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Instruction {
    pub op: Opcode,
    pub sub: u8,
    pub flags: u8,
    pub order: MemoryOrder,
    pub result: TempId,
    pub next: InstId,
    pub location: u32,
    pub r#type: Type,
    pub ops: [Value; 3],
    pub extra_first: u32,
    pub extra_count: u32,
    pub immediate: i64,
}

const _: () = assert!(std::mem::size_of::<Instruction>() == 64);

#[inline]
pub fn convert_source_type(inst: &Instruction) -> Type {
    // Type's transparent u64 has no padding or invalid bit patterns. The
    // native-byte conversion is C++'s sizeof(Type) memcpy, including sign bits.
    Type(u64::from_ne_bytes(inst.immediate.to_ne_bytes()))
}

#[inline]
pub fn set_convert_source_type(inst: &mut Instruction, r#type: Type) {
    // Only the immediate's eight bytes are replaced, with no numeric conversion.
    inst.immediate = i64::from_ne_bytes(r#type.0.to_ne_bytes());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slot {
    pub name: u32,
    pub kind: SlotKind,
    pub reserved: u8,
    pub index: u16,
    pub r#type: Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parameter {
    pub metadata: ParameterMetadata,
    pub name: u32,
    pub r#type: Type,
}

pub type BoundaryMetadata = super::ir_symbol_model_h::FunctionBoundaryMetadata;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature {
    pub first_parameter: u32,
    pub parameter_count: u32,
    pub result: Type,
    pub boundary: BoundaryMetadata,
}

impl Instruction {
    pub fn index_bounds(&self) -> IndexBounds {
        IndexBounds(self.order.0)
    }
    pub fn set_index_bounds(&mut self, bounds: IndexBounds) {
        self.order = MemoryOrder(bounds.0);
    }
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BodyCounts {
    pub instructions: u32,
    pub operands: u32,
    pub literals: u32,
    pub slots: u32,
    pub blocks: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyBuffers {
    pub instructions: *mut Instruction,
    pub operands: *mut Value,
    pub literals: *mut Literal,
    pub slots: *mut Slot,
    pub layout: *mut u32,
    pub capacity: BodyCounts,
}
pub fn instruction_result_type(inst: &Instruction, pointer_type: Type) -> Type {
    match inst.op {
        Opcode::Compare
        | Opcode::FenvCompare
        | Opcode::FenvCompareSignal
        | Opcode::AtomicCompareExchange
        | Opcode::ExceptionSelector => Type::scalar(TypeKind::I64),
        Opcode::Addr | Opcode::Index | Opcode::StackAlloc | Opcode::StackSave => pointer_type,
        _ => inst.r#type,
    }
}

// The C++ aliases and the C-only explicit reserved-halfword view share the
// frozen layout. The explicit reserved field avoids reading Rust padding.
pub type LowirLiteral = Literal;
pub type LowirValue = Value;
pub type LowirInstruction = Instruction;
pub type LowirSlot = Slot;
pub type LowirBodyCounts = BodyCounts;
pub type LowirBodyBuffers = BodyBuffers;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CValue {
    pub kind: u8,
    pub float_kind: u8,
    pub reserved: u16,
    pub index: u32,
}
const _: () = assert!(std::mem::size_of::<Value>() == 8);
const _: () = assert!(std::mem::size_of::<CValue>() == 8);
const _: () = assert!(std::mem::size_of::<Literal>() == 16);
const _: () = assert!(std::mem::offset_of!(CValue, reserved) == 2);
const _: () = assert!(std::mem::offset_of!(Value, reserved) == 2);
const _: () = assert!(std::mem::offset_of!(Value, index) == 4);

// Lane lower-nodes: the all-zero value that `std::mem::zeroed()` gave a Value (compat::zeroed).
impl crate::compat::zeroed::Zeroed for Value {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        float_kind: crate::compat::zeroed::Zeroed::ZEROED,
        reserved: 0,
        index: 0,
    };
}
