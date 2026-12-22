#[path = "library_copies/checked.rs"]
mod checked;
use super::function_ir_h::*;
use super::ir_symbol_model_h as ir_model;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, vector};
pub use checked::{JOIN_CHECKED_MOVES, has_snapshot_slot};

// The library's copy, declared the way the loop idioms declare theirs. kNoId
// when the program has given the name to something else.
fn copy_builtin(program: &mut Program, pointer: Type, slots: bool) -> Result<SymbolId, BadAlloc> {
    // A pointer can designate the same bytes as the slot. LowIR permits
    // that degenerate copy, and memmove preserves it without an alias test.
    let (name, object): (&[u8], &[u8]) = if slots {
        (b"__cppgm_builtin_memmove", b"cppgm_builtin_memmove")
    } else {
        (b"__cppgm_builtin_memcpy", b"cppgm_builtin_memcpy")
    };
    let known = program.names().find_bytes(name);
    let found = if known != 0 {
        program.find_symbol(known)
    } else {
        kNoId
    };
    if found != kNoId && program.symbols[found as usize].kind != SymbolKind::Unresolved {
        let symbol = &program.symbols[found as usize];
        return Ok(
            if is_function_kind(symbol.kind)
                && symbol.metadata.object != 0
                && program.names().find_bytes(object) == symbol.metadata.object
            {
                found
            } else {
                kNoId
            },
        );
    }
    let name = program.intern_name(name)?;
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
    let object = program.intern_name(object)?;
    program.symbols[symbol as usize].metadata.object = object;
    Ok(symbol)
}

fn addressable(body: &FunctionBody, value: Value, bytes: u64) -> bool {
    if value.is(ValueKind::Slot) {
        let ty = body.slots[value.index as usize].r#type;
        return ty.is_object() && storage_bytes(ty) >= bytes;
    }
    value.is(ValueKind::Temp) && body.temps[value.index as usize].r#type.is_pointer()
}

fn long_copy(body: &FunctionBody, inst: &Instruction, least: u64, below: u64) -> bool {
    let bytes = inst.immediate as u64;
    inst.op == Opcode::CopyObject
        && bytes >= least
        && bytes < below
        && inst.flags & IF_VOLATILE.0 == 0
        && addressable(body, inst.ops[0], bytes)
        && addressable(body, inst.ops[1], bytes)
}

// Calls take pointers, while copyobj also accepts slots directly. Delay
// materializing the address until the library symbol is known to be usable.
fn as_pointer(
    body: &mut FunctionBody,
    block: BlockId,
    prev: &mut InstId,
    value: Value,
    copy: &Instruction,
) -> Result<Value, BadAlloc> {
    if !value.is(ValueKind::Slot) {
        return Ok(value);
    }
    let pointer = body.pointer_type();
    let mut addr = make_instruction(Opcode::Addr, pointer);
    addr.ops[0] = value;
    addr.location = copy.location;
    let at = append_instruction(body, addr)?;
    let temp = append_temp(body, pointer, at)?;
    body.instructions[at as usize].result = temp;
    insert_after(body, block, *prev, at);
    *prev = at;
    Ok(Value::temp(temp))
}

/// Hand fixed, nonvolatile copies of the requested sizes between pointers
/// or object slots to the host library immediately before selection.
pub fn call_library_for_long_copies(
    program: &mut Program,
    body: &mut FunctionBody,
    least: u64,
    below: u64,
    no_builtin: bool,
) -> Result<bool, BadAlloc> {
    if body.pointer_bytes != 8 {
        return Ok(false);
    }
    let pointer = body.pointer_type();
    // Freestanding C can supply just the existing pointer-copy helper.
    // Treat memmove as unavailable there so slot copies stay inline.
    let mut callees = [None, no_builtin.then_some(kNoId)];
    let mut changed = false;
    for at in 0..body.layout.len() {
        let block = body.layout[at];
        let mut i = body.blocks[block as usize].first;
        let mut prev = kNoId;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            if long_copy(body, &inst, least, below) {
                let slots = inst.ops[0].is(ValueKind::Slot) || inst.ops[1].is(ValueKind::Slot);
                let cached = &mut callees[usize::from(slots)];
                let callee = match *cached {
                    Some(symbol) => symbol,
                    None => *cached.insert(copy_builtin(program, pointer, slots)?),
                };
                if callee == kNoId {
                    prev = i;
                    i = inst.next;
                    continue;
                }
                let bytes = integer_literal(inst.immediate);
                let arguments = [
                    as_pointer(body, block, &mut prev, inst.ops[1], &inst)?,
                    as_pointer(body, block, &mut prev, inst.ops[0], &inst)?,
                    integer_value(body, bytes)?,
                ];
                let mut call = make_instruction(Opcode::Call, pointer);
                call.ops[0] = Value::symbol(callee);
                call.extra_first = crate::compat::cpp_try!(append_operands(body, &arguments, 3));
                call.extra_count = 3;
                call.result = crate::compat::cpp_try!(append_temp(body, pointer, i));
                call.next = inst.next;
                call.location = inst.location;
                body.instructions[i as usize] = call;
                changed = true;
            }
            prev = i;
            i = inst.next;
        }
    }
    Ok(changed)
}
