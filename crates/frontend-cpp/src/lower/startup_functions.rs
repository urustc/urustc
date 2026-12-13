//! Translation of dev/src/lower/startup_functions.cpp.
#![forbid(unsafe_code)]

use super::ir_symbol_model_h::{CUM_NO, LLM_C, SBM_INTERNAL, SBM_STRONG, SF_OBJECT_ROOT};
use super::lowir_builder_h::OwnedBodyBuilder;
use super::lowir_instruction_h::{Constant, Literal, SymbolId, Value, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::{Global, Parameter, Signature, SymbolKind};
use super::lowir_types_h::{GlobalInit, Type, TypeKind, ValueKind};
use super::program_lowering_cpp::ProgramFailure;
use super::program_lowering_h::UnitLowering;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::{BadAlloc, byte_string::ByteString, decimal};

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn startup_functions(&self) -> Result<(), ProgramFailure> {
        crate::compat::cpp_try!(self.emit_lifetime_functions(false));
        self.emit_lifetime_functions(true)
    }

    fn emit_lifetime_functions(&self, shutdown: bool) -> Result<(), ProgramFailure> {
        let Some((register_callback, functions)) = self.pending_lifetime_hooks(shutdown)? else {
            return Ok(());
        };
        for hook in functions {
            let Some(mut function) = hook.resolve()? else {
                continue;
            };
            if register_callback {
                function = crate::compat::cpp_try!(self.shutdown_registration(function));
            }
            let fini = shutdown && !register_callback;
            let table = crate::compat::cpp_try!(self.new_symbol(if fini {
                b"__cppgm_shutdown"
            } else {
                b"__cppgm_startup"
            },));
            let global = Global {
                typed: true,
                r#type: self.program_.pointer_type(),
                init: GlobalInit::Address,
                constant: Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                },
                address: function,
                addend: 0,
                first_item: 0,
                item_count: 0,
            };
            crate::compat::cpp_try!(self.program_.declare_global(
                table,
                SymbolKind::GlobalDefinition,
                &global,
            ));
            let priority = crate::compat::cpp_try!(decimal::unsigned(u64::from(hook.priority())));
            let mut section = crate::compat::cpp_try!(ByteString::from_bytes(if fini {
                b".fini_array."
            } else {
                b".init_array."
            }));
            crate::compat::cpp_try!(section.append(priority.as_bytes()));
            let section = crate::compat::cpp_try!(self.intern_bytes(section.as_bytes()));
            self.program_.set_lifetime_symbol_metadata(
                table,
                section,
                SBM_INTERNAL,
                SF_OBJECT_ROOT.0,
            );
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .globals
                    .set(self.counters_.globals.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.globals.get();
                    counter.pre_increment();
                    self.counters_.globals.set(counter);
                }
            }
        }
        Ok(())
    }

    fn cxa_atexit_function(&self) -> Result<SymbolId, SymbolFailure> {
        if self.cxa_atexit_.get() != kNoId {
            return Ok(self.cxa_atexit_.get());
        }
        let program = &self.program_;
        let mut signature = Signature {
            first_parameter: program.parameters_len() as u32,
            parameter_count: 3,
            result: Type::scalar(TypeKind::I32),
            boundary: Default::default(),
        };
        signature.boundary.unwind = CUM_NO;
        // Parameter() value-initializes the name, type and metadata.
        let parameter = Parameter {
            name: 0,
            r#type: program.pointer_type(),
            metadata: Default::default(),
        };
        let end = program.parameters_len();
        crate::compat::cpp_try!(program.fill_lifetime_parameters(
            end,
            signature.parameter_count as usize,
            parameter,
        ));
        self.cxa_atexit_.set(crate::compat::cpp_try!(
            self.new_symbol(b"__cppgm_runtime_cxa_atexit")
        ));
        let symbol = self.cxa_atexit_.get();
        let signature = crate::compat::cpp_try!(program.add_signature(&signature));
        crate::compat::cpp_try!(program.declare_function(
            symbol,
            SymbolKind::FunctionDeclaration,
            signature,
        ));
        program.set_symbol_linkage(symbol as usize, LLM_C);
        program.set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(&b"__cxa_atexit"[..12]));
        program.set_symbol_object(symbol as usize, object);
        Ok(symbol)
    }

    fn shutdown_registration(&self, callback: SymbolId) -> Result<SymbolId, ProgramFailure> {
        let darwin = self.darwin_host_objects();
        let registrar = if darwin {
            crate::compat::cpp_try!(self.cxa_atexit_function())
        } else {
            crate::compat::cpp_try!(self.atexit_function())
        };
        let dso = if darwin {
            crate::compat::cpp_try!(self.dso_handle())
        } else {
            kNoId
        };
        let symbol = crate::compat::cpp_try!(self.new_symbol(b"__cppgm_register_shutdown"));
        let program = &self.program_;
        let signature = Signature {
            first_parameter: 0,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        let id = crate::compat::cpp_try!(program.add_signature(&signature));
        crate::compat::cpp_try!(program.declare_function(
            symbol,
            SymbolKind::FunctionDefinition,
            id
        ));
        program.set_symbol_binding(symbol as usize, SBM_INTERNAL);
        self.publish_shutdown_registration(
            symbol,
            callback,
            dso,
            registrar,
            darwin,
            signature.result,
        )?;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        Ok(symbol)
    }
}

pub(super) fn build_shutdown_body(
    body: &mut OwnedBodyBuilder,
    entry_name: super::lowir_name_table_h::NameId,
    callback: SymbolId,
    dso: SymbolId,
    registrar: SymbolId,
    darwin: bool,
    result: Type,
) -> Result<(), BadAlloc> {
    let entry = crate::compat::cpp_try!(body.add_block(entry_name, BlockKind::Plain));
    crate::compat::cpp_try!(body.place_block(entry));
    body.set_insertion_block(entry);
    let mut args = [Value::symbol(callback), Value::none(), Value::none()];
    if darwin {
        args[1] = crate::compat::cpp_try!(body.integer(0));
        args[2] = Value::symbol(dso);
    }
    crate::compat::cpp_try!(body.call(
        Type::scalar(TypeKind::I32),
        Value::symbol(registrar),
        &args[..if darwin { 3 } else { 1 }],
        kNoId,
        0,
        0,
    ));
    crate::compat::cpp_try!(body.ret(result, Value::none()));
    body.finish();
    Ok(())
}
