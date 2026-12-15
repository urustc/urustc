use super::ir_symbol_model_h::{SBM_WEAK, SF_REPLACEABLE};
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_program_h::{FunctionBody, Program, SymbolKind, is_function_kind};
use super::lowir_types_h::{GlobalInit, ValueKind};
use crate::compat::BadAlloc;

pub fn canonicalize_object_aliases(program: &mut Program) -> Result<(), BadAlloc> {
    if program.aliases.is_empty() {
        return Ok(());
    }
    let mut targets = Vec::new();
    if super::lowir_program_cpp::object_alias_targets(program, &[], &mut targets)? != kNoId {
        return Ok(());
    }
    for &id in &program.order {
        if targets[id as usize] == kNoId {
            continue;
        }
        let alias = &program.symbols[id as usize].metadata;
        let target = &program.symbols[targets[id as usize] as usize].metadata;
        if alias.facts.binding == SBM_WEAK
            || target.facts.binding == SBM_WEAK
            || (alias.facts.flags | target.facts.flags) & SF_REPLACEABLE.0 != 0
            || (is_function_kind(program.symbols[id as usize].kind)
                && !program.same_entry_abi(id, targets[id as usize]))
        {
            targets[id as usize] = kNoId;
        }
    }
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        let defined = if symbol.kind == SymbolKind::FunctionDefinition {
            program.functions[symbol.detail as usize].body.get_mut()
        } else {
            None
        };
        if let Some(body) = defined {
            rewrite_body(body, &targets);
        } else if symbol.kind == SymbolKind::GlobalDefinition {
            let global = &mut program.globals[symbol.detail as usize];
            if global.init == GlobalInit::Address && targets[global.address as usize] != kNoId {
                global.address = targets[global.address as usize];
            }
            let mut i = 0;
            while global.init == GlobalInit::Data && i < global.item_count {
                let item = &mut program.data_items[global.first_item.wrapping_add(i) as usize];
                if item.has_address() && targets[item.address as usize] != kNoId {
                    item.address = targets[item.address as usize];
                }
                i += 1;
            }
        }
    }
    Ok(())
}

/// Each target is a replacement symbol or kNoId.
pub(super) fn rewrite_body(body: &mut FunctionBody, targets: &[u32]) {
    let replace = |value: &mut Value| {
        if value.kind == ValueKind::Symbol && targets[value.index as usize] != kNoId {
            value.index = targets[value.index as usize];
        }
    };
    for inst in &mut body.instructions {
        for value in &mut inst.ops {
            replace(value);
        }
    }
    for value in &mut body.operands {
        replace(value);
    }
}
