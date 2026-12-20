use super::function_ir_h::*;
use super::ir_symbol_model_h as ir_model;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, vector};

// The library's copy, declared the way the loop idioms declare theirs. kNoId
// when the program has given the name to something else.
fn copy_builtin(program: &mut Program, pointer: Type) -> Result<SymbolId, BadAlloc> {
    let known = program.names().find_bytes(b"__cppgm_builtin_memcpy");
    let found = if known != 0 {
        program.find_symbol(known)
    } else {
        kNoId
    };
    if found != kNoId && program.symbols[found as usize].kind != SymbolKind::Unresolved {
        return Ok(if program.builtin_memcpy(found) {
            found
        } else {
            kNoId
        });
    }
    let name = crate::compat::cpp_try!(program.intern_name(b"__cppgm_builtin_memcpy"));
    let symbol = crate::compat::cpp_try!(program.symbol_for(name));
    let mut sig = Signature {
        first_parameter: program.parameters.len() as u32,
        parameter_count: 3,
        result: pointer,
        boundary: Default::default(),
    };
    sig.boundary.unwind = ir_model::CUM_NO;
    for r#type in [pointer, pointer, Type::scalar(TypeKind::I64)] {
        let mut parameter = Parameter {
            metadata: Default::default(),
            name: 0,
            r#type,
        };
        parameter.metadata.pass = ir_model::PPM_DIRECT;
        parameter.metadata.object_bytes = 0;
        crate::compat::cpp_try!(vector::push(&mut program.parameters, parameter));
    }
    let signature = crate::compat::cpp_try!(program.add_signature(&sig));
    crate::compat::cpp_try!(program.declare_function(
        symbol,
        SymbolKind::FunctionDeclaration,
        signature,
    ));
    program.symbols[symbol as usize].metadata.facts.binding = ir_model::SBM_STRONG;
    let object = crate::compat::cpp_try!(program.intern_name(b"cppgm_builtin_memcpy"));
    program.symbols[symbol as usize].metadata.object = object;
    Ok(symbol)
}

fn pointer_temp(body: &FunctionBody, value: Value) -> bool {
    value.kind == ValueKind::Temp && body.temps[value.index as usize].r#type.is_pointer()
}

fn long_copy(body: &FunctionBody, inst: &Instruction, least: u64, below: u64) -> bool {
    inst.op == Opcode::CopyObject
        && inst.immediate as u64 >= least
        && (inst.immediate as u64) < below
        && inst.flags & IF_VOLATILE.0 == 0
        && pointer_temp(body, inst.ops[0])
        && pointer_temp(body, inst.ops[1])
}

/// Every fixed copy of `least..below` bytes between two pointers becomes a
/// call of the library's copy. A backend asks for this, just before it
/// selects a body, where its own code for such a copy is a loop and the
/// library is there to be called. Nothing is declared for a body without one.
pub fn call_library_for_long_copies(
    program: &mut Program,
    body: &mut FunctionBody,
    least: u64,
    below: u64,
) -> Result<bool, BadAlloc> {
    if body.pointer_bytes != 8 {
        return Ok(false);
    }
    let pointer = body.pointer_type();
    let mut callee = kNoId;
    for at in 0..body.layout.len() {
        let mut i = body.blocks[body.layout[at] as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            if long_copy(body, &inst, least, below) {
                if callee == kNoId {
                    callee = crate::compat::cpp_try!(copy_builtin(program, pointer));
                    if callee == kNoId {
                        return Ok(false);
                    }
                }
                let bytes = integer_literal(inst.immediate);
                let arguments = [
                    inst.ops[1],
                    inst.ops[0],
                    crate::compat::cpp_try!(integer_value(body, bytes)),
                ];
                let mut call = make_instruction(Opcode::Call, pointer);
                call.ops[0] = Value::symbol(callee);
                call.extra_first = crate::compat::cpp_try!(append_operands(body, &arguments, 3));
                call.extra_count = 3;
                call.result = crate::compat::cpp_try!(append_temp(body, pointer, i));
                call.next = inst.next;
                call.location = inst.location;
                body.instructions[i as usize] = call;
            }
            i = inst.next;
        }
    }
    Ok(callee != kNoId)
}
