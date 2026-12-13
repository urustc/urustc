//! Translation of dev/src/lowir/assembly_globals.cpp.
use super::asm_model_h as model;
use super::lowir_program_h::Program;
use super::lowir_types_h::ValueKind;
use std::ffi::CStr;

pub fn validate_assembly_globals(program: &Program, error: &mut Option<&'static CStr>) -> bool {
    if program.assembly.is_null() {
        return true;
    }
    let fail = |error: &mut Option<&'static CStr>, message| {
        *error = Some(message);
        false
    };
    let module = program.assembly.get().unwrap();
    for item in &module.globals {
        if item.definition as usize >= module.templates.len() {
            return fail(error, c"invalid module assembly template");
        }
        let definition = &module.templates[item.definition as usize].base_;
        if item.arguments.len() != definition.argument_count as usize {
            return fail(error, c"invalid module assembly argument count");
        }
        for i in 0..definition.operand_count {
            let operand = &module.operands[definition.first_operand.wrapping_add(i) as usize];
            if operand.base_.flags != model::AO_READ
                || operand.base_.input_storage
                || operand.base_.output != model::kNoId
            {
                return fail(error, c"module assembly requires constant or symbol inputs");
            }
            for j in 0..operand.base_.alternative_count as u32 {
                if module.alternatives[operand.base_.first_alternative.wrapping_add(j) as usize]
                    .locations
                    & !(model::AL_IMMEDIATE | model::AL_SYMBOL)
                    != 0
                {
                    return fail(
                        error,
                        c"module assembly cannot require runtime register setup",
                    );
                }
            }
            let value = item.arguments[operand.base_.input as usize];
            if value.kind == ValueKind::Symbol {
                if value.index as usize >= program.symbols.len() || !operand.r#type.is_pointer() {
                    return fail(error, c"invalid module assembly symbol argument");
                }
            } else if !value.is_literal()
                || value.index as usize >= item.literals.len()
                || (value.kind == ValueKind::Integer && !operand.r#type.is_integer())
                || (value.kind == ValueKind::Float && value.float_kind != operand.r#type.kind())
            {
                return fail(error, c"invalid module assembly literal argument");
            }
        }
    }
    true
}
