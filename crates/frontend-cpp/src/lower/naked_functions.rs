use super::asm_model_h::{AP_SIDE_EFFECT, Dialect, Memory, Piece, PieceKind};
use super::assembly_packet_h::PacketInput;
use super::ast_statements_h::{AsmStmt, CompoundStmt, Stmt, compound_statements};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::FunctionLowering;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_types_h::{Opcode, Type, TypeKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_aarch64;
use crate::compat::{
    byte_string::{ByteString, StringError},
    node::{Must as _, Node},
};

fn append_source(
    statement: Node<'_, Stmt>,
    text: &mut ByteString,
    environment: &mut u32,
) -> Result<(), StringError> {
    if let Some(compound) = statement.downcast::<CompoundStmt>() {
        for child in compound_statements(compound) {
            append_source(child, text, environment)?;
        }
    } else if let Some(source) = statement.downcast::<AsmStmt>() {
        *environment = source.assembly_environment;
        let program = source.program.get().must();
        let (packet_text, pieces) = program.packet.get().must().text_pieces();
        for piece in pieces {
            let first = piece.first as usize;
            text.append(&packet_text[first..first + piece.count as usize])?;
        }
        text.push_back(b'\n')?;
    }
    Ok(())
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn lower_naked_definition(
        &self,
        body: Node<'u, CompoundStmt>,
    ) -> Result<(), EmissionFailure> {
        let mut text = ByteString::new();
        let mut environment = 0;
        append_source(body.upcast(), &mut text, &mut environment).map_err(SymbolFailure::from)?;
        let mut packet = PacketInput::default();
        packet.definition.environment = self.lowering_.assembly_environment(environment);
        packet.definition.dialect = if is_aarch64(self.program_.target()) {
            Dialect::AArch64
        } else {
            Dialect::Att
        };
        packet.definition.memory = Memory::ReadWrite;
        packet.definition.properties = AP_SIDE_EFFECT;
        packet.definition.piece_count = 1;
        let text_size = text.len() as u32;
        packet.text = &text.as_bytes()[..text_size as usize];
        let piece = Piece {
            kind: PieceKind::Text,
            count: text_size,
            ..Piece::default()
        };
        packet.pieces = std::slice::from_ref(&piece);
        let mut inst = make_instruction(Opcode::Asm, Type::scalar(TypeKind::Void));
        let location = self.lowering_.debug_location(body.base_.location)?;
        inst.immediate = self
            .program_
            .add_assembly(&packet, &[], location)
            .map_err(SymbolFailure::from)? as i64;
        self.builder_.append(inst)?;
        self.terminate(&make_instruction(
            Opcode::Unreachable,
            Type::scalar(TypeKind::Void),
        ))?;
        self.builder_.finish();
        Ok(())
    }
}
