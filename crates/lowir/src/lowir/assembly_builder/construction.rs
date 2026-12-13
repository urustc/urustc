//! Translation of dev/src/lowir/assembly_builder.cpp.
use super::asm_model_h::PieceKind;
use super::assembly_packet_h::PacketInput;
use super::lowir_assembly_h::*;
use super::lowir_instruction_h::DebugLocation;
use super::lowir_program_h::Program;
use super::lowir_types_h::Type;
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    decimal,
    owned::Owned,
    vector,
};

fn append<T: Copy>(into: &mut Vec<T>, from: &[T]) -> Result<u32, BadAlloc> {
    let first = into.len() as u32;
    if !from.is_empty() {
        vector::insert_copy(into, from)?;
    }
    Ok(first)
}

pub fn add_assembly(
    program: &mut Program,
    packet: &PacketInput<'_>,
    types: &[Type],
    location: DebugLocation,
) -> Result<u32, StringError> {
    if program.assembly.is_null() {
        program.assembly.reset(Some(Owned::try_new_with(|| {
            Ok::<_, BadAlloc>(AssemblyModule::default())
        })?));
    }
    let module = program.assembly.get_mut().expect("assembly module");
    let text = module.text.len() as u32;
    module.text.append(packet.text)?;
    let registers = append(&mut module.registers, packet.registers)?;
    let clobbers = append(&mut module.clobbers, packet.clobbers)?;
    let immediates = append(&mut module.immediates, packet.immediates)?;
    let groups = module.groups.len() as u32;
    for &group in packet.groups {
        let mut group = group;
        group.first_register = group.first_register.wrapping_add(registers);
        vector::push(&mut module.groups, group)?;
    }
    let alternatives = module.alternatives.len() as u32;
    for &alternative in packet.alternatives {
        let mut alternative = alternative;
        alternative.first_group = alternative.first_group.wrapping_add(groups);
        alternative.first_immediate = alternative.first_immediate.wrapping_add(immediates);
        vector::push(&mut module.alternatives, alternative)?;
    }
    let operands = module.operands.len() as u32;
    for (i, &base) in packet.operands.iter().enumerate() {
        let mut operand = AssemblyOperand {
            base_: base,
            r#type: types[i],
        };
        operand.base_.first_alternative =
            operand.base_.first_alternative.wrapping_add(alternatives);
        vector::push(&mut module.operands, operand)?;
    }
    let pieces = module.pieces.len() as u32;
    for &piece in packet.pieces {
        let mut piece = piece;
        if piece.kind == PieceKind::Text {
            piece.first = piece.first.wrapping_add(text);
        }
        vector::push(&mut module.pieces, piece)?;
    }
    let mut definition = AssemblyTemplate::default();
    definition.base_ = packet.definition;
    definition.base_.first_operand = definition.base_.first_operand.wrapping_add(operands);
    definition.base_.first_piece = definition.base_.first_piece.wrapping_add(pieces);
    definition.base_.first_clobber = definition.base_.first_clobber.wrapping_add(clobbers);
    definition.location = location;
    let id = module.templates.len() as u32;
    // Literal + rvalue string reuses the temporary to_string buffer.
    let mut name = decimal::unsigned(id as u64)?;
    name.insert_prefix(b"_cppgm_asm.")?;
    definition.name = program.names.intern_bytes(name.as_bytes())?;
    vector::push(&mut module.templates, definition)?;
    Ok(id)
}
