//! Translation of dev/src/lower/asm_data_lowering.cpp.
#![forbid(unsafe_code)]
use super::asm_model_h::{Dialect, Piece};
use super::assembly_packet_h::PacketInput;
use super::ast_declarations_h::{AsmDecl, Decl, DeclKind, LinkageDecl, NamespaceDecl};
use super::ast_names_h::OptChildList;
use super::lowir_assembly_h::AssemblyGlobal;
use super::program_lowering_cpp::ProgramFailure;
use super::program_lowering_h::UnitLowering;
use super::target_model_h::is_aarch64;
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, RuntimeError, byte_string::StringError};

#[derive(Debug)]
pub enum AsmDataLoweringFailure {
    Allocation(BadAlloc),
    Length(RuntimeError),
    Internal(super::internal_error_h::InternalError),
}
impl From<BadAlloc> for AsmDataLoweringFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for AsmDataLoweringFailure {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            StringError::Length(e) => Self::Length(e),
        }
    }
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn assembly_declarations(&self, list: &OptChildList<Decl>) -> Result<(), ProgramFailure> {
        for link in list.as_slice() {
            let decl = link.get().must();
            if decl.kind == DeclKind::Asm {
                crate::compat::cpp_try!(self.asm_declaration(decl.cast::<AsmDecl>().get()));
            } else if decl.kind == DeclKind::Namespace {
                crate::compat::cpp_try!(
                    self.assembly_declarations(&decl.cast::<NamespaceDecl>().declarations,)
                );
            } else if decl.kind == DeclKind::Linkage {
                crate::compat::cpp_try!(
                    self.assembly_declarations(&decl.cast::<LinkageDecl>().declarations,)
                );
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn asm_declaration(&self, decl: &AsmDecl) -> Result<(), ProgramFailure> {
        let defaults = PacketInput::default();
        let mut packet = PacketInput {
            text: decl.assembly_bytes(),
            ..defaults
        };
        packet.definition.piece_count = 1;
        if is_aarch64(self.program_.target()) {
            packet.definition.dialect = Dialect::AArch64;
        }
        let defaults = Piece::default();
        let piece = Piece {
            count: decl.assembly_size(),
            ..defaults
        };
        packet.pieces = std::slice::from_ref(&piece);
        let mut item = AssemblyGlobal::default();
        let location = crate::compat::cpp_try!(self.debug_location(decl.base_.location));
        item.definition = self
            .program_
            .add_assembly(&packet, &[], location)
            .map_err(|e| ProgramFailure::Asm(e.into()))?;
        crate::compat::cpp_try!(self.program_.push_assembly_global(item));
        Ok(())
    }
}
