//! Translation of dev/src/backend/lowir_c_direct.cpp.
use super::allocation_cpp::Error;
use super::backend_lowir_c_module_h::{CppgmLowir, ErrorText};
use super::lowir_interface_h::{BodyConstruction, CppgmBodyBuffers, CppgmBodyCounts};
use super::lowir_program_h::SymbolKind;
use crate::body_loan::DetachedFunctionBody;
impl CppgmLowir {
    pub fn reserve_body(
        &mut self,
        error: &mut ErrorText<'_>,
        symbol: u32,
        minimum: &CppgmBodyCounts,
        buffers: &mut CppgmBodyBuffers,
    ) -> Result<bool, Error> {
        if !self.ready(error) {
            return Ok(false);
        }
        if symbol as usize >= self.program.symbols.len()
            || self.program.symbols[symbol as usize].kind != SymbolKind::FunctionDefinition
        {
            return Ok(Self::fail(
                error,
                b"direct body requires a defined function",
            ));
        }
        let mut detached = DetachedFunctionBody::open(&mut self.program, symbol);
        let mut builder = detached.builder()?;
        Ok(builder.reserve(minimum, buffers)?
            || Self::fail(error, builder.construction_error().to_bytes()))
    }
    pub fn commit_body(
        &mut self,
        error: &mut ErrorText<'_>,
        symbol: u32,
        counts: &CppgmBodyCounts,
        temp_count: u32,
    ) -> Result<bool, Error> {
        if !self.ready(error) {
            return Ok(false);
        }
        if symbol as usize >= self.program.symbols.len()
            || self.program.symbols[symbol as usize].kind != SymbolKind::FunctionDefinition
        {
            return Ok(Self::fail(error, b"no open direct body"));
        }
        if !self.records.is_empty() {
            self.resolve_body_records(symbol, counts)?;
        }
        let mut detached = DetachedFunctionBody::open(&mut self.program, symbol);
        let mut builder = detached.builder()?;
        if !builder.commit(counts, temp_count)? {
            return Ok(Self::fail(error, builder.construction_error().to_bytes()));
        }
        Ok(true)
    }
}
