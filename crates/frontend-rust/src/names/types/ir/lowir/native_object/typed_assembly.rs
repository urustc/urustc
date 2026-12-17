//! Populate the shared assembly packet directly as the Rust template is lowered.
use super::{Context, count};
pub(crate) use asm::Register;
use std::io;
use urc_lowir::{
    lowir_assembly_builder_h::{PacketInput, add_assembly, asm_model_h as asm},
    lowir_instruction_h::DebugLocation,
    lowir_types_h::Type,
};

pub(crate) fn register(bank: u8, number: u8, bits: u16, offset: u8) -> Register {
    Register {
        bank: asm::RegisterBank(bank),
        number,
        bits,
        offset,
    }
}

pub(crate) fn piece_text(first: u32, end: u32) -> asm::Piece {
    asm::Piece {
        first,
        count: end - first,
        ..Default::default()
    }
}

pub(crate) fn piece_operand(operand: u32, format: u8, bits: u16, offset: u8) -> asm::Piece {
    asm::Piece {
        kind: asm::PieceKind(1),
        operand,
        format: asm::Format(format),
        bits,
        offset,
        ..Default::default()
    }
}

#[derive(Default)]
pub(crate) struct Assembly<'a> {
    pub(crate) dialect: u8,
    pub(crate) memory: u8,
    pub(crate) properties: u16,
    pub(crate) state_read: u32,
    pub(crate) state_write: u32,
    pub(crate) arguments: u32,
    pub(crate) text: &'a str,
    pub(crate) pieces: Vec<asm::Piece>,
    pub(crate) clobbers: Vec<Register>,
    pub(crate) operands: Vec<asm::Operand>,
    pub(crate) types: Vec<Type>,
    pub(crate) alternatives: Vec<asm::Alternative>,
    pub(crate) groups: Vec<asm::RegisterGroup>,
    pub(crate) registers: Vec<Register>,
}

impl Assembly<'_> {
    pub(crate) fn operand(
        &mut self,
        ty: u64,
        input: u32,
        output: u32,
        flags: u8,
        input_storage: bool,
        alternative: Option<(u8, bool, Vec<Register>)>,
    ) {
        let first_alternative = self.alternatives.len() as u32;
        let alternative_count = u16::from(alternative.is_some());
        if let Some((locations, early_write, registers)) = alternative {
            let first_group = self.groups.len() as u32;
            let group_count = registers.len() as u16;
            for register in registers {
                self.groups.push(asm::RegisterGroup {
                    first_register: self.registers.len() as u32,
                    register_count: 1,
                });
                self.registers.push(register);
            }
            self.alternatives.push(asm::Alternative {
                first_group,
                group_count,
                locations,
                early_write,
                ..Default::default()
            });
        }
        self.types.push(Type(ty));
        self.operands.push(asm::Operand {
            input,
            output,
            flags,
            first_alternative,
            alternative_count,
            input_storage,
            ..Default::default()
        });
    }
}

impl Context {
    pub(crate) fn assembly(&self, assembly: &Assembly<'_>) -> io::Result<u32> {
        let packet = PacketInput {
            definition: asm::Template {
                dialect: asm::Dialect(assembly.dialect),
                memory: asm::Memory(assembly.memory),
                properties: assembly.properties,
                state_read: assembly.state_read,
                state_write: assembly.state_write,
                argument_count: assembly.arguments,
                operand_count: count(assembly.operands.len())?,
                piece_count: count(assembly.pieces.len())?,
                clobber_count: count(assembly.clobbers.len())?,
                ..Default::default()
            },
            text: assembly.text.as_bytes(),
            operands: &assembly.operands,
            alternatives: &assembly.alternatives,
            groups: &assembly.groups,
            registers: &assembly.registers,
            immediates: &[],
            pieces: &assembly.pieces,
            clobbers: &assembly.clobbers,
        };
        let location = DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        add_assembly(&mut self.0.borrow_mut(), &packet, &assembly.types, location)
            .map_err(|error| io::Error::other(format!("assembly template: {error:?}")))
    }
}

impl super::super::Unit<'_> {
    pub(crate) fn module_assembly(
        &mut self,
        index: u32,
        function: Option<(u32, u32)>,
    ) -> io::Result<()> {
        use urc_lowir::{
            lowir_assembly_functions_cpp::retain_assembly_function,
            lowir_assembly_h::AssemblyGlobal,
            lowir_types_h::{Opcode, TypeKind},
        };
        let definition = self.assembly(index)?;
        let range = self.program.inline_assembly[index as usize].arguments();
        let mut literals = Vec::new();
        let arguments = self.program.inline_arguments[range]
            .iter()
            .map(|arg| self.assembly_input(arg, &mut literals))
            .collect::<io::Result<Vec<_>>>()?;
        if let Some((symbol, temps)) = function {
            // Keep the declared parameters, with no compiler-generated prologue.
            // The shared validator expects a single block ending in unreachable.
            let mut call = super::instruction(Opcode::Asm.0, TypeKind::Void.0.into());
            call.immediate = definition.into();
            call.extra_count = count(arguments.len())?;
            let end = super::instruction(Opcode::Unreachable.0, TypeKind::Void.0.into());
            self.context.body(
                symbol,
                super::Body {
                    temps,
                    literals,
                    operands: arguments,
                    layout: vec![0],
                    instructions: vec![call, end],
                    ..Default::default()
                },
            )?;
            retain_assembly_function(
                &mut self.context.0.borrow_mut(),
                symbol,
                asm::FunctionUnwind::None,
            )
            .map_err(super::allocation)
        } else {
            let mut program = self.context.0.borrow_mut();
            let module = program
                .assembly
                .get_mut()
                .expect("registered assembly template");
            module.globals.push(AssemblyGlobal {
                definition,
                arguments,
                literals,
            });
            Ok(())
        }
    }
}
