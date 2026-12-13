//! Translation of dev/src/opt/virtual_calls.cpp.
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_h::OptimizerStats;
use crate::compat::{BadAlloc, sort, vector};

const K_SPECULATED_TARGET_CAP: u32 = 64;
const K_SPECULATED_CALLS: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy)]
struct TableStore {
    object: Value,
    table: SymbolId,
    offset: i64,
    block: BlockId,
    order: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Speculation {
    call: InstId,
    block: BlockId,
    order: u32,
    target: SymbolId,
}

struct VirtualCalls<'a> {
    program: &'a mut Program,
    detail: usize,
    cfg: Cfg,
    stores: Vec<TableStore>,
}

impl<'a> VirtualCalls<'a> {
    fn new(program: &'a mut Program, detail: usize) -> Self {
        Self {
            program,
            detail,
            cfg: Cfg::default(),
            stores: Vec::new(),
        }
    }

    fn producer(body: &FunctionBody, v: Value) -> Option<&Instruction> {
        if v.is(ValueKind::Temp) && body.temps[v.index as usize].def != kNoId {
            Some(&body.instructions[body.temps[v.index as usize].def as usize])
        } else {
            None
        }
    }

    fn address_of(body: &FunctionBody, v: Value, base: &mut Value, offset: &mut i64) {
        *base = v;
        *offset = 0;
        for _step in 0..8 {
            let Some(def) = Self::producer(body, *base) else {
                return;
            };
            if def.op == Opcode::Index && def.ops[1].is(ValueKind::Integer) {
                *offset = offset.wrapping_add(
                    (body.literals[def.ops[1].index as usize].low as i64)
                        .wrapping_mul(storage_bytes(def.r#type) as i64),
                );
            } else if !((def.op == Opcode::Copy && def.r#type.is_pointer())
                || (def.op == Opcode::Addr && def.ops[0].is(ValueKind::Symbol)))
            {
                return;
            }
            *base = def.ops[0];
        }
    }

    fn target_of(
        &self,
        body: &FunctionBody,
        call: &Instruction,
        block: BlockId,
        order: u32,
    ) -> Result<SymbolId, BadAlloc> {
        let Some(slot) = Self::producer(body, call.ops[0]) else {
            return Ok(kNoId);
        };
        if slot.op != Opcode::Load || slot.flags & IF_VOLATILE.0 != 0 || !slot.r#type.is_pointer() {
            return Ok(kNoId);
        }
        let mut table = Value::none();
        let mut at = 0;
        Self::address_of(body, slot.ops[0], &mut table, &mut at);
        let Some(vptr) = Self::producer(body, table) else {
            return Ok(kNoId);
        };
        if vptr.op != Opcode::Load
            || vptr.flags & IF_VOLATILE.0 != 0
            || !vptr.r#type.is_pointer()
            || call.extra_count == 0
            || body.operands[call.extra_first as usize] != vptr.ops[0]
        {
            return Ok(kNoId);
        }
        let mut best: Option<&TableStore> = None;
        for s in &self.stores {
            if s.object != vptr.ops[0]
                || !self.cfg.reachable(s.block)
                || !(if s.block == block {
                    s.order < order
                } else {
                    self.cfg.dominates(s.block, block)
                })
            {
                continue;
            }
            if best.is_none()
                || self.cfg.dom_in[s.block as usize] > self.cfg.dom_in[best.unwrap().block as usize]
                || (s.block == best.unwrap().block && s.order > best.unwrap().order)
            {
                best = Some(s);
            }
        }
        let mut target = kNoId;
        if best.is_none()
            || !read_readonly_address(
                self.program,
                best.unwrap().table,
                best.unwrap().offset.wrapping_add(at),
                None,
                &mut target,
                None,
            )?
        {
            return Ok(kNoId);
        }
        let symbol = &self.program.symbols[target as usize];
        if symbol.kind != SymbolKind::FunctionDefinition
            || symbol.metadata.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) != 0
        {
            return Ok(kNoId);
        }
        let function = &self.program.functions[symbol.detail as usize];
        let sig = &self.program.signatures[function.signature as usize];
        // A target may be this function. The read walks share the program and body.
        let Some(target_body) = function.body.get() else {
            return Ok(kNoId);
        };
        if sig.parameter_count != call.extra_count
            || sig.result != call.r#type
            || instruction_count(target_body) > K_SPECULATED_TARGET_CAP as u64
        {
            return Ok(kNoId);
        }
        Ok(target)
    }

    fn speculate(
        body: &mut FunctionBody,
        block: BlockId,
        before: InstId,
        id: InstId,
        target: SymbolId,
    ) -> Result<(), BadAlloc> {
        let call = body.instructions[id as usize];
        let rest = crate::compat::cpp_try!(append_block(body, BlockKind::Split));
        let direct = crate::compat::cpp_try!(append_block(body, BlockKind::Split));
        let indirect = crate::compat::cpp_try!(append_block(body, BlockKind::Split));
        let last = body.blocks[block as usize].last;
        body.blocks[rest as usize].first = call.next;
        body.blocks[rest as usize].last = last;
        rename_phi_successors(body, last, block, rest);
        body.blocks[block as usize].last = before;
        if before == kNoId {
            body.blocks[block as usize].first = kNoId;
        } else {
            body.instructions[before as usize].next = kNoId;
        }

        let emit = move |body: &mut FunctionBody,
                         b: BlockId,
                         after: &mut InstId,
                         made: InstId,
                         result: Type|
              -> Result<Value, BadAlloc> {
            body.instructions[made as usize].location = call.location;
            let temp = if result.kind() == TypeKind::Void {
                kNoId
            } else {
                crate::compat::cpp_try!(append_temp(&mut *body, result, made))
            };
            body.instructions[made as usize].result = temp;
            insert_after(body, b, *after, made);
            *after = made;
            Ok(Value::temp(temp))
        };
        let jump = move |body: &mut FunctionBody,
                         b: BlockId,
                         after: &mut InstId|
              -> Result<(), BadAlloc> {
            let mut back = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            back.ops[0] = Value::block(rest);
            let made = crate::compat::cpp_try!(append_instruction(body, back));
            crate::compat::cpp_try!(emit(body, b, after, made, back.r#type));
            Ok(())
        };
        let mut at = before;
        let mut same = make_instruction(Opcode::Compare, body.pointer_type());
        same.sub = ComparePredicate::Eq.0;
        same.ops[0] = call.ops[0];
        same.ops[1] = Value::symbol(target);
        let made = crate::compat::cpp_try!(append_instruction(body, same));
        let known = crate::compat::cpp_try!(emit(
            body,
            block,
            &mut at,
            made,
            Type::scalar(TypeKind::I64),
        ));
        let mut branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        branch.ops[0] = known;
        branch.ops[1] = Value::block(direct);
        branch.ops[2] = Value::block(indirect);
        let made = crate::compat::cpp_try!(append_instruction(body, branch));
        crate::compat::cpp_try!(emit(body, block, &mut at, made, branch.r#type));
        let mut copy = call;
        copy.ops[0] = Value::symbol(target);
        copy.next = kNoId;
        let mut arguments = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(
            &mut arguments,
            &body.operands[call.extra_first as usize
                ..call.extra_first.wrapping_add(call.extra_count) as usize],
        ));
        let called = append_operands(body, &arguments, call.extra_count);
        copy.extra_first = crate::compat::cpp_try!(called);
        let mut tail = kNoId;
        let made =
            crate::compat::cpp_try!(append_copy(body, ArgumentFactsSource::SameBody, id, &copy));
        let fast = crate::compat::cpp_try!(emit(body, direct, &mut tail, made, call.r#type));
        crate::compat::cpp_try!(jump(body, direct, &mut tail));
        let result = call.result;
        body.instructions[id as usize].next = kNoId;
        tail = kNoId;
        insert_after(body, indirect, tail, id);
        tail = id;
        let mut slow = Value::none();
        if result != kNoId {
            slow = Value::temp(crate::compat::cpp_try!(append_temp(body, call.r#type, id,)));
            body.instructions[id as usize].result = slow.index;
        }
        crate::compat::cpp_try!(jump(body, indirect, &mut tail));
        if result != kNoId {
            let pairs = [Value::block(direct), fast, Value::block(indirect), slow];
            let mut phi = make_instruction(Opcode::Phi, call.r#type);
            let called = append_operands(body, &pairs, 4);
            phi.extra_first = crate::compat::cpp_try!(called);
            phi.extra_count = 4;
            phi.result = result;
            phi.location = call.location;
            let merge = crate::compat::cpp_try!(append_instruction(body, phi));
            body.temps[result as usize].def = merge;
            insert_after(body, rest, kNoId, merge);
        }
        let mut layout = Vec::new();
        crate::compat::cpp_try!(
            layout
                .try_reserve_exact(body.layout.len().wrapping_add(3))
                .map_err(|_| BadAlloc)
        );
        for &b in &body.layout {
            crate::compat::cpp_try!(vector::push(&mut layout, b));
            if b == block {
                crate::compat::cpp_try!(vector::push(&mut layout, direct));
                crate::compat::cpp_try!(vector::push(&mut layout, rest));
            }
        }
        crate::compat::cpp_try!(vector::push(&mut layout, indirect));
        std::mem::swap(&mut body.layout, &mut layout);
        Ok(())
    }

    fn run(&mut self) -> Result<u32, BadAlloc> {
        let mut found = Vec::new();
        let mut calls = false;
        let mut order = 0u32;
        // The read walks mutate only separate scratch; split requests hold
        // ids, not borrowed instructions.
        let body = self.program.functions[self.detail]
            .body
            .get()
            .expect("virtual call body");
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                calls = calls || (inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Temp));
                if inst.op == Opcode::Store
                    && inst.flags & IF_VOLATILE.0 == 0
                    && inst.r#type.is_pointer()
                    && inst.ops[1].is(ValueKind::Temp)
                {
                    let mut table = Value::none();
                    let mut offset = 0;
                    Self::address_of(body, inst.ops[0], &mut table, &mut offset);
                    if table.is(ValueKind::Symbol)
                        && self.program.symbols[table.index as usize].kind
                            == SymbolKind::GlobalDefinition
                        && constant_contents(self.program, table.index, None)
                    {
                        crate::compat::cpp_try!(vector::push(
                            &mut self.stores,
                            TableStore {
                                object: inst.ops[1],
                                table: table.index,
                                offset,
                                block: b,
                                order,
                            },
                        ));
                    }
                }
                i = body.instructions[i as usize].next;
                order = order.wrapping_add(1);
            }
        }
        if self.stores.is_empty() || !calls {
            return Ok(0);
        }
        crate::compat::cpp_try!(build_cfg(self.program, body, &mut self.cfg));
        order = 0;
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId && found.len() < K_SPECULATED_CALLS as usize {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Call
                    && inst.ops[0].is(ValueKind::Temp)
                    && self.cfg.reachable(b)
                {
                    let target = self.target_of(body, inst, b, order)?;
                    if target != kNoId {
                        crate::compat::cpp_try!(vector::push(
                            &mut found,
                            Speculation {
                                call: i,
                                block: b,
                                order,
                                target,
                            },
                        ));
                    }
                }
                i = body.instructions[i as usize].next;
                order = order.wrapping_add(1);
            }
        }
        sort::sort(&mut found, |a, b| {
            if a.block != b.block {
                a.block < b.block
            } else {
                a.order > b.order
            }
        });
        if !found.is_empty() {
            let body = self.program.functions[self.detail]
                .body
                .get_mut()
                .expect("virtual call body");
            for s in &found {
                let before = previous_in_block(body, s.block, s.call);
                crate::compat::cpp_try!(Self::speculate(body, s.block, before, s.call, s.target));
            }
        }
        Ok(found.len() as u32)
    }
}

impl Drop for VirtualCalls<'_> {
    fn drop(&mut self) {
        // C++ members are destroyed in reverse declaration order.
        drop(std::mem::take(&mut self.stores));
        drop(std::mem::take(&mut self.cfg));
    }
}

pub fn speculate_virtual_calls(
    program: &mut Program,
    stats: &mut OptimizerStats,
) -> Result<bool, BadAlloc> {
    let mut total = 0u32;
    for s in 0..program.symbols.len() {
        let symbol = &program.symbols[s];
        if symbol.kind != SymbolKind::FunctionDefinition
            || program.functions[symbol.detail as usize].body.is_null()
        {
            continue;
        }
        let detail = symbol.detail as usize;
        let mut pass = VirtualCalls::new(program, detail);
        total = total.wrapping_add(crate::compat::cpp_try!(pass.run()));
    }
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.calls_speculated = stats.calls_speculated.wrapping_add(u64::from(total));
    }
    #[cfg(feature = "telemetry-off")]
    stats.calls_speculated.add_value(u64::from(total));
    Ok(total != 0)
}
