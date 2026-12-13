//! Translation of dev/src/opt/aggregate_boundaries.cpp.
use super::function_ir_h::*;
use super::ir_symbol_model_h::{AggregateElement, AggregateShape, IPK_FIELD, PPM_DIRECT};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::target_model_h::{Target, aggregate_integer_carriers, is_aarch64};
use crate::compat::{BadAlloc, vector};

fn word_object(t: Type) -> bool {
    t.is_object() && (storage_bytes(t) >= 1 && storage_bytes(t) <= 16) && t.align_log2() <= 3
}
fn word_boundary(target: Target, t: Type, classes: u8, shape: AggregateShape) -> bool {
    if is_aarch64(target) {
        // A general-bank record occupies a full x register or stack word
        // on either Arm ABI, including records with subword alignment.
        let general = matches!(
            shape.element,
            AggregateElement::Mixed | AggregateElement::Pointer
        ) || (shape.element.0 >= AggregateElement::I1.0
            && shape.element.0 <= AggregateElement::I128.0);
        return word_object(t) && storage_bytes(t) <= 8 && general;
    }
    word_object(t)
        && (classes == 0
            || classes
                == (OC_STATED.0
                    | EB_INTEGER.0
                    | if storage_bytes(t) > 8 {
                        EB_INTEGER.0 << 2
                    } else {
                        0
                    }))
}
#[inline]
fn word_type(t: Type) -> Type {
    Type::scalar(if storage_bytes(t) > 8 {
        TypeKind::I128
    } else {
        TypeKind::I64
    })
}
pub fn scalarize_aggregate_boundaries(program: &mut Program) -> Result<(), BadAlloc> {
    if !aggregate_integer_carriers(program.target) && !is_aarch64(program.target) {
        return Ok(());
    }
    let mut old_signatures = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(
        &mut old_signatures,
        &program.signatures
    ));
    let mut old_parameters = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(
        &mut old_parameters,
        &program.parameters
    ));
    let mut changed = false;
    for sig in &mut program.signatures {
        if word_boundary(
            program.target,
            sig.result,
            sig.boundary.result_classes,
            sig.boundary.result_shape,
        ) {
            sig.result = word_type(sig.result);
            sig.boundary.result_shape = AggregateShape::default();
            sig.boundary.result_classes = if sig.result.kind() == TypeKind::I128 {
                OC_STATED.0 | EB_INTEGER.0 | (EB_INTEGER.0 << 2)
            } else {
                0
            };
            changed = true;
        }
        for p in 0..sig.parameter_count {
            let param = &mut program.parameters[sig.first_parameter.wrapping_add(p) as usize];
            if param.metadata.pass == PPM_DIRECT
                && word_boundary(
                    program.target,
                    param.r#type,
                    param.metadata.classes,
                    param.metadata.shape,
                )
            {
                param.r#type = word_type(param.r#type);
                param.metadata.shape = AggregateShape::default();
                param.metadata.classes = if param.r#type.kind() == TypeKind::I128 {
                    OC_STATED.0 | EB_INTEGER.0 | (EB_INTEGER.0 << 2)
                } else {
                    0
                };
                changed = true;
            }
        }
    }
    if !changed {
        return Ok(());
    }
    // Only owners' raw identities survive body/vector mutations: all
    // instructions and signature metadata crossing emits are Copy snapshots or
    // borrows of the program, whose tables are fixed after the loop above.
    for si in 0..program.order.len() {
        let symbol = program.order[si];
        let sym = program.symbols[symbol as usize];
        if sym.kind != SymbolKind::FunctionDefinition {
            continue;
        }
        let mut wide = false;
        let ran = crate::compat::cpp_try!(program.with_body_and_call_boundaries(
            sym.detail,
            |signature, body, view| -> Result<(), BadAlloc> {
                let sig = old_signatures[signature as usize];
                let temps = body.temps.len() as u32;
                let mut homes = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut homes, temps as usize, kNoId));
                for p in 0..body.parameter_count {
                    let at = sig.first_parameter.wrapping_add(p) as usize;
                    if old_parameters[at].r#type != view.parameters()[at].r#type {
                        crate::compat::cpp_try!(home_aggregate(body, &mut homes, &mut wide, p));
                    }
                }
                for bi in 0..body.layout.len() {
                    let block = body.layout[bi];
                    let mut i = body.blocks[block as usize].first;
                    while let Some(&inst) = InstructionWindow::new(body).link(i) {
                        if inst.op == Opcode::Call
                            && word_object(inst.r#type)
                            && let Some(target) = view.call_signature(&inst)
                            && (target.result.kind() == TypeKind::I64
                                || target.result.kind() == TypeKind::I128)
                        {
                            body.instructions[i as usize].r#type = target.result;
                            if inst.result != kNoId {
                                crate::compat::cpp_try!(home_aggregate(
                                    body,
                                    &mut homes,
                                    &mut wide,
                                    inst.result
                                ));
                            }
                        }
                        // Retyping only updates the instruction's type; the home
                        // demand edits slots and temps, so the copied link is current.
                        i = inst.next;
                    }
                }
                for bi in 0..body.layout.len() {
                    let block = body.layout[bi];
                    let mut prev = kNoId;
                    let mut i = body.blocks[block as usize].first;
                    while i != kNoId {
                        let mut inst = body.instructions[i as usize];
                        // Keep the working copy one stored record, as the source's
                        // block copy is: split per field, every instruction pays
                        // some fifty scalar moves in and out of the stack.
                        std::hint::black_box(&mut inst);
                        let next = inst.next;
                        let visit = |v: &mut Value| {
                            if v.is(ValueKind::Temp)
                                && let Some(&home) = homes.get(v.index as usize)
                                && home != kNoId
                            {
                                *v = Value::slot(home);
                            }
                            Ok::<(), BadAlloc>(())
                        };
                        let walked = for_each_operand_mut(&mut body.operands, &mut inst, visit);
                        crate::compat::cpp_try!(walked);
                        if inst.op == Opcode::Call {
                            if let Some((index, target)) = view.indexed_call_signature(&inst) {
                                let old = old_signatures[index];
                                let mut p = 0;
                                while p < inst.extra_count && p < old.parameter_count {
                                    if old_parameters[old.first_parameter.wrapping_add(p) as usize]
                                        .r#type
                                        != view.parameters()
                                            [target.first_parameter.wrapping_add(p) as usize]
                                            .r#type
                                    {
                                        let at = inst.extra_first.wrapping_add(p) as usize;
                                        let arg = body.operands[at];
                                        let loaded = crate::compat::cpp_try!(load_aggregate(
                                            body,
                                            &mut wide,
                                            block,
                                            &mut prev,
                                            arg,
                                            old_parameters
                                                [old.first_parameter.wrapping_add(p) as usize]
                                                .r#type,
                                            inst.location
                                        ));
                                        body.operands[at] = loaded;
                                    }
                                    p += 1;
                                }
                            }
                        } else if inst.op == Opcode::Return
                            && sig.result != view.signatures()[signature as usize].result
                        {
                            inst.r#type = word_type(sig.result);
                            wide = wide || inst.r#type.kind() == TypeKind::I128;
                            inst.ops[0] = crate::compat::cpp_try!(load_aggregate(
                                body,
                                &mut wide,
                                block,
                                &mut prev,
                                inst.ops[0],
                                sig.result,
                                inst.location
                            ));
                        } else if inst.op == Opcode::Store
                            && word_object(inst.r#type)
                            && inst.ops[0].is(ValueKind::Slot)
                        {
                            inst.op = Opcode::CopyObject;
                            inst.immediate = storage_bytes(inst.r#type) as i64;
                            inst.sub = inst.r#type.align_log2() as u8;
                            inst.r#type = Type::scalar(TypeKind::Void);
                        } else if inst.op == Opcode::Copy
                            && word_object(inst.r#type)
                            && inst.ops[0].is(ValueKind::Slot)
                        {
                            inst.op = Opcode::Load;
                        }
                        body.instructions[i as usize] = inst;
                        prev = i;
                        if homes
                            .get(inst.result as usize)
                            .is_some_and(|&home| home != kNoId)
                        {
                            crate::compat::cpp_try!(save_aggregate(
                                body,
                                &homes,
                                block,
                                &mut prev,
                                inst.result,
                                inst.location
                            ));
                        }
                        i = next;
                    }
                }
                if !body.layout.is_empty() {
                    let mut prev = kNoId;
                    for p in 0..body.parameter_count {
                        if homes[p as usize] != kNoId {
                            let entry = body.layout[0];
                            crate::compat::cpp_try!(save_aggregate(
                                body, &homes, entry, &mut prev, p, 0
                            ));
                        }
                    }
                }
                Ok(())
            },
        ));
        if !ran {
            continue;
        }
        if wide {
            crate::compat::cpp_try!(super::optimizer_cpp::expand_aggregate_wide_result(
                program, symbol
            ));
        }
    }
    Ok(())
}

