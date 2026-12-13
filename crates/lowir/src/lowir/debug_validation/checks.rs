//! Translation of dev/src/lowir/debug_validation.cpp.
use super::lowir_debug_info_h::{DebugInfo, DebugKind};
use super::lowir_debug_validation_h::DebugDiagnostic;
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_program_h::{Program, SymbolKind};
use crate::compat::{BadAlloc, vector};
use std::ffi::CStr;
fn report(
    diagnostic: &mut DebugDiagnostic,
    message: &'static CStr,
    r#type: u32,
    function: SymbolId,
) -> bool {
    diagnostic.message = Some(message);
    diagnostic.r#type = r#type;
    diagnostic.function = function;
    false
}
fn check_scopes(program: &Program, diagnostic: &mut DebugDiagnostic) -> bool {
    {
        let debug = program.debug.get().unwrap();
        let valid = |scope: u32| (scope as usize) < debug.scopes.len();
        for id in 0..program.symbols.len() as u32 {
            let symbol = &program.symbols[id as usize];
            if symbol.kind != SymbolKind::FunctionDefinition {
                continue;
            }
            let function = &program.functions[symbol.detail as usize];
            if !valid(function.location.scope) {
                return report(diagnostic, c"undefined debug scope", 0, id);
            }
            if let Some(body) = function.body.get() {
                for location in &body.locations {
                    if !valid(location.scope) {
                        return report(diagnostic, c"undefined debug scope", 0, id);
                    }
                }
            }
            if id as usize >= debug.functions.len() {
                continue;
            }
            for local in &debug.functions[id as usize].locals {
                if !valid(local.scope)
                    || !valid(local.declaration.scope)
                    || (local.scope != 0 && debug.scopes[local.scope as usize].owner != symbol.name)
                {
                    return report(diagnostic, c"undefined or foreign debug local scope", 0, id);
                }
            }
        }
        true
    }
}
fn check_types(debug: &DebugInfo, diagnostic: &mut DebugDiagnostic) -> Result<bool, BadAlloc> {
    let mut visited = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut visited, debug.types.len(), 0u8));
    visited[0] = 2;
    for id in 1..debug.types.len() as u32 {
        let r#type = &debug.types[id as usize];
        if r#type.parent as usize >= debug.types.len()
            || r#type.r#type as usize >= debug.types.len()
        {
            return Ok(report(
                diagnostic,
                c"undefined debug parent or type",
                id,
                kNoId,
            ));
        }
        if r#type.parent != 0 {
            let parent = debug.types[r#type.parent as usize].kind;
            if parent != DebugKind::Structure
                && parent != DebugKind::Union
                && parent != DebugKind::Enumeration
                && parent != DebugKind::Namespace
                && parent != DebugKind::Subroutine
                && parent != DebugKind::Method
            {
                return Ok(report(
                    diagnostic,
                    c"debug parent cannot contain children",
                    id,
                    kNoId,
                ));
            }
        }
        let mut at = id;
        while visited[at as usize] == 0 {
            visited[at as usize] = 1;
            at = debug.types[at as usize].parent;
            if at as usize >= debug.types.len() {
                return Ok(report(diagnostic, c"undefined debug parent", id, kNoId));
            }
        }
        if visited[at as usize] == 1 {
            return Ok(report(diagnostic, c"cyclic debug parents", id, kNoId));
        }
        at = id;
        while visited[at as usize] == 1 {
            visited[at as usize] = 2;
            at = debug.types[at as usize].parent;
        }
    }
    Ok(true)
}
fn check_locals(program: &Program, diagnostic: &mut DebugDiagnostic) -> bool {
    {
        let debug = program.debug.get().unwrap();
        for id in 0..debug.functions.len() as u32 {
            if debug.functions[id as usize].locals.is_empty() {
                continue;
            }
            if id as usize >= program.symbols.len()
                || program.symbols[id as usize].kind != SymbolKind::FunctionDefinition
            {
                return report(
                    diagnostic,
                    c"debug locals require a defined function",
                    0,
                    id,
                );
            }
            let function = &program.functions[program.symbols[id as usize].detail as usize];
            let Some(body) = function.body.get() else {
                return report(
                    diagnostic,
                    c"debug locals require an available function body",
                    0,
                    id,
                );
            };
            for local in &debug.functions[id as usize].locals {
                if local.slot as usize >= body.slots.len()
                    || local.r#type as usize >= debug.types.len()
                {
                    return report(diagnostic, c"undefined debug local slot or type", 0, id);
                }
            }
        }
        true
    }
}
/// The program has a debug owner. Its scopes and functions are linked while
/// find_symbol reads the program: the owner, a separate allocation, is held
/// out of the program for that time and put back before returning.
pub fn link_debug_scopes(program: &mut Program) -> Result<(), BadAlloc> {
    let mut owner = std::mem::take(&mut program.debug);
    let result = (|| -> Result<(), BadAlloc> {
        let debug = owner.get_mut().expect("debug owner");
        for function in &mut debug.functions {
            function.first_scope = 0;
            function.last_scope = 0;
        }
        for id in 1..debug.scopes.len() as u32 {
            debug.scopes[id as usize].next = 0;
            let symbol = program.find_symbol(debug.scopes[id as usize].owner);
            if symbol == kNoId
                || program.symbols[symbol as usize].kind != SymbolKind::FunctionDefinition
            {
                continue;
            }
            if symbol as usize >= debug.functions.len() {
                crate::compat::cpp_try!(vector::resize_default(
                    &mut debug.functions,
                    symbol.wrapping_add(1) as usize
                ));
            }
            let function = &mut debug.functions[symbol as usize];
            if function.last_scope != 0 {
                debug.scopes[function.last_scope as usize].next = id;
            } else {
                function.first_scope = id;
            }
            function.last_scope = id;
        }
        Ok(())
    })();
    program.debug = owner;
    result
}
pub fn validate_debug_info(
    program: &Program,
    diagnostic: &mut DebugDiagnostic,
) -> Result<bool, BadAlloc> {
    assert!(!program.debug.is_null(), "debug info must be present");
    if !check_scopes(program, diagnostic) {
        return Ok(false);
    }
    if !crate::compat::cpp_try!(check_types(program.debug.get().unwrap(), diagnostic)) {
        return Ok(false);
    }
    Ok(check_locals(program, diagnostic))
}
