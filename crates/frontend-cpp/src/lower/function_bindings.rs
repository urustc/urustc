//! Translation of dev/src/lower/function_bindings.cpp.
#![forbid(unsafe_code)]

use super::function_records_h::FunctionEntity;
use super::lowir_instruction_h::SymbolId;
use super::lowir_program_h::FunctionBinding;
use super::program_lowering_h::UnitLowering;
use crate::compat::{BadAlloc, byte_string::ByteString};
use std::ffi::CStr;

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn function_bindings(
        &self,
        function: &'u FunctionEntity,
        symbol: SymbolId,
        object: &ByteString,
    ) -> Result<(), BadAlloc> {
        let binding = self.unit_graph().wasm_binding(Some(function));
        let name = |text: &CStr| self.intern_bytes(text.to_bytes());
        if !function.defined.get() && (binding.module.is_some() || binding.import_name.is_some()) {
            let module = crate::compat::cpp_try!(name(
                binding.module.map_or(c"env", |name| name.as_c_str()),
            ));
            let imported = match binding.import_name {
                Some(name) => name.as_c_str(),
                None => object.as_c_str(),
            };
            let name = crate::compat::cpp_try!(name(imported));
            crate::compat::cpp_try!(self.program_.push_function_binding(FunctionBinding {
                symbol,
                module,
                name,
                imported: true,
            }));
        }
        if let Some(text) = binding.export_name {
            let name = crate::compat::cpp_try!(name(text.as_c_str()));
            crate::compat::cpp_try!(self.program_.push_function_binding(FunctionBinding {
                symbol,
                module: 0,
                name,
                imported: false,
            }));
        }
        Ok(())
    }
}
