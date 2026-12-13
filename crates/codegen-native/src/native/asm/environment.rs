//! Translation of dev/src/native/asm/environment.h.
use super::{
    allocation_cpp::Error,
    assembly_module_expand_h::ModuleExpander,
    assembly_module_text_h::{ModuleError, ModuleErrorKind, ModuleLine},
    assembly_parser_h::SymbolUse,
    lowir_assembly_h::AssemblyGlobal,
    lowir_program_h::Program,
};
use crate::compat::byte_string::ByteString;

pub type PrepareGlobal = fn(
    &Program,
    &AssemblyGlobal,
    u64,
    &mut ByteString,
    &mut Vec<SymbolUse>,
) -> Result<(), EnvironmentError>;

// Prefix snapshots retain typed identities and share the expansion budget.
pub struct AssemblyEnvironment {
    // Retains the source identity and pointer-sized slot. It is never used
    // to read Program; each demand receives the corresponding live borrow.
    pub(super) program_address_: *const Program,
    pub(super) prepare_: Option<PrepareGlobal>,
    pub(super) current_: ModuleExpander,
    pub(super) snapshots_: Vec<ModuleExpander>,
    pub(super) sources_: Vec<Vec<ModuleLine>>,
}

// C++ distinguishes the assembly exception from other errors. The binding
// catch converts only the former and leaves the rest on their original path.
pub enum EnvironmentError {
    Native(Error),
    Module(ModuleError),
}

impl From<Error> for EnvironmentError {
    fn from(error: Error) -> Self {
        Self::Native(error)
    }
}

impl From<ModuleError> for EnvironmentError {
    fn from(error: ModuleError) -> Self {
        match error.into_kind() {
            ModuleErrorKind::Native(error) => Self::Native(error),
            error => Self::Module(ModuleError::throw(error)),
        }
    }
}

impl From<crate::compat::BadAlloc> for EnvironmentError {
    fn from(error: crate::compat::BadAlloc) -> Self {
        Self::Native(error.into())
    }
}

impl Drop for AssemblyEnvironment {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.sources_));
        drop(std::mem::take(&mut self.snapshots_));
    }
}
