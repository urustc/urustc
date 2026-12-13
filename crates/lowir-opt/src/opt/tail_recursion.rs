//! Translation of dev/src/opt/tail_recursion.cpp.
use super::function_ir_h::*;
use super::ir_symbol_model_h::{CAM_VARIADIC, SF_REPLACEABLE};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

#[repr(C)]
#[derive(Clone, Copy)]
struct Site {
    block: BlockId,
    call: InstId,
    before_call: InstId,
    merge: BlockId,
    add: InstId,
    addend: Value,
}

struct TailRecursion<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    sites: Vec<Site>,
}
impl<'a, 'ctx> TailRecursion<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            sites: Vec::new(),
        }
    }

    fn frame_private(&self) -> Result<bool, BadAlloc> {
        {
            let body = &*self.c.body;
            if body.slots.is_empty() {
                return Ok(true);
            }
            let mut derived = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut derived, body.temps.len(), 0u8));
            for _walk in 0..2 {
                for &b in &body.layout {
                    let mut i = body.blocks[b as usize].first;
                    while i != kNoId {
                        let inst = &body.instructions[i as usize];
                        if inst.op == Opcode::Addr {
                            derived[inst.result as usize] = 1;
                            i = inst.next;
                            continue;
                        }
                        if inst.op == Opcode::Index
                            && inst.ops[0].is(ValueKind::Temp)
                            && derived[inst.ops[0].index as usize] != 0
                        {
                            derived[inst.result as usize] = 1;
                            i = inst.next;
                            continue;
                        }
                        let mut position = 0u32;
                        let mut leaves = false;
                        crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                            let at = position;
                            position = position.wrapping_add(1);
                            let address = (inst.op == Opcode::Load && at == 0)
                                || (inst.op == Opcode::Store && at == 1);
                            leaves = leaves
                                || (v.is(ValueKind::Temp)
                                    && derived[v.index as usize] != 0
                                    && !address);
                            Ok::<_, BadAlloc>(())
                        }));
                        if leaves {
                            return Ok(false);
                        }
                        i = inst.next;
                    }
                }
            }
            Ok(true)
        }
    }

    fn self_call(&self, block: BlockId, site: &mut Site, returned: &mut Value) -> bool {
        {
            let body = &*self.c.body;
            let last = body.blocks[block as usize].last;
            if last == kNoId {
                return false;
            }
            let term = &body.instructions[last as usize];
            site.merge = kNoId;
            if term.op == Opcode::Return {
                *returned = term.ops[0];
            } else if term.op == Opcode::Jump {
                let merge = term.ops[0].index;
                let first = body.blocks[merge as usize].first;
                let end = body.blocks[merge as usize].last;
                if first == kNoId || body.instructions[end as usize].op != Opcode::Return {
                    return false;
                }
                let head = &body.instructions[first as usize];
                if first == end {
                    *returned = head.ops[0];
                } else if head.op == Opcode::Phi
                    && head.next == end
                    && body.instructions[end as usize].ops[0] == Value::temp(head.result)
                {
                    *returned = phi_incoming(body, head, block);
                } else {
                    return false;
                }
                site.merge = merge;
            } else {
                return false;
            }
            site.block = block;
            site.call = previous_in_block(body, block, last);
            site.add = kNoId;
            site.addend = Value::none();
            if site.call == kNoId {
                return false;
            }
            let add = &body.instructions[site.call as usize];
            if add.op == Opcode::Binary
                && add.sub == BinaryOp::Add.0
                && add.r#type.is_integer()
                && add.r#type.kind() != TypeKind::I1
                && *returned == Value::temp(add.result)
            {
                let at = previous_in_block(body, block, site.call);
                if at == kNoId
                    || body.instructions[at as usize].op != Opcode::Call
                    || body.instructions[at as usize].r#type.is_void()
                {
                    return false;
                }
                let result = Value::temp(body.instructions[at as usize].result);
                if add.ops[0] == result && !(add.ops[1] == result) {
                    site.addend = add.ops[1];
                } else if add.ops[1] == result && !(add.ops[0] == result) {
                    site.addend = add.ops[0];
                } else {
                    return false;
                }
                site.add = site.call;
                site.call = at;
                *returned = result;
            }
            let call = &body.instructions[site.call as usize];
            if call.op != Opcode::Call
                || !call.ops[0].is(ValueKind::Symbol)
                || call.ops[0].index != self.c.symbol
                || call.extra_count != body.parameter_count
            {
                return false;
            }
            if call.r#type.is_void() {
                return true;
            }
            *returned == Value::temp(call.result)
        }
    }

    fn find_sites(&mut self) -> Result<(), BadAlloc> {
        let body_ref = &*self.c.body;
        self.sites.clear();
        for &b in &body_ref.layout {
            // C++ leaves Site uninitialized, but self_call initializes every
            // consumed field before a successful return; before_call follows.
            let mut site = Site {
                block: kNoId,
                call: kNoId,
                before_call: kNoId,
                merge: kNoId,
                add: kNoId,
                addend: Value::none(),
            };
            let mut returned = Value::none();
            if self.self_call(b, &mut site, &mut returned) {
                site.before_call = previous_in_block(body_ref, b, site.call);
                crate::compat::cpp_try!(vector::push(&mut self.sites, site));
            }
        }
        Ok(())
    }

    fn rewrite(&mut self, header: BlockId) -> Result<(), BadAlloc> {
        {
            let body = &mut *self.c.body;
            let count = body.parameter_count;
            let mut changes = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut changes, count as usize, 0u8));
            for site in &self.sites {
                for k in 0..count {
                    changes[k as usize] = (changes[k as usize] != 0
                        || !(body.operands[body.instructions[site.call as usize]
                            .extra_first
                            .wrapping_add(k) as usize]
                            == Value::temp(k))) as u8;
                }
            }
            let mut phis = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut phis, count as usize, 0u32));
            for k in 0..count {
                if changes[k as usize] != 0 {
                    let ty = body.temps[k as usize].r#type;
                    phis[k as usize] = crate::compat::cpp_try!(append_temp(body, ty, kNoId));
                    replace_all_uses(body, k, Value::temp(phis[k as usize]));
                }
            }
            for site in &mut self.sites {
                if site.addend.is(ValueKind::Temp)
                    && site.addend.index < count
                    && changes[site.addend.index as usize] != 0
                {
                    site.addend = Value::temp(phis[site.addend.index as usize]);
                }
            }
            let entry = crate::compat::cpp_try!(append_block(body, BlockKind::Plain));
            let mut enter = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            enter.ops[0] = Value::block(header);
            let id = crate::compat::cpp_try!(append_instruction(body, enter));
            insert_after(body, entry, kNoId, id);
            crate::compat::cpp_try!(vector::reserve_one(&mut body.layout));
            body.layout.insert(0, entry);
            let mut pairs = Vec::new();
            for k in 0..count {
                if changes[k as usize] == 0 {
                    continue;
                }
                pairs.clear();
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(entry)));
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::temp(k)));
                for site in &self.sites {
                    crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(site.block),));
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        body.operands[body.instructions[site.call as usize]
                            .extra_first
                            .wrapping_add(k) as usize],
                    ));
                }
                let mut phi = make_instruction(Opcode::Phi, body.temps[k as usize].r#type);
                let called = append_operands(body, &pairs, pairs.len() as u32);
                phi.extra_first = crate::compat::cpp_try!(called);
                phi.extra_count = pairs.len() as u32;
                phi.result = phis[k as usize];
                let id = crate::compat::cpp_try!(append_instruction(body, phi));
                body.temps[phis[k as usize] as usize].def = id;
                insert_after(body, header, kNoId, id);
            }
            let mut accumulates = false;
            for site in &self.sites {
                accumulates = accumulates || site.add != kNoId;
            }
            let mut sum = kNoId;
            let mut sums = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut sums, self.sites.len(), Value::none(),));
            // Pass the same captured body explicitly to end each Rust mutable
            // reborrow before the surrounding list/operand edits.
            let add = |body: &mut FunctionBody,
                       left: Value,
                       right: Value,
                       ty: Type|
             -> Result<InstId, BadAlloc> {
                let mut inst = make_instruction(Opcode::Binary, ty);
                inst.sub = BinaryOp::Add.0;
                inst.ops[0] = left;
                inst.ops[1] = right;
                inst.result = crate::compat::cpp_try!(append_temp(body, ty, kNoId));
                let id = crate::compat::cpp_try!(append_instruction(body, inst));
                let result = body.instructions[id as usize].result;
                body.temps[result as usize].def = id;
                Ok(id)
            };
            let mut ty = Type::scalar(TypeKind::Void);
            if accumulates {
                for site in &self.sites {
                    if site.add != kNoId {
                        ty = body.instructions[site.add as usize].r#type;
                    }
                }
                sum = crate::compat::cpp_try!(append_temp(body, ty, kNoId));
                for index in 0..body.layout.len() {
                    let b = body.layout[index];
                    let last = body.blocks[b as usize].last;
                    if last == kNoId || body.instructions[last as usize].op != Opcode::Return {
                        continue;
                    }
                    let mut site_block = false;
                    for site in &self.sites {
                        site_block = site_block || (site.block == b && site.merge == kNoId);
                    }
                    if site_block {
                        continue;
                    }
                    let returned = body.instructions[last as usize].ops[0];
                    let id = crate::compat::cpp_try!(add(body, Value::temp(sum), returned, ty));
                    let prev = previous_in_block(body, b, last);
                    insert_after(body, b, prev, id);
                    body.instructions[last as usize].ops[0] =
                        Value::temp(body.instructions[id as usize].result);
                }
            }
            for (k, sum_entry) in sums[..self.sites.len()].iter_mut().enumerate() {
                let site = self.sites[k];
                if site.merge != kNoId {
                    remove_phi_incoming(body, site.merge, site.block);
                }
                if site.add != kNoId {
                    let last = body.blocks[site.block as usize].last;
                    unlink_after(body, site.block, site.add, last);
                    unlink_after(body, site.block, site.call, site.add);
                } else {
                    let last = body.blocks[site.block as usize].last;
                    unlink_after(body, site.block, site.call, last);
                }
                unlink_after(body, site.block, site.before_call, site.call);
                let mut after = site.before_call;
                *sum_entry = Value::temp(sum);
                if site.add != kNoId {
                    let id = crate::compat::cpp_try!(add(body, Value::temp(sum), site.addend, ty,));
                    insert_after(body, site.block, after, id);
                    after = id;
                    *sum_entry = Value::temp(body.instructions[id as usize].result);
                }
                let id = crate::compat::cpp_try!(append_instruction(body, enter));
                insert_after(body, site.block, after, id);
                #[cfg(not(feature = "telemetry-off"))]
                {
                    (*self.c.stats).tail_calls_removed =
                        (*self.c.stats).tail_calls_removed.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.c.stats.tail_calls_removed.pre_increment();
                }
            }
            if !accumulates {
                return Ok(());
            }
            pairs.clear();
            crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(entry)));
            let zero = crate::compat::cpp_try!(integer_value(body, Literal { low: 0, high: 0 }));
            crate::compat::cpp_try!(vector::push(&mut pairs, zero));
            for (k, sum_entry) in sums[..self.sites.len()].iter().enumerate() {
                crate::compat::cpp_try!(vector::push(
                    &mut pairs,
                    Value::block(self.sites[k].block),
                ));
                crate::compat::cpp_try!(vector::push(&mut pairs, *sum_entry));
            }
            let mut phi = make_instruction(Opcode::Phi, ty);
            let called = append_operands(body, &pairs, pairs.len() as u32);
            phi.extra_first = crate::compat::cpp_try!(called);
            phi.extra_count = pairs.len() as u32;
            phi.result = sum;
            let id = crate::compat::cpp_try!(append_instruction(body, phi));
            body.temps[sum as usize].def = id;
            insert_after(body, header, kNoId, id);
        }
        Ok(())
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            let program = self.c.program();
            let symbol = &program.symbols[self.c.symbol as usize];
            let signature =
                &program.signatures[program.functions[symbol.detail as usize].signature as usize];
            if signature.boundary.arity == CAM_VARIADIC
                || symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0
                || self.c.body.layout.is_empty()
            {
                return Ok(false);
            }
        }
        crate::compat::cpp_try!(self.find_sites());
        if self.sites.is_empty() {
            return Ok(false);
        }
        for k in 0..self.c.body.parameter_count {
            let kind = self.c.body.temps[k as usize].r#type.kind();
            if kind == TypeKind::Obj || kind == TypeKind::F80 || kind == TypeKind::V128 {
                return Ok(false);
            }
        }
        crate::compat::cpp_try!(self.c.ensure_cfg_light());
        let header;
        {
            let body = &*self.c.body;
            let cfg = &self.c.cfg;
            header = body.layout[0];
            if cfg.pred.offsets()[header as usize] != cfg.pred.offsets()[header as usize + 1] {
                return Ok(false);
            }
            for &b in &body.layout {
                if cfg.flags[b as usize] & (BF_EH | BF_HANDLER) != 0 {
                    return Ok(false);
                }
            }
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    if is_stack_instruction(body.instructions[i as usize].op) {
                        return Ok(false);
                    }
                    i = body.instructions[i as usize].next;
                }
            }
        }
        if !crate::compat::cpp_try!(self.frame_private()) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.rewrite(header));
        self.c.invalidate_cfg();
        self.c.invalidate_block_of();
        Ok(true)
    }
}

pub static ELIMINATE_TAIL_RECURSION: PassFunction = PassFunction {
    run: eliminate_tail_recursion,
};
pub fn eliminate_tail_recursion(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = TailRecursion::new(context);
    pass.run()
}
