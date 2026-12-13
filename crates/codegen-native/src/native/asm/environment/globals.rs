//! Translation of dev/src/native/asm/environment.cpp.
use super::{
    allocation_cpp::Error,
    asm_model_h::Dialect,
    assembly_module_expand_h::ModuleExpander,
    assembly_module_text_h::{ModuleError, ModuleErrorKind, ModuleLine, module_lines},
    backend_error_h::BackendError,
    lowir_program_h::{FunctionBody, Program},
    native_asm_binding_h::prepare_assembly_source,
    native_asm_environment_h::{AssemblyEnvironment, EnvironmentError, PrepareGlobal},
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

impl AssemblyEnvironment {
    pub fn new(program: &Program, prepare: Option<PrepareGlobal>) -> Result<Self, BadAlloc> {
        let mut environment = Self {
            program_address_: std::ptr::from_ref(program),
            prepare_: prepare,
            current_: ModuleExpander::with_dialect(if prepare.is_some() {
                Dialect::AArch64
            } else {
                Dialect::Att
            })
            .map_err(|error| match error.into_kind() {
                ModuleErrorKind::Allocation(error) => error,
                _ => unreachable!("constructing an empty module expander can only fail allocation"),
            })?,
            snapshots_: Vec::new(),
            sources_: Vec::new(),
        };
        vector::push_with(&mut environment.snapshots_, || {
            Ok::<_, BadAlloc>(environment.current_.clone())
        })?;
        Ok(environment)
    }

    fn ensure(&mut self, program: &Program, prefix: u32) -> Result<(), EnvironmentError> {
        let module = program.assembly.get();
        if (module.is_none() && prefix != 0)
            || module.is_some_and(|module| prefix as usize > module.globals.len())
        {
            return Err(Error::from(BackendError::from_cstr(
                c"assembly environment prefix is out of range",
            )?)
            .into());
        }
        while self.sources_.len() < prefix as usize {
            let module = module.unwrap();
            let item = &module.globals[self.sources_.len()];
            let mut source = ByteString::new();
            let mut symbols = Vec::new();
            let mut labels = Vec::new();
            if let Some(prepare) = self.prepare_ {
                prepare(
                    program,
                    item,
                    self.sources_.len() as u64,
                    &mut source,
                    &mut symbols,
                )?;
            } else {
                let mut constants = FunctionBody::default();
                vector::assign_copy(&mut constants.literals, &item.literals)?;
                prepare_assembly_source(
                    module,
                    item.definition,
                    &constants,
                    &item.arguments,
                    &mut source,
                    (&mut symbols, &mut labels),
                    None,
                )?;
            }
            let dialect = if self.prepare_.is_some() {
                Dialect::AArch64
            } else {
                Dialect::Att
            };
            let lines = module_lines(&source, &symbols, &labels, dialect)?;
            let expanded = self.current_.expand(&lines, None)?;
            vector::push(&mut self.sources_, expanded)?;
            drop(lines);
            vector::push_with(&mut self.snapshots_, || {
                Ok::<_, EnvironmentError>(self.current_.clone())
            })?;
        }
        Ok(())
    }

    pub fn snapshot(
        &mut self,
        program: &Program,
        prefix: u32,
    ) -> Result<ModuleExpander, EnvironmentError> {
        self.ensure(program, prefix)?;
        Ok(self.snapshots_[prefix as usize].clone())
    }

    pub fn globals(&mut self, program: &Program) -> Result<&[Vec<ModuleLine>], EnvironmentError> {
        let prefix = program
            .assembly
            .get()
            .map_or(0, |module| module.globals.len() as u32);
        self.ensure(program, prefix)?;
        Ok(&self.sources_)
    }
}
