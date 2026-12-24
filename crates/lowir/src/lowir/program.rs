use super::ir_symbol_model_h::{AggregateElement, AggregateShape, SymbolFacts};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind, TempKind};
use super::lowir_model_h::{ExceptionAbi, TypeKind};
use super::lowir_name_table_h::{NameId, NameTable};
pub use super::lowir_records_h::{BoundaryMetadata, Parameter, Signature, Slot};
use super::lowir_types_h::{DataItemKind, GlobalInit, Type, data_alignment};
use super::target_model_h as target_model;
use crate::compat::nullable_owned::NullableOwned;
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Mutex;

#[path = "program/side_by_side.rs"]
mod side_by_side;
#[path = "program/table.rs"]
mod table;
pub use side_by_side::{BodyRef, Facts, Phase};
pub use table::{Part, Table};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Temp {
    pub name: NameId,
    pub r#type: Type,
    pub def: InstId,
    pub kind: TempKind,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MathFunction(pub u8);
impl MathFunction {
    pub const None: Self = Self(0);
    pub const Fabs: Self = Self(1);
    pub const Abs: Self = Self(2);
    pub const Pow: Self = Self(3);
    pub const Sqrt: Self = Self(4);
    pub const Sin: Self = Self(5);
    pub const Cos: Self = Self(6);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub name: NameId,
    pub first: InstId,
    pub last: InstId,
    pub kind: BlockKind,
}

pub fn own_name_temp(temp: &Temp) -> NameId {
    if temp.kind == TempKind::Plain {
        temp.name
    } else {
        0
    }
}
pub fn own_name_block(block: &Block) -> NameId {
    if block.kind == BlockKind::Plain {
        block.name
    } else {
        0
    }
}
pub fn own_name_slot(slot: &Slot) -> NameId {
    if slot.kind == SlotKind::Plain {
        slot.name
    } else {
        0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentFacts {
    pub call: InstId,
    pub argument: u32,
    pub classes: u8,
    pub kind: u8,
    pub count: u16,
}
impl ArgumentFacts {
    pub fn new(call: InstId, argument: u32, classes: u8, r#type: TypeKind) -> Self {
        Self {
            call,
            argument,
            classes,
            kind: r#type.0,
            count: 0,
        }
    }
    pub fn with_shape(call: InstId, argument: u32, classes: u8, shape: AggregateShape) -> Self {
        Self {
            call,
            argument,
            classes,
            kind: 0x80 | shape.element.0,
            count: shape.count,
        }
    }
    pub fn r#type(&self) -> TypeKind {
        if self.kind & 0x80 != 0 {
            TypeKind::Void
        } else {
            TypeKind(self.kind)
        }
    }
    pub fn shape(&self) -> AggregateShape {
        let mut result = AggregateShape::default();
        if self.kind & 0x80 != 0 {
            result.element = AggregateElement(self.kind & 0x7f);
            result.count = self.count;
        }
        result
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLabel {
    pub symbol: SymbolId,
    pub block: BlockId,
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NonlocalFunction(pub u8);
impl NonlocalFunction {
    pub const None: Self = Self(0);
    pub const Setjmp: Self = Self(1);
    pub const Longjmp: Self = Self(2);
    pub const ReturnsTwice: Self = Self(3);
}

// Dense body invariant. The source indexes these vectors with operator[] on
// ids it stored itself, with no bound test. The builder establishes the ids,
// the validator states them (check_layout, check_targets and check_operands
// with its per-kind id_limit_), and every pass that edits a body keeps them:
//  - layout, code_labels and every Block operand hold ids below blocks.len();
//  - Block::first, Block::last and Instruction::next are kNoId or an id below
//    instructions.len(), and so is Temp::def;
//  - a Temp operand and an instruction result other than kNoId are below
//    temps.len(); a Slot operand is below slots.len(); an Integer or Float
//    operand is below literals.len(); a Symbol operand is below the owning
//    program's symbols.len();
//  - extra_first + extra_count never exceeds operands.len().
// An unchecked access whose SAFETY comment says "dense body" relies on these
// facts and on nothing else about the index.
pub struct FunctionBody {
    pub parameter_count: u32,
    pub construction_state: u8,
    pub pointer_bytes: u8,
    pub temps: Vec<Temp>,
    pub slots: Vec<Slot>,
    pub blocks: Vec<Block>,
    pub layout: Vec<BlockId>,
    pub instructions: Vec<Instruction>,
    pub operands: Vec<Value>,
    pub literals: Vec<Literal>,
    pub locations: Vec<DebugLocation>,
    pub argument_facts: Vec<ArgumentFacts>,
    pub code_labels: Vec<CodeLabel>,
}

impl Default for FunctionBody {
    fn default() -> Self {
        Self {
            parameter_count: 0,
            construction_state: 0,
            pointer_bytes: 8,
            temps: Vec::new(),
            slots: Vec::new(),
            blocks: Vec::new(),
            layout: Vec::new(),
            instructions: Vec::new(),
            operands: Vec::new(),
            literals: Vec::new(),
            locations: Vec::new(),
            argument_facts: Vec::new(),
            code_labels: Vec::new(),
        }
    }
}
impl FunctionBody {
    pub fn pointer_type(&self) -> Type {
        Type::pointer(self.pointer_bytes as u32)
    }
    pub fn location_of(&self, inst: &Instruction) -> DebugLocation {
        if inst.location == 0 {
            DebugLocation {
                file: 0,
                line: 0,
                column: 0,
                scope: 0,
            }
        } else {
            self.locations[(inst.location - 1) as usize]
        }
    }
}

// Rust drops fields forwards. Release the source's vectors in reverse order.
impl Drop for FunctionBody {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.code_labels));
        drop(std::mem::take(&mut self.argument_facts));
        drop(std::mem::take(&mut self.locations));
        drop(std::mem::take(&mut self.literals));
        drop(std::mem::take(&mut self.operands));
        drop(std::mem::take(&mut self.instructions));
        drop(std::mem::take(&mut self.layout));
        drop(std::mem::take(&mut self.blocks));
        drop(std::mem::take(&mut self.slots));
        drop(std::mem::take(&mut self.temps));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolMetadata {
    pub facts: SymbolFacts,
    pub object: NameId,
    pub section: NameId,
    pub tls_for: SymbolId,
}

// tls_for's C++ member initializer is kNoId, not zero.
impl Default for SymbolMetadata {
    fn default() -> Self {
        Self {
            facts: SymbolFacts::default(),
            object: 0,
            section: 0,
            tls_for: kNoId,
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolKind(pub u8);
impl SymbolKind {
    pub const Unresolved: Self = Self(0);
    pub const GlobalDeclaration: Self = Self(1);
    pub const FunctionDeclaration: Self = Self(2);
    pub const GlobalDefinition: Self = Self(3);
    pub const FunctionDefinition: Self = Self(4);
}

// LowIR writes one kind at a time, retaining program order within each kind.
pub const kWrittenSymbolKinds: [SymbolKind; 4] = [
    SymbolKind::GlobalDeclaration,
    SymbolKind::FunctionDeclaration,
    SymbolKind::GlobalDefinition,
    SymbolKind::FunctionDefinition,
];

pub use super::lowir_program_cpp::{number_temps_as_defined, order_as_written};

pub fn is_function_kind(kind: SymbolKind) -> bool {
    kind == SymbolKind::FunctionDeclaration || kind == SymbolKind::FunctionDefinition
}
pub fn is_global_kind(kind: SymbolKind) -> bool {
    kind == SymbolKind::GlobalDeclaration || kind == SymbolKind::GlobalDefinition
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub name: NameId,
    pub kind: SymbolKind,
    pub detail: u32,
    pub metadata: SymbolMetadata,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataItem {
    pub kind: DataItemKind,
    pub r#type: Type,
    pub constant: Constant,
    pub address: SymbolId,
    pub amount: i64,
}

impl DataItem {
    pub fn has_address(&self) -> bool {
        self.kind == DataItemKind::Address || self.kind == DataItemKind::UnalignedAddress
    }

    pub fn placement_alignment(&self, storage: Type) -> u64 {
        if self.kind == DataItemKind::UnalignedAddress || self.kind == DataItemKind::Zero {
            1
        } else {
            u64::from(data_alignment(storage))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Global {
    pub typed: bool,
    pub r#type: Type,
    pub init: GlobalInit,
    pub constant: Constant,
    pub address: SymbolId,
    pub addend: i64,
    pub first_item: u32,
    pub item_count: u32,
}

#[repr(C)]
pub struct Function {
    pub signature: SignatureId,
    pub location: DebugLocation,
    pub body: NullableOwned<FunctionBody>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAlias {
    pub object: NameId,
    pub target: SymbolId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EquivalentEntry {
    pub symbol: SymbolId,
    pub target: SymbolId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThunk {
    pub symbol: SymbolId,
    pub target: SymbolId,
    pub this_index: u32,
    pub adjustment: i64,
    pub vcall_offset: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBinding {
    pub symbol: SymbolId,
    pub module: NameId,
    pub name: NameId,
    pub imported: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionWrites {
    pub parameter: u32,
    // Only writes the complete indirect result, without observing its address.
    pub initializes_result: bool,
    pub bytes: u64,
}
impl Default for FunctionWrites {
    fn default() -> Self {
        Self {
            parameter: kNoId,
            initializes_result: false,
            bytes: 0,
        }
    }
}
// Program links. The source indexes these vectors with operator[] on ids it
// stored itself; the validator's check_links states them: a symbol id is
// below symbols.len(); a function symbol's detail indexes functions and a
// global symbol's detail indexes globals; a function's signature is kNoId
// (a declaration) or indexes signatures, whose parameter range lies inside
// parameters; a data
// global's item range lies inside data_items; and an address, alias or
// equivalent-entry target is a symbol id. An unchecked access whose SAFETY
// comment says "program links" relies on these facts.
pub struct Program {
    pub target: target_model::Target,
    pub explicit_target: bool,
    pub deferred_constant_probes: bool,
    pub exception_abi: ExceptionAbi,
    // Its backing arena may neither be replaced nor rewound independently.
    pub(super) names: NameTable,
    pub symbols: Table<Symbol>,
    pub symbol_by_name: Vec<SymbolId>,
    pub order: Vec<SymbolId>,
    pub globals: Table<Global>,
    pub data_items: Table<DataItem>,
    // Lazy sparse byte offsets for an immutable initializer range.
    pub data_item_offsets: Mutex<BTreeMap<u64, Vec<u64>>>,
    pub functions: Vec<Function>,
    pub signatures: Table<Signature>,
    pub parameters: Table<Parameter>,
    pub aliases: Vec<ObjectAlias>,
    pub function_bindings: Vec<FunctionBinding>,
    pub equivalent_entries: Vec<EquivalentEntry>,
    pub forward_boundaries: Vec<SignatureId>,
    pub forward_globals: Vec<u8>,
    pub jump_thunks: Vec<JumpThunk>,
    // The destructor first empties the dependent vectors. Automatic field
    // drops then release names, its arena, assembly, debug and the remaining
    // vectors in C++ reverse declaration order.
    pub assembly: Part<super::lowir_assembly_h::AssemblyModule>,
    pub debug: NullableOwned<super::lowir_debug_info_h::DebugInfo>,
    pub allocation_functions: Vec<u8>,
    pub unkept_parameters: Vec<u64>,
    pub function_writes: Vec<FunctionWrites>,
    pub read_only_functions: Vec<u8>,
    /// Where the other functions are while several threads rewrite them.
    pub(crate) view: Option<Box<side_by_side::View>>,
}

impl Program {
    /// Keep the arena owned by the program, even when passes intern new names.
    #[inline]
    pub fn intern_name(&mut self, text: &[u8]) -> Result<NameId, crate::compat::BadAlloc> {
        if self.view.is_some() {
            self.may_name(text)?;
        }
        self.names.intern_bytes(text)
    }

    #[inline]
    pub fn names(&self) -> &NameTable {
        &self.names
    }

    /// Allow edits to symbol metadata while spellings and declaration order
    /// remain borrowed from this program. The name arena stays in its owner.
    #[inline]
    pub fn ordered_symbols_mut(&mut self) -> (&[SymbolId], &NameTable, &mut [Symbol]) {
        (&self.order, &self.names, self.symbols.as_mut_vec())
    }

    pub fn pointer_type(&self) -> Type {
        Type::pointer(target_model::data_layout(self.target).pointer_bytes as u32)
    }
    pub fn wasm_page_type(&self) -> Type {
        Type::scalar(if self.target == target_model::Target::Wasm64 {
            TypeKind::I64
        } else {
            TypeKind::U32
        })
    }
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    pub fn find_symbol(&self, name: NameId) -> SymbolId {
        if (name as usize) < self.symbol_by_name.len() {
            self.symbol_by_name[name as usize]
        } else {
            kNoId
        }
    }
    /// Test the source's parameter address without lending a raw pointer.
    /// An allocated but empty table still has a nonnull storage address.
    pub fn parameter_address_is_null(&self, signature: &Signature) -> bool {
        signature.first_parameter == 0 && !self.parameters.has_storage()
    }
    /// The counted parameter records belonging to this signature.
    #[inline]
    pub fn parameter_list(&self, signature: &Signature) -> &[Parameter] {
        let first = signature.first_parameter as usize;
        &self.parameters[first..first + signature.parameter_count as usize]
    }
    pub fn spelling(&self, name: NameId) -> *const u8 {
        self.names.spelling(name)
    }
    /// See NameTable::spelling_bytes.
    #[inline]
    pub fn spelling_bytes(&self, name: NameId) -> &[u8] {
        self.names.spelling_bytes(name)
    }
    /// See NameTable::spelling_cstr.
    #[inline]
    pub fn spelling_cstr(&self, name: NameId) -> &std::ffi::CStr {
        self.names.spelling_cstr(name)
    }
    /// See NameTable::spelling_is.
    #[inline]
    pub fn spelling_is(&self, name: NameId, text: &std::ffi::CStr) -> bool {
        self.names.spelling_is(name, text)
    }
    pub fn forward_boundary(&self, symbol: SymbolId) -> SignatureId {
        if (symbol as usize) < self.forward_boundaries.len() {
            self.forward_boundaries[symbol as usize]
        } else {
            kNoId
        }
    }
}

// The phases of a backend read one program from several threads.
const _: () = {
    const fn shared<T: Send + Sync>() {}
    shared::<Program>();
};

pub trait DefinitionSink {
    type Error;

    // Box<dyn DefinitionSink> dispatches the concrete destructor on drop.
    // Consuming self also makes the source's virtual deletion explicit.
    fn destroy(self: Box<Self>) {
        drop(self);
    }
    fn append(&mut self, program: &mut Program, function: SymbolId) -> Result<(), Self::Error>;
    fn reorder(&mut self, appends: &[u32]) -> Result<(), Self::Error> {
        let _ = appends;
        Ok(())
    }
    fn needs_boundaries(&self) -> bool {
        false
    }
    fn reads_jump_thunks(&self) -> bool {
        false
    }
}
