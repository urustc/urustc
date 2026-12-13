//! Translation of dev/src/lowir/startup_sections.cpp.
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::{Program, SymbolKind, is_function_kind};
use super::lowir_startup_sections_h::{StartupFunction, finalizer_section, initializer_section};
use super::lowir_types_h::{CAM_FIXED, GlobalInit};
use crate::compat::{
    byte_string::{ByteString, StringError},
    stable_sort, vector,
};
use std::ffi::CStr;
pub fn startup_functions(
    program: &Program,
    out: &mut Vec<StartupFunction>,
    error: &mut ByteString,
    mut finalizers: Option<&mut Vec<StartupFunction>>,
) -> Result<bool, StringError> {
    for &id in &program.order {
        let source = &program.symbols[id as usize];
        let mut priority = 0;
        if source.kind != SymbolKind::GlobalDefinition || source.metadata.section == 0 {
            continue;
        }
        let name = program.spelling_cstr(source.metadata.section);
        let init = initializer_section(name, &mut priority);
        if !init && (finalizers.is_none() || !finalizer_section(name, &mut priority)) {
            continue;
        }
        let functions = if init {
            &mut *out
        } else {
            finalizers
                .as_deref_mut()
                .expect("finalizer list selected above")
        };
        let invalid_table: &[u8] = if init {
            b"an initialization section requires a function-address table"
        } else {
            b"a finalization section requires a function-address table"
        };
        let mut add = |function: u32, addend: i64| -> Result<bool, StringError> {
            if function as usize >= program.symbols.len()
                || !is_function_kind(program.symbols[function as usize].kind)
                || addend != 0
            {
                error.assign(if init {
                    b"an initialization section requires function addresses without offsets"
                } else {
                    b"a finalization section requires function addresses without offsets"
                })?;
                return Ok(false);
            }
            let signature =
                program.functions[program.symbols[function as usize].detail as usize].signature;
            if signature == kNoId
                || !program.signatures[signature as usize].result.is_void()
                || program.signatures[signature as usize].parameter_count != 0
                || program.signatures[signature as usize].boundary.arity != CAM_FIXED
            {
                error.assign(if init {
                    b"an initialization function must have type void()"
                } else {
                    b"a finalization function must have type void()"
                })?;
                return Ok(false);
            }
            vector::push(
                functions,
                StartupFunction {
                    symbol: function,
                    priority,
                },
            )?;
            Ok(true)
        };
        let global = &program.globals[source.detail as usize];
        if global.typed && global.r#type.is_pointer() && global.init == GlobalInit::Address {
            if !add(global.address, global.addend)? {
                return Ok(false);
            }
        } else if !global.typed && global.init == GlobalInit::Data {
            for i in 0..global.item_count {
                let item = &program.data_items[global.first_item.wrapping_add(i) as usize];
                if !item.has_address() {
                    error.assign(invalid_table)?;
                    return Ok(false);
                }
                if !add(item.address, item.amount)? {
                    return Ok(false);
                }
            }
        } else {
            error.assign(invalid_table)?;
            return Ok(false);
        }
    }
    let by_priority = |a: &StartupFunction, b: &StartupFunction| a.priority < b.priority;
    stable_sort::stable_sort(out, by_priority);
    if let Some(finalizers) = finalizers {
        stable_sort::stable_sort(finalizers, by_priority);
    }
    Ok(true)
}
