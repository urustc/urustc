//! Translation of dev/src/backend/lowir_c_assembly.cpp.
use super::allocation_cpp::Error;
use super::asm_model_h as model;
use super::assembly_packet_h::PacketInput;
use super::backend_lowir_c_module_cpp::{r#type, valid_type};
use super::backend_lowir_c_module_h::{AssemblyInput, CppgmLowir, ErrorText};
use super::lowir_instruction_h::DebugLocation;
use super::lowir_interface_h::*;
use super::lowir_types_h::Type;
use crate::compat::{BadAlloc, vector};
fn zero(bytes: &[u8]) -> bool {
    for &byte in bytes {
        if byte != 0 {
            return false;
        }
    }
    true
}
fn slice(first: u32, count: u32, size: u32) -> bool {
    first <= size && count <= size - first
}
fn registers(
    from: Option<&[CppgmAsmRegister]>,
    count: u32,
    to: &mut Vec<model::Register>,
) -> Result<bool, BadAlloc> {
    let from = from.unwrap_or_default();
    for i in 0..count {
        let from = &from[i as usize];
        if !zero(&from.reserved) {
            return Ok(false);
        }
        vector::push(
            to,
            model::Register {
                bank: model::RegisterBank(from.bank),
                number: from.number,
                bits: from.bits,
                offset: from.offset,
            },
        )?;
    }
    Ok(true)
}
#[derive(Default)]
struct Tables {
    operands: Vec<model::Operand>,
    types: Vec<Type>,
    alternatives: Vec<model::Alternative>,
    groups: Vec<model::RegisterGroup>,
    immediates: Vec<model::Immediate>,
    pieces: Vec<model::Piece>,
    registers: Vec<model::Register>,
    clobbers: Vec<model::Register>,
}
impl Drop for Tables {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.clobbers));
        drop(std::mem::take(&mut self.registers));
        drop(std::mem::take(&mut self.pieces));
        drop(std::mem::take(&mut self.immediates));
        drop(std::mem::take(&mut self.groups));
        drop(std::mem::take(&mut self.alternatives));
        drop(std::mem::take(&mut self.types));
        drop(std::mem::take(&mut self.operands));
    }
}
fn constraints(
    input: &AssemblyInput<'_>,
    tables: &mut Tables,
) -> Result<Option<&'static [u8]>, BadAlloc> {
    let record = input.record();
    let groups = input.groups().unwrap_or_default();
    let immediates = input.immediates().unwrap_or_default();
    let alternatives = input.alternatives().unwrap_or_default();
    for i in 0..record.group_count {
        let from = &groups[i as usize];
        if from.reserved != 0
            || !slice(
                from.first_register,
                from.register_count as u32,
                record.register_count,
            )
        {
            return Ok(Some(b"invalid assembly register group"));
        }
        vector::push(
            &mut tables.groups,
            model::RegisterGroup {
                first_register: from.first_register,
                register_count: from.register_count,
            },
        )?;
    }
    for i in 0..record.immediate_count {
        let from = &immediates[i as usize];
        if from.is_signed > 1 || !zero(&from.reserved) {
            return Ok(Some(b"invalid assembly immediate domain"));
        }
        vector::push(
            &mut tables.immediates,
            model::Immediate {
                kind: model::ImmediateKind(from.kind),
                is_signed: from.is_signed != 0,
                low: model::Bits {
                    low: from.low.low,
                    high: from.low.high,
                },
                high: model::Bits {
                    low: from.high.low,
                    high: from.high.high,
                },
            },
        )?;
    }
    for i in 0..record.alternative_count {
        let from = &alternatives[i as usize];
        if from.early_write > 1
            || from.reserved != 0
            || !slice(
                from.first_group,
                from.group_count as u32,
                record.group_count,
            )
            || !slice(
                from.first_immediate,
                from.immediate_count as u32,
                record.immediate_count,
            )
        {
            return Ok(Some(b"invalid assembly alternative"));
        }
        vector::push(
            &mut tables.alternatives,
            model::Alternative {
                first_group: from.first_group,
                first_immediate: from.first_immediate,
                matching: from.matching,
                group_count: from.group_count,
                immediate_count: from.immediate_count,
                locations: from.locations,
                early_write: from.early_write != 0,
            },
        )?;
    }
    Ok(None)
}
fn operands(
    input: &AssemblyInput<'_>,
    tables: &mut Tables,
    target: super::target_model_h::Target,
) -> Result<Option<&'static [u8]>, BadAlloc> {
    let record = input.record();
    let operands = input.operands().unwrap_or_default();
    let pieces = input.pieces().unwrap_or_default();
    for i in 0..record.operand_count {
        let from = &operands[i as usize];
        if !valid_type(from.r#type, target)
            || from.input_storage > 1
            || !zero(&from.reserved)
            || !slice(
                from.first_alternative,
                from.alternative_count as u32,
                record.alternative_count,
            )
        {
            return Ok(Some(b"invalid assembly operand boundary"));
        }
        vector::push(
            &mut tables.operands,
            model::Operand {
                input: from.input,
                output: from.output,
                first_alternative: from.first_alternative,
                alternative_count: from.alternative_count,
                flags: from.flags,
                input_storage: from.input_storage != 0,
                condition: from.condition,
            },
        )?;
        vector::push(&mut tables.types, r#type(from.r#type))?;
    }
    for i in 0..record.piece_count {
        let from = &pieces[i as usize];
        if !zero(&from.reserved) {
            return Ok(Some(b"invalid assembly template piece"));
        }
        if from.kind == model::PieceKind::Text.0 && !slice(from.first, from.count, record.text_size)
        {
            return Ok(Some(b"assembly text piece is out of bounds"));
        }
        vector::push(
            &mut tables.pieces,
            model::Piece {
                kind: model::PieceKind(from.kind),
                format: model::Format(from.format),
                bits: from.bits,
                offset: from.offset,
                operand: from.operand,
                first: from.first,
                count: from.count,
            },
        )?;
    }
    Ok(None)
}
fn convert(
    input: &AssemblyInput<'_>,
    error: &ErrorText<'_>,
    tables: &mut Tables,
    target: super::target_model_h::Target,
) -> Result<Option<&'static [u8]>, BadAlloc> {
    let record = input.record();
    if (record.text_size != 0 && input.text().is_null())
        || (record.operand_count != 0 && input.operands().is_none())
        || (record.alternative_count != 0 && input.alternatives().is_none())
        || (record.group_count != 0 && input.groups().is_none())
        || (record.register_count != 0 && input.registers().is_none())
        || (record.immediate_count != 0 && input.immediates().is_none())
        || (record.piece_count != 0 && input.pieces().is_none())
        || (record.clobber_count != 0 && input.clobbers().is_none())
    {
        return Ok(Some(b"null assembly table"));
    }
    if record.text_size != 0 && input.text().bytes(error).contains(&0) {
        return Ok(Some(b"null byte in assembly text"));
    }
    if !registers(
        input.registers(),
        record.register_count,
        &mut tables.registers,
    )? {
        return Ok(Some(b"invalid assembly register view"));
    }
    if !registers(input.clobbers(), record.clobber_count, &mut tables.clobbers)? {
        return Ok(Some(b"invalid assembly register clobber"));
    }
    let problem = constraints(input, tables)?;
    if problem.is_some() {
        Ok(problem)
    } else {
        operands(input, tables, target)
    }
}
impl CppgmLowir {
    pub fn assembly(
        &mut self,
        error: &mut ErrorText<'_>,
        input: &AssemblyInput<'_>,
    ) -> Result<u32, Error> {
        if !self.ready(error) {
            return Ok(CPPGM_NO_ID);
        }
        let record = input.record();
        let mut tables = Tables::default();
        let mut where_ = DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        let problem = convert(input, error, &mut tables, self.program.target)?;
        if let Some(problem) = problem {
            Self::fail(error, problem);
            return Ok(CPPGM_NO_ID);
        }
        if let Some(location) = input.location()
            && !Self::location(
                &self.debug_files,
                &self.program.debug,
                error,
                location,
                &mut where_,
            )
        {
            return Ok(CPPGM_NO_ID);
        }
        let packet = PacketInput {
            definition: model::Template {
                dialect: model::Dialect(record.dialect),
                memory: model::Memory(record.memory),
                properties: record.properties,
                state_read: record.state_read,
                state_write: record.state_write,
                argument_count: record.argument_count,
                operand_count: record.operand_count,
                piece_count: record.piece_count,
                clobber_count: record.clobber_count,
                ..model::Template::default()
            },
            text: input.text().bytes(error),
            operands: &tables.operands,
            alternatives: &tables.alternatives,
            groups: &tables.groups,
            immediates: &tables.immediates,
            pieces: &tables.pieces,
            registers: &tables.registers,
            clobbers: &tables.clobbers,
        };
        Ok(super::lowir_assembly_builder_cpp::add_assembly(
            &mut self.program,
            &packet,
            &tables.types,
            where_,
        )?)
    }
}
