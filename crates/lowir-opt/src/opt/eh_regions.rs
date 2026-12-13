//! Translation of dev/src/opt/eh_regions.cpp.
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::function_ir_h::*;
use super::ir_symbol_model_h::{CUM_NO, SF_REPLACEABLE};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use crate::compat::{BadAlloc, vector};
use std::mem;

pub fn can_unwind(context: &FunctionContext, inst: &Instruction) -> bool {
    if !may_unwind(context.program(), inst) {
        return false;
    }
    !(inst.op == Opcode::Call
        && inst.ops[0].is(ValueKind::Symbol)
        && context.nounwind().is_some_and(|nounwind| {
            // The length test, then the read of the tested element.
            nounwind
                .get(inst.ops[0].index as usize)
                .is_some_and(|&known| known != 0)
        }))
}

#[repr(C)]
#[derive(Clone, Copy)]
struct StackNode {
    region: u32,
    below: u32,
}
struct RegionStripper<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    nodes: Vec<StackNode>,
    interned: FlatMap<u64, u32, KeyHash>,
    marked: Vec<u8>,
    opener: Vec<InstId>,
    region_of: Vec<u32>,
    entry: Vec<u32>,
    normal: Vec<u8>,
    r#unsafe: Vec<u8>,
    popped: Vec<u32>,
}
#[derive(Default)]
struct KeyHash;

impl<'a, 'ctx> RegionStripper<'a, 'ctx> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(context),
            nodes: Vec::new(),
            interned: FlatMap::new(),
            marked: Vec::new(),
            opener: Vec::new(),
            region_of: Vec::new(),
            entry: Vec::new(),
            normal: Vec::new(),
            r#unsafe: Vec::new(),
            popped: Vec::new(),
        }
    }
}
impl FlatMapHash<u64> for KeyHash {
    fn hash(&self, k: &u64) -> u64 {
        k.wrapping_mul(0x9e3779b97f4a7c15)
    }
}
impl<'a, 'ctx> RegionStripper<'a, 'ctx> {
    // The source's member function, with the members it touches passed
    // apart so that propagate can keep reading the body beside them.
    fn push(
        nodes: &mut Vec<StackNode>,
        marked: &mut Vec<u8>,
        interned: &mut FlatMap<u64, u32, KeyHash>,
        stack: u32,
        region: u32,
    ) -> Result<u32, BadAlloc> {
        let key = ((region as u64) << 32) | stack as u64;
        if let Some(found) = interned.find_mut(&key) {
            return Ok(*found);
        }
        crate::compat::cpp_try!(vector::push(
            nodes,
            StackNode {
                region,
                below: stack,
            },
        ));
        crate::compat::cpp_try!(vector::push(marked, 0));
        let node = (nodes.len() - 1) as u32;
        crate::compat::cpp_try!(interned.insert(&key, &node));
        Ok(node)
    }