fn load_aggregate(
    body: &mut FunctionBody,
    wide: &mut bool,
    block: BlockId,
    prev: &mut InstId,
    mut storage: Value,
    original: Type,
    location: u32,
) -> Result<Value, BadAlloc> {
    let r#type = word_type(original);
    *wide = *wide || r#type.kind() == TypeKind::I128;
    let value = move |body: &mut FunctionBody,
                      prev: &mut InstId,
                      mut inst: Instruction,
                      result: Type|
          -> Result<Value, BadAlloc> {
        inst.location = location;
        let id = crate::compat::cpp_try!(emit_aggregate(body, block, prev, inst));
        let t = crate::compat::cpp_try!(append_temp(body, result, id));
        body.instructions[id as usize].result = t;
        Ok(Value::temp(t))
    };
    let literal = move |body: &mut FunctionBody, bits: u64| -> Result<Value, BadAlloc> {
        let id = body.literals.len() as u32;
        crate::compat::cpp_try!(vector::push(
            &mut body.literals,
            Literal { low: bits, high: 0 }
        ));
        Ok(Value::make(ValueKind::Integer, id))
    };
    let size = storage_bytes(original);
    if storage.is(ValueKind::Temp) && body.temps[storage.index as usize].r#type.is_object() {
        let slot = body.slots.len() as u32;
        crate::compat::cpp_try!(vector::push(
            &mut body.slots,
            Slot {
                name: 0,
                kind: SlotKind::Aggregate,
                index: 0,
                reserved: 0,
                r#type: original
            }
        ));
        let mut copy = make_instruction(Opcode::CopyObject, Type::scalar(TypeKind::Void));
        copy.ops[0] = storage;
        copy.ops[1] = Value::slot(slot);
        copy.immediate = size as i64;
        copy.sub = original.align_log2() as u8;
        copy.location = location;
        crate::compat::cpp_try!(emit_aggregate(body, block, prev, copy));
        storage = Value::slot(slot);
    }
    if size == 8 || size == 16 {
        let mut ld = make_instruction(Opcode::Load, r#type);
        ld.ops[0] = storage;
        return value(body, prev, ld, r#type);
    }
    let mut address = storage;
    if address.is(ValueKind::Slot) {
        let mut addr = make_instruction(Opcode::Addr, body.pointer_type());
        addr.ops[0] = storage;
        address = crate::compat::cpp_try!(value(body, prev, addr, addr.r#type));
    }
    let mut result = Value::none();
    let mut offset = 0u64;
    while offset < size {
        let left = size.wrapping_sub(offset);
        let bytes = if left >= 8 {
            8
        } else if left >= 4 {
            4
        } else if left >= 2 {
            2
        } else {
            1
        };
        let field = Type::scalar(if bytes == 8 {
            TypeKind::I64
        } else if bytes == 4 {
            TypeKind::U32
        } else if bytes == 2 {
            TypeKind::U16
        } else {
            TypeKind::U8
        });
        let mut at = address;
        if offset != 0 {
            let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
            index.sub = IPK_FIELD.0;
            index.ops[0] = address;
            index.ops[1] = crate::compat::cpp_try!(literal(body, offset));
            let pointer = body.pointer_type();
            at = crate::compat::cpp_try!(value(body, prev, index, pointer));
        }
        let mut ld = make_instruction(Opcode::Load, field);
        ld.ops[0] = at;
        let mut part = crate::compat::cpp_try!(value(body, prev, ld, field));
        let mut extend = make_instruction(Opcode::Convert, r#type);
        extend.sub = ConvertOp::ZExt.0;
        extend.ops[0] = part;
        set_convert_source_type(&mut extend, field);
        part = crate::compat::cpp_try!(value(body, prev, extend, r#type));
        if offset != 0 {
            let mut shift = make_instruction(Opcode::Binary, r#type);
            shift.sub = BinaryOp::Shl.0;
            shift.ops[0] = part;
            shift.ops[1] = crate::compat::cpp_try!(literal(body, offset.wrapping_mul(8)));
            part = crate::compat::cpp_try!(value(body, prev, shift, r#type));
        }
        if result.kind == ValueKind::None {
            result = part;
        } else {
            let mut join = make_instruction(Opcode::Binary, r#type);
            join.sub = BinaryOp::Or.0;
            join.ops[0] = result;
            join.ops[1] = part;
            result = crate::compat::cpp_try!(value(body, prev, join, r#type));
        }
        offset = offset.wrapping_add(bytes);
    }
    Ok(result)
}

fn save_aggregate(
    body: &mut FunctionBody,
    homes: &[SlotId],
    block: BlockId,
    prev: &mut InstId,
    t: TempId,
    location: u32,
) -> Result<(), BadAlloc> {
    let mut st = make_instruction(Opcode::Store, body.temps[t as usize].r#type);
    st.ops[0] = Value::temp(t);
    st.ops[1] = Value::slot(homes[t as usize]);
    st.location = location;
    crate::compat::cpp_try!(emit_aggregate(body, block, prev, st));
    Ok(())
}

fn emit_aggregate(
    body: &mut FunctionBody,
    block: BlockId,
    prev: &mut InstId,
    inst: Instruction,
) -> Result<InstId, BadAlloc> {
    let added = append_instruction(&mut *body, inst);
    let added = crate::compat::cpp_try!(added);
    insert_after(body, block, *prev, added);
    *prev = added;
    Ok(added)
}

fn home_aggregate(
    body: &mut FunctionBody,
    homes: &mut [SlotId],
    wide: &mut bool,
    t: TempId,
) -> Result<(), BadAlloc> {
    homes[t as usize] = body.slots.len() as u32;
    let r#type = body.temps[t as usize].r#type;
    crate::compat::cpp_try!(vector::push(
        &mut body.slots,
        Slot {
            name: 0,
            kind: SlotKind::Aggregate,
            index: 0,
            reserved: 0,
            r#type: Type::object(
                if storage_bytes(r#type) > 8 { 16 } else { 8 },
                r#type.align_log2() as u32
            )
        }
    ));
    body.temps[t as usize].r#type = word_type(body.temps[t as usize].r#type);
    *wide = *wide || body.temps[t as usize].r#type.kind() == TypeKind::I128;
    Ok(())
}
