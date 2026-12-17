//! Construct native LowIR directly. Instruction and operand vectors move into
//! their final FunctionBody. Only the per-unit symbol maps live in the writer.
use std::cell::RefCell;
use std::io;

use urc_common::compat::BadAlloc;
pub(super) use urc_lowir::lowir_instruction_h::{
    Instruction, Literal as Bits, Slot, Value, kNoId as NO_ID,
};
use urc_lowir::{
    ir_symbol_model_h as ir,
    lowir_builder_h::OwnedBodyBuilder,
    lowir_instruction_h::Constant,
    lowir_local_kinds_h::SlotKind,
    lowir_program_h::{ArgumentFacts, DataItem, Global, Program, Signature, SymbolKind},
    lowir_types_h::{DataItemKind, GlobalInit, MemoryOrder, Opcode, Type, TypeKind, ValueKind},
};

#[path = "typed_assembly.rs"]
mod assembly;
pub(super) use assembly::{Assembly, Register, piece_operand, piece_text, register};

pub(super) fn count(len: usize) -> io::Result<u32> {
    u32::try_from(len).map_err(io::Error::other)
}

fn allocation(_: BadAlloc) -> io::Error {
    io::ErrorKind::OutOfMemory.into()
}

pub(super) fn instruction(op: u8, ty: u64) -> Instruction {
    Instruction {
        op: Opcode(op),
        sub: 0,
        flags: 0,
        order: MemoryOrder(0),
        result: NO_ID,
        next: NO_ID,
        location: 0,
        r#type: Type(ty),
        ops: [Value::none(); 3],
        extra_first: 0,
        extra_count: 0,
        immediate: 0,
    }
}

pub(super) fn local(ty: u64) -> Slot {
    Slot {
        name: 0,
        kind: SlotKind::Plain,
        reserved: 0,
        index: 0,
        r#type: Type(ty),
    }
}

pub(super) fn literal(bytes: [u8; 16]) -> Bits {
    let [low, high] = bytes.as_chunks::<8>().0 else {
        unreachable!()
    };
    Bits {
        low: u64::from_le_bytes(*low),
        high: u64::from_le_bytes(*high),
    }
}

pub(super) fn value(kind: u8, index: u32) -> Value {
    Value::make(ValueKind(kind), index)
}
pub(super) fn empty_value() -> Value {
    Value::none()
}
pub(super) fn set_float_kind(value: &mut Value, kind: u8) {
    value.float_kind = TypeKind(kind);
}
pub(super) fn set_order(inst: &mut Instruction, order: u8) {
    inst.order = MemoryOrder(order);
}
pub(super) fn argument_fact(instruction: u32, argument: u32, classes: u8) -> ArgumentFacts {
    ArgumentFacts::new(instruction, argument, classes, TypeKind::Void)
}

pub(super) use urc_lowir::lowir_builder_h::BodyParts as Body;

#[derive(Default)]
pub(super) struct Parameter {
    pub(super) ty: u64,
    pub(super) object_bytes: u64,
    pub(super) classes: u8,
}

#[derive(Default)]
pub(super) struct Boundary {
    pub(super) result_bytes: u64,
    pub(super) arity: u8,
    pub(super) returns: u8,
    pub(super) result_classes: u8,
}

pub(super) struct Data {
    pub(super) ty: u64,
    pub(super) bits: Bits,
    pub(super) amount: i64,
    pub(super) symbol: u32,
    pub(super) kind: u32,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            ty: 0,
            bits: Bits { low: 0, high: 0 },
            amount: 0,
            symbol: 0,
            kind: 0,
        }
    }
}

pub(super) struct Context(RefCell<Program>);

impl Context {
    pub(super) fn new() -> io::Result<Self> {
        let mut program = Program::new().map_err(allocation)?;
        program.target = crate::Request::TARGET;
        Ok(Self(RefCell::new(program)))
    }

    pub(super) fn into_program(self) -> Program {
        self.0.into_inner()
    }

    pub(super) fn symbol(&self, name: &str) -> io::Result<u32> {
        let mut program = self.0.borrow_mut();
        let name = program.intern_name(name.as_bytes()).map_err(allocation)?;
        program.symbol_for(name).map_err(allocation)
    }

    pub(super) fn fact(&self, symbol: u32, key: u32, value: u32) -> io::Result<()> {
        let facts = &mut self.0.borrow_mut().symbols[symbol as usize].metadata.facts;
        match (key, value) {
            (10, 1) => facts.role = ir::SR_ENTRY,
            (21, 1) => facts.flags |= ir::SF_REPLACEABLE.0,
            _ => return Err(io::Error::other("unknown Rust symbol fact")),
        }
        Ok(())
    }