    fn propagate(&mut self) -> Result<bool, BadAlloc> {
        let Self {
            c,
            nodes,
            interned,
            marked,
            region_of,
            entry,
            normal,
            r#unsafe,
            popped,
            ..
        } = self;
        let c = c.context();
        // Nothing here writes or resizes the body or the CFG (built before
        // entry), so both are read in place as the source's references are.
        let body = &*c.body;
        let cfg = &c.cfg;
        let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
        crate::compat::cpp_try!(vector::assign(entry, cfg.block_count as usize, kNoId));
        crate::compat::cpp_try!(vector::assign(normal, cfg.block_count as usize, 0));
        crate::compat::cpp_try!(vector::assign(popped, body.instructions.len(), kNoId));
        let mut work = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut work, 1, body.layout[0]));
        entry[body.layout[0] as usize] = 0;
        normal[body.layout[0] as usize] = 1;
        while !work.is_empty() {
            let b = *work.last().unwrap();
            work.pop();
            let mut stack = entry[b as usize];
            let mut i = body.blocks[b as usize].first;
            loop {
                // One test ends the chain and bounds the record.
                let Some(inst) = instructions.get(i as usize) else {
                    assert!(i == kNoId, "invalid instruction link");
                    break;
                };
                if (inst.op == Opcode::EhTry || inst.op == Opcode::EhCleanup)
                    && region_of[i as usize] != kNoId
                {
                    stack = crate::compat::cpp_try!(Self::push(
                        nodes,
                        marked,
                        interned,
                        stack,
                        region_of[i as usize],
                    ));
                } else if inst.op == Opcode::EhEnd {
                    if stack == 0 {
                        return Ok(false);
                    }
                    popped[i as usize] = nodes[stack as usize].region;
                    stack = nodes[stack as usize].below;
                } else if can_unwind(c, inst) {
                    let mut s = stack;
                    while s != 0 && marked[s as usize] == 0 {
                        r#unsafe[nodes[s as usize].region as usize] = 1;
                        marked[s as usize] = 1;
                        s = nodes[s as usize].below;
                    }
                } else if is_eh_instruction(inst.op) {
                    return Ok(false);
                }
                i = inst.next;
            }
            let mut k = cfg.succ.offsets()[b as usize];
            while k < cfg.succ.offsets()[b.wrapping_add(1) as usize] {
                let s = cfg.succ.targets()[k as usize];
                if entry[s as usize] == kNoId {
                    entry[s as usize] = stack;
                    normal[s as usize] = 1;
                    crate::compat::cpp_try!(vector::push(&mut work, s));
                } else if entry[s as usize] != stack {
                    return Ok(false);
                }
                k = k.wrapping_add(1);
            }
        }
        Ok(true)
    }

    fn empty_cleanup(&self, opener: InstId) -> bool {
        let body = self.body();
        let inst = &body.instructions[opener as usize];
        if inst.op != Opcode::EhCleanup || !inst.ops[0].is(ValueKind::Block) {
            return false;
        }
        let first = body.blocks[inst.ops[0].index as usize].first;
        if first == kNoId || body.instructions[first as usize].op != Opcode::EhEnd {
            return false;
        }
        let second = body.instructions[first as usize].next;
        second != kNoId
            && body.instructions[second as usize].op == Opcode::Resume
            && body.instructions[second as usize].next == kNoId
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(vector::assign(
            &mut self.region_of,
            self.c.lent_body().instructions.len(),
            kNoId,
        ));
        self.opener.clear();
        {
            // This walk only reads the body's instructions (its edits go
            // to scratch), so they are read in place.
            let body = self.c.lent_body();
            let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                loop {
                    // One test ends the chain and bounds the record.
                    let Some(inst) = instructions.get(i as usize) else {
                        assert!(i == kNoId, "invalid instruction link");
                        break;
                    };
                    if (inst.op == Opcode::EhTry || inst.op == Opcode::EhCleanup)
                        && inst.ops[0].is(ValueKind::Block)
                    {
                        self.region_of[i as usize] = self.opener.len() as u32;
                        crate::compat::cpp_try!(vector::push(&mut self.opener, i));
                    }
                    i = inst.next;
                }
            }
        }
        if self.opener.is_empty() {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.c.ensure_cfg_light());
        crate::compat::cpp_try!(vector::assign(
            &mut self.nodes,
            1,
            StackNode {
                region: kNoId,
                below: 0,
            },
        ));
        crate::compat::cpp_try!(vector::assign(&mut self.marked, 1, 1));
        crate::compat::cpp_try!(self.interned.clear());
        crate::compat::cpp_try!(vector::assign(&mut self.r#unsafe, self.opener.len(), 0,));
        if !crate::compat::cpp_try!(self.propagate()) {
            return Ok(false);
        }
        let strip_empty = self.c.context().level >= 2;
        let mut strip = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut strip, self.opener.len(), 0u8));
        let mut any = false;
        {
            let body = self.body();
            for &b in &body.layout {
                if self.normal[b as usize] != 0 {
                    let mut i = body.blocks[b as usize].first;
                    while i != kNoId {
                        if self.region_of[i as usize] != kNoId
                            && (self.r#unsafe[self.region_of[i as usize] as usize] == 0
                                || (strip_empty && self.empty_cleanup(i)))
                        {
                            strip[self.region_of[i as usize] as usize] = 1;
                            any = true;
                        }
                        i = body.instructions[i as usize].next;
                    }
                }
            }
        }
        if !any {
            return Ok(false);
        }
        let body = self.c.lent_body_mut();
        for bi in 0..body.layout.len() {
            let b = body.layout[bi];
            if self.normal[b as usize] == 0 {
                continue;
            }
            let mut prev = kNoId;
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let next = body.instructions[i as usize].next;
                let opener = self.region_of[i as usize] != kNoId
                    && strip[self.region_of[i as usize] as usize] != 0;
                let closer = self.popped[i as usize] != kNoId
                    && strip[self.popped[i as usize] as usize] != 0;
                if opener || closer {
                    unlink_after(body, b, prev, i);
                } else {
                    prev = i;
                }
                i = next;
            }
        }
        Ok(true)
    }
}