    pub(super) fn hints(&self, symbol: u32, hints: crate::names::types::attributes::CodegenHints) {
        use crate::names::types::attributes::CodegenHints;
        if hints.0 == 0 {
            return;
        }
        let mut flags = match hints.0 & CodegenHints::INLINE_MASK {
            CodegenHints::INLINE => ir::SF_INLINE_HINT.0,
            CodegenHints::ALWAYS => ir::SF_FORCE_INLINE.0,
            CodegenHints::NEVER => ir::SF_NO_INLINE.0,
            _ => 0,
        };
        if hints.0 & CodegenHints::COLD != 0 {
            flags |= ir::SF_COLD.0;
        }
        self.0.borrow_mut().symbols[symbol as usize]
            .metadata
            .facts
            .flags |= flags;
    }

    pub(super) fn object_name(&self, symbol: u32, name: &str) -> io::Result<()> {
        let mut program = self.0.borrow_mut();
        let id = program.intern_name(name.as_bytes()).map_err(allocation)?;
        program.symbols[symbol as usize].metadata.object = id;
        Ok(())
    }

    pub(super) fn boundary(
        &self,
        result: u64,
        parameters: &[Parameter],
        boundary: &Boundary,
    ) -> io::Result<u32> {
        let mut program = self.0.borrow_mut();
        let signature = Signature {
            first_parameter: count(program.parameters.len())?,
            parameter_count: count(parameters.len())?,
            result: Type(result),
            boundary: ir::FunctionBoundaryMetadata {
                arity: ir::CallArityMode(boundary.arity),
                returns: ir::CallReturnMode(boundary.returns),
                result_classes: boundary.result_classes,
                ..Default::default()
            },
        };
        program.parameters.extend(parameters.iter().map(|p| {
            urc_lowir::lowir_program_h::Parameter {
                name: 0,
                r#type: Type(p.ty),
                metadata: ir::ParameterMetadata {
                    object_bytes: p.object_bytes,
                    classes: p.classes,
                    ..Default::default()
                },
            }
        }));
        if boundary.result_bytes != 0 {
            let output = &mut program.parameters[signature.first_parameter as usize].metadata;
            output.pass = ir::PPM_INDIRECT_RESULT;
            output.alias = ir::PALM_EXCLUSIVE_RESULT;
            output.object_bytes = boundary.result_bytes;
        }
        program.add_signature(&signature).map_err(allocation)
    }

    pub(super) fn function(
        &self,
        symbol: u32,
        signature: u32,
        binding: u32,
        defined: bool,
    ) -> io::Result<()> {
        let mut program = self.0.borrow_mut();
        if program.symbols[symbol as usize].kind != SymbolKind::Unresolved {
            return Err(io::Error::other("duplicate function definition"));
        }
        let kind = if defined {
            SymbolKind::FunctionDefinition
        } else {
            SymbolKind::FunctionDeclaration
        };
        program
            .declare_function(symbol, kind, signature)
            .map_err(allocation)?;
        let facts = &mut program.symbols[symbol as usize].metadata.facts;
        facts.linkage = ir::LLM_C;
        facts.binding = ir::SymbolBindingMode(binding as u8);
        Ok(())
    }

    pub(super) fn global(
        &self,
        symbol: u32,
        ty: u64,
        binding: u32,
        storage: u32,
        data: &[Data],
        imported: bool,
    ) -> io::Result<()> {
        let mut program = self.0.borrow_mut();
        if program.symbols[symbol as usize].kind != SymbolKind::Unresolved {
            return Err(io::Error::other("duplicate global definition"));
        }
        let global = Global {
            typed: !Type(ty).is_void(),
            r#type: Type(ty),
            init: if imported {
                GlobalInit::None
            } else {
                GlobalInit::Data
            },
            first_item: count(program.data_items.len())?,
            item_count: count(data.len())?,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Bits { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
        };
        program.data_items.extend(data.iter().map(|item| {
            let ty = Type(item.ty);
            DataItem {
                kind: DataItemKind(item.kind as u8),
                r#type: ty,
                constant: Constant {
                    kind: if ty.is_float() {
                        ValueKind::Float
                    } else {
                        ValueKind::Integer
                    },
                    float_kind: if ty.is_float() {
                        ty.kind()
                    } else {
                        TypeKind::Void
                    },
                    bits: item.bits,
                },
                address: item.symbol,
                amount: item.amount,
            }
        }));
        let kind = if imported {
            SymbolKind::GlobalDeclaration
        } else {
            SymbolKind::GlobalDefinition
        };
        program
            .declare_global(symbol, kind, &global)
            .map_err(allocation)?;
        let facts = &mut program.symbols[symbol as usize].metadata.facts;
        facts.binding = ir::SymbolBindingMode(binding as u8);
        facts.storage = ir::GlobalStorageMode(storage as u8);
        Ok(())
    }

    pub(super) fn body(&self, symbol: u32, body: Body) -> io::Result<()> {
        let mut program = self.0.borrow_mut();
        let mut builder = OwnedBodyBuilder::open(&mut program, symbol).map_err(allocation)?;
        builder.with_program_builder(&mut program, |b| {
            if b.commit_owned(body).map_err(allocation)? {
                Ok(())
            } else {
                Err(io::Error::other(
                    b.construction_error().to_string_lossy().into_owned(),
                ))
            }
        })?;
        builder.into_attached(&mut program);
        Ok(())
    }
}