impl<'a, 'ctx> Drop for RegionStripper<'a, 'ctx> {
    fn drop(&mut self) {
        // C++ destroys members in reverse declaration order, including errors.
        drop(mem::take(&mut self.popped));
        drop(mem::take(&mut self.r#unsafe));
        drop(mem::take(&mut self.normal));
        drop(mem::take(&mut self.entry));
        drop(mem::take(&mut self.region_of));
        drop(mem::take(&mut self.opener));
        drop(mem::take(&mut self.marked));
        drop(mem::replace(&mut self.interned, FlatMap::new()));
        drop(mem::take(&mut self.nodes));
    }
}

pub static STRIP_DEAD_REGIONS: PassFunction = PassFunction {
    run: strip_dead_regions,
};

pub fn strip_dead_regions(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut stripper = RegionStripper::new(context);
    let changed = crate::compat::cpp_try!(stripper.run());
    if changed {
        stripper.c.invalidate_cfg();
    }
    Ok(changed)
}

pub fn proves_nounwind(context: &FunctionContext, exclude_assembly: bool) -> bool {
    let m = &context.program().symbols[context.symbol as usize].metadata;
    if m.facts.flags & SF_REPLACEABLE.0 != 0 {
        return false;
    }
    let body = &*context.body;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if is_eh_instruction(inst.op)
                || (exclude_assembly && inst.op == Opcode::Asm)
                || can_unwind(context, inst)
            {
                return false;
            }
            i = body.instructions[i as usize].next;
        }
    }
    true
}

pub fn record_nounwind_calls(
    program: &mut Program,
    functions: &[SymbolId],
    nounwind: &[u8],
) -> Result<(), BadAlloc> {
    let mut clean = Vec::new();
    vector::assign(&mut clean, program.signatures.len(), kNoId)?;
    for &id in functions {
        let detail = program.symbols[id as usize].detail;
        // The walk reads the program's call boundaries and adds signatures
        // while it edits this body, which the program owns: the owner is
        // detached for the walk and put back on every path. The body stays
        // where it is; nothing allocates or frees.
        let mut owner = mem::take(&mut program.functions[detail as usize].body);
        let result: Result<(), BadAlloc> = (|| {
            let body = owner.get_mut().expect("a call graph function has a body");
            for &block in &body.layout {
                let mut i = body.blocks[block as usize].first;
                while i != kNoId {
                    let call = &mut body.instructions[i as usize];
                    i = call.next;
                    if call.op != Opcode::Call
                        || !call.ops[0].is(ValueKind::Symbol)
                        || nounwind[call.ops[0].index as usize] == 0
                    {
                        continue;
                    }
                    let Some(boundary) = program.call_signature(call) else {
                        continue;
                    };
                    if boundary.boundary.unwind == CUM_NO {
                        continue;
                    }
                    let index = program
                        .signatures
                        .element_offset(boundary)
                        .expect("a call boundary is an element of signatures");
                    let signature = &mut clean[index];
                    if *signature == kNoId {
                        let mut copy = *boundary;
                        copy.boundary.unwind = CUM_NO;
                        *signature = program.add_signature(&copy)?;
                    }
                    call.flags |= IF_SIGNATURE.0;
                    call.immediate = i64::from(*signature);
                }
            }
            Ok(())
        })();
        program.functions[detail as usize].body = owner;
        result?;
    }
    Ok(())
}
