use super::flat_map_h::{FlatMap, FlatMapHash};
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::loops_h::{Loop, LoopForest};
use super::lowir_assembly_h::assembly_may_unwind;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_literals_h::float_literal;
use super::lowir_local_kinds_h::{BlockKind, SlotKind, TempKind};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::indexed::{
    AlignedQuad, AlignedQuadRow, BoundCsr, CountingCsrWriter, DenseSlice, DenseSliceMut,
    IndexSpace, OptIdx, OwnedCsr, OwnedIdxVec, ValidIdx, VerifiedCsr, build_counted_csr,
};
use crate::compat::{BadAlloc, sequence, vector};

pub(super) struct CfgBuildKey(());

pub fn call_may_write_memory(program: &Program, call: &Instruction) -> bool {
    if call.ops[0].is(ValueKind::Symbol) && program.is_read_only(call.ops[0].index) {
        return false;
    }
    match program.call_signature(call) {
        None => true,
        Some(boundary) => {
            boundary.boundary.effects != CFXM_READNONE && boundary.boundary.effects != CFXM_READONLY
        }
    }
}
pub fn may_unwind(program: &Program, inst: &Instruction) -> bool {
    if inst.op == Opcode::Throw || inst.op == Opcode::Resume {
        return true;
    }
    if inst.op != Opcode::Call {
        return assembly_may_unwind(program, inst);
    }
    match program.call_signature(inst) {
        None => true,
        Some(boundary) => boundary.boundary.unwind != CUM_NO,
    }
}
pub fn escaped_slots(body: &FunctionBody, any_index: bool) -> Result<Vec<u8>, BadAlloc> {
    if body.slots.is_empty() {
        return Ok(Vec::new());
    }
    let mut escaped = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut escaped, body.slots.len(), 0u8));
    let mut slot_of_vec = Vec::new();
    let frame_escaped = crate::compat::cpp_try!(IndexSpace::with4(
        body.slots.len(),
        body.temps.len(),
        body.blocks.len(),
        body.instructions.len(),
        |slot_sp, temp_sp, blk_sp, inst_sp| -> Result<bool, BadAlloc> {
            let mut escaped_d = slot_sp.slice_mut(&mut escaped);
            let mut slot_of =
                crate::compat::cpp_try!(temp_sp.assign_opt_table(slot_sp, &mut slot_of_vec));
            let blocks = blk_sp.slice(&body.blocks);
            let instructions = inst_sp.slice(&body.instructions);
            #[inline(always)]
            fn slot_in<'s, 't>(
                slot_sp: IndexSpace<'s>,
                temp_sp: IndexSpace<'t>,
                v: &Value,
                slot_of: &crate::compat::indexed::DenseSliceMut<'t, '_, OptIdx<'s>>,
            ) -> OptIdx<'s> {
                if v.is(ValueKind::Slot) {
                    return slot_sp.expect(v.index).opt();
                }
                if v.is(ValueKind::Temp)
                    && let Some(t) = temp_sp.get(v.index)
                {
                    return slot_of[t];
                }
                OptIdx::NONE
            }
            let layout = blk_sp.validate_slice(&body.layout);
            for &b in layout {
                let mut i = blocks[b].first;
                while let Some(id) = inst_sp.next_link(i) {
                    let inst = &instructions[id];
                    if inst.op == Opcode::FrameAddress {
                        escaped_d.fill(1);
                        return Ok(true);
                    }
                    if inst.op == Opcode::Addr
                        || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
                        || (inst.op == Opcode::Index
                            && (any_index || inst.ops[1].is(ValueKind::Integer)))
                    {
                        if let Some(res) = temp_sp.next_link(inst.result) {
                            let found = slot_in(slot_sp, temp_sp, &inst.ops[0], &slot_of);
                            slot_of[res] = found;
                        }
                        i = inst.next;
                        continue;
                    }
                    if inst.op == Opcode::Phi {
                        i = inst.next;
                        continue;
                    }
                    let mut position = 0u32;
                    crate::compat::cpp_try!(for_each_operand_const(
                        body,
                        inst,
                        #[inline(always)]
                        |v| {
                            let at = position;
                            position = position.wrapping_add(1);
                            if !((inst.op == Opcode::Load && at == 0)
                                || (inst.op == Opcode::Return
                                    && inst.r#type.is_object()
                                    && at == 0)
                                || (inst.op == Opcode::Store && at == 1)
                                || inst.op == Opcode::CopyObject
                                || inst.op == Opcode::ZeroInit)
                                && let Some(slot) = slot_in(slot_sp, temp_sp, v, &slot_of).get()
                            {
                                escaped_d[slot] = 1;
                            }
                            Ok::<(), BadAlloc>(())
                        },
                    ));
                    i = inst.next;
                }
            }
            for &b in layout {
                let mut i = blocks[b].first;
                while let Some(id) = inst_sp.next_link(i) {
                    let inst = &instructions[id];
                    if inst.op != Opcode::Phi {
                        break;
                    }
                    crate::compat::cpp_try!(for_each_operand_const(
                        body,
                        inst,
                        #[inline(always)]
                        |v| {
                            if let Some(slot) = slot_in(slot_sp, temp_sp, v, &slot_of).get() {
                                escaped_d[slot] = 1;
                            }
                            Ok::<(), BadAlloc>(())
                        },
                    ));
                    i = inst.next;
                }
            }
            Ok(false)
        },
    ));
    let _ = frame_escaped;
    Ok(escaped)
}
pub fn exclusive_result_escapes(program: &Program, body: &FunctionBody) -> Result<bool, BadAlloc> {
    if body.parameter_count == 0 {
        return Ok(true);
    }
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| -> Result<bool, BadAlloc> {
            let mut first_buf = Vec::new();
            let mut first = crate::compat::cpp_try!(tmps.assign_opt_table(tmps, &mut first_buf));
            let mut next_buf = Vec::new();
            let mut next = crate::compat::cpp_try!(tmps.assign_opt_table(tmps, &mut next_buf));
            let mut work_buf = Vec::new();
            let mut work = tmps.bounded_vec(&mut work_buf);
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let layout = blks.validate_slice(&body.layout);
            let step = |inst: &Instruction| {
                inst.result != kNoId
                    && (inst.op == Opcode::Addr
                        || inst.op == Opcode::Index
                        || (inst.op == Opcode::Copy && inst.r#type.is_pointer()))
            };
            for &b in layout {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instructions[id];
                    if inst.op == Opcode::FrameAddress {
                        return Ok(true);
                    }
                    if inst.op == Opcode::Call {
                        let boundary = program.call_signature(inst);
                        if boundary.is_none_or(|boundary| !boundary.boundary.repeatable) {
                            return Ok(true);
                        }
                    } else if !is_pure(inst)
                        && inst.op != Opcode::Load
                        && inst.op != Opcode::Store
                        && inst.op != Opcode::CopyObject
                        && inst.op != Opcode::ZeroInit
                        && inst.op != Opcode::Jump
                        && inst.op != Opcode::Branch
                        && inst.op != Opcode::Switch
                        && inst.op != Opcode::Return
                    {
                        return Ok(true);
                    }
                    if step(inst) && inst.ops[0].is(ValueKind::Temp) {
                        let res = tmps.expect(inst.result);
                        let src = tmps.expect(inst.ops[0].index);
                        next[res] = first[src];
                        first[src] = res.opt();
                    }
                    i = inst.next;
                }
            }
            let mut derived_buf = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut derived_buf, tmps.len(), 0u8));
            let mut derived = tmps.slice_mut(&mut derived_buf);
            let t0 = tmps.expect(0);
            derived[t0] = 1;
            crate::compat::cpp_try!(work.push(t0));
            while let Some(parent) = work.pop() {
                let mut t_opt = first[parent];
                while let Some(t) = t_opt.get() {
                    if derived[t] == 0 {
                        derived[t] = 1;
                        crate::compat::cpp_try!(work.push(t));
                    }
                    t_opt = next[t];
                }
            }
            for &b in layout {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instructions[id];
                    let mut position = 0u32;
                    let mut escapes = false;
                    let Ok(()) = for_each_operand_const(body, inst, |value| {
                        let at = position;
                        position = position.wrapping_add(1);
                        if !value.is(ValueKind::Temp) || derived[tmps.expect(value.index)] == 0 {
                            return Ok::<(), std::convert::Infallible>(());
                        }
                        let destination = ((inst.op == Opcode::Store
                            || inst.op == Opcode::CopyObject)
                            && at == 1)
                            || (inst.op == Opcode::ZeroInit && at == 0);
                        if !destination
                            && !(step(inst) && at == 0)
                            && inst.op != Opcode::Compare
                            && inst.op != Opcode::Branch
                        {
                            escapes = true;
                        }
                        Ok(())
                    });
                    if escapes {
                        return Ok(true);
                    }
                    i = inst.next;
                }
            }
            Ok(false)
        },
    )
}
pub fn find_allocation_functions(program: &mut Program) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(vector::assign(
        &mut program.allocation_functions,
        program.symbols.len(),
        0u8,
    ));
    let mut s = 0u32;
    while (s as usize) < program.symbols.len() {
        let symbol = &program.symbols[s as usize];
        if symbol.kind != SymbolKind::FunctionDeclaration || symbol.metadata.facts.no_builtin {
            s = s.wrapping_add(1);
            continue;
        }
        let spelling = program
            .spelling_cstr(if symbol.metadata.object != 0 {
                symbol.metadata.object
            } else {
                symbol.name
            })
            .to_bytes();
        program.allocation_functions[s as usize] = u8::from(
            spelling == b"malloc"
                || spelling == b"calloc"
                || spelling == b"cppgm_builtin_operator_new"
                || spelling == b"cppgm_builtin_operator_new_array",
        );
        s = s.wrapping_add(1);
    }
    Ok(())
}
pub fn allocation_call(program: &Program, inst: &Instruction) -> bool {
    inst.op == Opcode::Call
        && inst.ops[0].is(ValueKind::Symbol)
        && inst.result != kNoId
        && (inst.ops[0].index as usize) < program.allocation_functions.len()
        && program.allocation_functions[inst.ops[0].index as usize] != 0
}
pub fn allocated(program: &Program, body: &FunctionBody, v: Value) -> bool {
    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
        return false;
    }
    let def = body.temps[v.index as usize].def;
    def != kNoId && fresh_result_call(program, &body.instructions[def as usize])
}
pub fn releasing_call(program: &Program, inst: &Instruction) -> bool {
    if inst.op != Opcode::Call
        || !inst.r#type.is_void()
        || !inst.ops[0].is(ValueKind::Symbol)
        || inst.extra_count != 1
        || inst.flags & IF_SIGNATURE.0 != 0
    {
        return false;
    }
    let symbol = &program.symbols[inst.ops[0].index as usize];
    let signature = program.call_signature(inst);
    symbol.kind == SymbolKind::FunctionDeclaration
        && !symbol.metadata.facts.no_builtin
        && signature.is_some_and(|signature| {
            signature.boundary.arity == CAM_FIXED
                && signature.parameter_count == 1
                && program.parameters[signature.first_parameter as usize]
                    .r#type
                    .is_pointer()
        })
        && program.spelling_cstr(if symbol.metadata.object != 0 {
            symbol.metadata.object
        } else {
            symbol.name
        }) == c"free"
}
#[inline(always)]
pub fn fresh_result_call(program: &Program, inst: &Instruction) -> bool {
    if inst.op != Opcode::Call || inst.result == kNoId || !inst.r#type.is_pointer() {
        return false;
    }
    if allocation_call(program, inst) {
        return true;
    }
    program
        .call_signature(inst)
        .is_some_and(|signature| signature.boundary.noalias_result)
}
const kOriginWalk: usize = 16;
pub fn comes_before(program: &Program, body: &FunctionBody, v: Value, fresh: Value) -> bool {
    let mut walk = [Value::none(); kOriginWalk];
    let mut count = 0usize;
    walk[count] = v;
    count += 1;
    let mut n = 0usize;
    while n < count {
        let x = walk[n];
        if x == fresh {
            return false;
        }
        if x.is(ValueKind::Slot)
            || x.is(ValueKind::Symbol)
            || (x.is(ValueKind::Temp) && x.index < body.parameter_count)
        {
            n += 1;
            continue;
        }
        if !x.is(ValueKind::Temp) || body.temps[x.index as usize].def == kNoId {
            return false;
        }
        let d = &body.instructions[body.temps[x.index as usize].def as usize];
        let mut full = false;
        let visit = {
            #[inline(always)]
            |y: Value, walk: &mut [Value; kOriginWalk], count: &mut usize, full: &mut bool| {
                if walk[..*count]
                    .iter()
                    .position(|&value| value == y)
                    .is_some()
                {
                    return;
                }
                if *count == kOriginWalk {
                    *full = true;
                } else {
                    walk[*count] = y;
                    *count += 1;
                }
            }
        };
        if fresh_result_call(program, d) {
            n += 1;
            continue;
        }
        if d.op == Opcode::Index
            || d.op == Opcode::Addr
            || (d.op == Opcode::Copy && d.r#type.is_pointer())
        {
            visit(d.ops[0], &mut walk, &mut count, &mut full);
        } else if d.op == Opcode::Phi {
            let mut k = 1u32;
            while k < d.extra_count {
                visit(
                    body.operands[d.extra_first.wrapping_add(k) as usize],
                    &mut walk,
                    &mut count,
                    &mut full,
                );
                k = k.wrapping_add(2);
            }
        } else {
            return false;
        }
        if full {
            return false;
        }
        n += 1;
    }
    true
}

fn build_edges(
    program: &Program,
    body: &FunctionBody,
    cfg: &mut CfgTables,
    no_eh: bool,
) -> Result<(), BadAlloc> {
    let n = cfg.block_count as usize;
    crate::compat::cpp_try!(vector::assign(&mut cfg.scratch, n, kNoId));
    if body.blocks.len() < n
        || cfg.flags.len() < n
        || cfg.succ.offsets_capacity() <= n
        || cfg.handler.offsets_capacity() <= n
    {
        panic!(concat!(
            "assertion failed: (body.blocks.len() >= n) & (cfg.flags.len() >= n) ",
            "& (cfg.succ_first.len() > n)\n    & (cfg.handler_first.len() > n)"
        ));
    }
    crate::compat::cpp_try!(IndexSpace::with2(
        n,
        body.instructions.len(),
        |blks, insts| -> Result<(), BadAlloc> {
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let mut flags = blks.slice_mut(&mut cfg.flags);
            for label in &body.code_labels {
                flags[blks.expect(label.block)] |= BF_ADDRESS;
            }
            for &b in &body.layout {
                flags[blks.expect(b)] |= BF_PLACED;
            }
            {
                let mut mark = blks.slice_mut(&mut cfg.scratch);
                crate::compat::cpp_try!(cfg.succ.build_sequential_pair(
                    &mut cfg.handler,
                    blks,
                    blks,
                    |b, succs, handlers| {
                        let block = &blocks[b];
                        let bf = &mut flags[b];
                        if *bf & BF_PLACED == 0 || block.last == kNoId {
                            return Ok(());
                        }
                        let mut i = if no_eh { kNoId } else { block.first };
                        while let Some(id) = insts.next_link(i) {
                            let inst = &instructions[id];
                            if is_eh_instruction(inst.op) {
                                *bf |= BF_EH;
                                if matches!(inst.op, Opcode::EhTry | Opcode::EhCleanup)
                                    && inst.ops[0].is(ValueKind::Block)
                                {
                                    crate::compat::cpp_try!(
                                        handlers.push(blks.expect(inst.ops[0].index))
                                    );
                                }
                            }
                            i = inst.next;
                        }
                        let term = &instructions[insts.expect(block.last)];
                        for_each_successor_const(
                            body,
                            term,
                            #[inline(always)]
                            |target| {
                                let t = blks.expect(target);
                                let seen = &mut mark[t];
                                if *seen != b.raw() {
                                    *seen = b.raw();
                                    crate::compat::cpp_try!(succs.push(t));
                                }
                                Ok(())
                            },
                        )
                    },
                ));
                for &b in cfg.handler.bind(blks, blks).targets() {
                    flags[b] |= BF_HANDLER;
                }
            }
            crate::compat::cpp_try!(cfg.pred.build_transpose(&cfg.succ, &mut cfg.scratch));
            Ok(())
        },
    ));
    let _ = program;
    Ok(())
}
fn build_order(body: &FunctionBody, cfg: &mut CfgTables) -> Result<(), BadAlloc> {
    let n = cfg.block_count as usize;
    crate::compat::cpp_try!(cfg.dfs.reset(n));
    if body.layout.is_empty() {
        return Ok(());
    }
    cfg.scratch_stack.clear();
    cfg.rpo.clear();
    let entry = body.layout[0];
    cfg.flags[entry as usize] |= BF_REACHABLE;
    crate::compat::cpp_try!(IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
        let entry_idx = blks.expect(entry);
        let mut dfs_writer = crate::compat::cpp_try!(cfg.dfs.start_root(blks, entry_idx));
        if cfg.handler.is_empty() {
            // With no handler edges the live walk uses absolute successors.
            // A failed builder leaves observable scratch, in source coordinates.
            let succs = cfg.succ.bind(blks, blks);
            let mut stack = crate::compat::cpp_try!(blks.bounded_pair_vec_with_one(
                &mut cfg.scratch_stack,
                entry_idx,
                succs.row_start(entry_idx),
            ));
            let res = walk_cfg_order_impl::<false>(
                blks,
                succs,
                None,
                &mut cfg.flags,
                &mut dfs_writer,
                &mut cfg.rpo,
                &mut stack,
            );
            if res.is_err() {
                restore_relative_cfg_frames(cfg);
                return res;
            }
        } else {
            let mut stack = crate::compat::cpp_try!(blks.bounded_pair_vec_with_one(
                &mut cfg.scratch_stack,
                entry_idx,
                0,
            ));
            let res = walk_cfg_order_impl::<true>(
                blks,
                cfg.succ.bind(blks, blks),
                Some(cfg.handler.bind(blks, blks)),
                &mut cfg.flags,
                &mut dfs_writer,
                &mut cfg.rpo,
                &mut stack,
            );
            crate::compat::cpp_try!(res);
        }
        cfg.rpo.reverse();
        crate::compat::cpp_try!(vector::assign(&mut cfg.rpo_index, n, kNoId));
        let mut rpo_index = blks.slice_mut(&mut cfg.rpo_index);
        for (i, &b) in cfg.rpo.bind(blks).iter().enumerate() {
            rpo_index[b] = i as u32;
        }
        Ok(())
    }));
    Ok(())
}
#[cold]
#[inline(never)]
fn restore_relative_cfg_frames(cfg: &mut CfgTables) {
    let succ_first = cfg.succ.offsets();
    for (block, cursor) in &mut cfg.scratch_stack {
        *cursor = cursor.wrapping_sub(succ_first[*block as usize]);
    }
}

#[allow(clippy::too_many_arguments)]
fn walk_cfg_order_impl<'b, const HANDLER_EDGES: bool>(
    blks: IndexSpace<'b>,
    succs: BoundCsr<'b, 'b, '_>,
    handlers: Option<BoundCsr<'b, 'b, '_>>,
    flags_vec: &mut [u8],
    dfs: &mut crate::compat::indexed::OwnedDfsWriter<'b, '_>,
    rpo_vec: &mut OwnedIdxVec,
    scratch_stack: &mut crate::compat::indexed::BoundedPairVec<'b, '_, u32>,
) -> Result<(), BadAlloc> {
    let mut flags = blks.slice_mut(flags_vec);
    let mut rpo = rpo_vec.writer(blks);
    let succ_targets = succs.targets();
    while let Some((b, cursor)) = scratch_stack.last_mut() {
        let (succ_start, succ_end, succ_limit) = if HANDLER_EDGES {
            let (s, e) = succs.row_bounds(b);
            (s, e, e.wrapping_sub(s))
        } else {
            let e = succs.row_end(b);
            (0, e, e)
        };
        let mut k = *cursor;
        let mut next = OptIdx::NONE;
        let mut enter = |target: crate::compat::indexed::ValidIdx<'b>| -> Result<bool, BadAlloc> {
            let bf = &mut flags[target];
            if *bf & (BF_PLACED | BF_REACHABLE) != BF_PLACED {
                return Ok(false);
            }
            *bf |= BF_REACHABLE;
            crate::compat::cpp_try!(dfs.discover(b, target));
            Ok(true)
        };
        if k < succ_limit {
            let start = succ_start.wrapping_add(k) as usize;
            if let Some(slice) = succ_targets.get(start..succ_end as usize) {
                for &target in slice {
                    k = k.wrapping_add(1);
                    if crate::compat::cpp_try!(enter(target)) {
                        next = target.opt();
                        break;
                    }
                }
            }
        }
        if HANDLER_EDGES
            && next.is_none()
            && let Some(h) = handlers
        {
            let (hs, he) = h.row_bounds(b);
            let h_rel = k.wrapping_sub(succ_limit);
            let h_start = hs.wrapping_add(h_rel);
            if h_start < he
                && let Some(slice) = h.targets().get(h_start as usize..he as usize)
            {
                for &target in slice {
                    k = k.wrapping_add(1);
                    if crate::compat::cpp_try!(enter(target)) {
                        next = target.opt();
                        break;
                    }
                }
            }
        }
        let Some(next_blk) = next.get() else {
            crate::compat::cpp_try!(rpo.push(b));
            scratch_stack.pop();
            continue;
        };
        *cursor = k;
        let init_cursor = if HANDLER_EDGES {
            0
        } else {
            succs.row_start(next_blk)
        };
        crate::compat::cpp_try!(scratch_stack.push(next_blk, init_cursor));
    }
    Ok(())
}

#[inline(always)]
fn intersect<'b>(
    rpo_index: crate::compat::indexed::DenseSlice<'b, '_, u32>,
    idom: &crate::compat::indexed::DenseSliceMut<'b, '_, OptIdx<'b>>,
    mut a: crate::compat::indexed::ValidIdx<'b>,
    mut b: crate::compat::indexed::ValidIdx<'b>,
) -> crate::compat::indexed::ValidIdx<'b> {
    if a == b {
        return a;
    }
    let mut a_order = rpo_index[a];
    let mut b_order = rpo_index[b];
    while a != b {
        while a_order > b_order {
            a = idom[a].expect_valid();
            a_order = rpo_index[a];
        }
        while b_order > a_order {
            b = idom[b].expect_valid();
            b_order = rpo_index[b];
        }
    }
    a
}
const kIterativeDominatorBlocks: usize = 32;
// The original function statics retain capacity across every cfg and failure.
// A mutex supplies exclusive Rust access without changing the single-threaded
// compiler's initialization, vector allocation order, or lifetime boundary.
struct DominatorScratch {
    initialized: [bool; 10],
    hpreds: OwnedCsr,
    fill: Vec<u32>,
    semi: Vec<u32>,
    label: Vec<u32>,
    ancestor: Vec<u32>,
    idom: Vec<u32>,
    bucket: Vec<u32>,
    next: Vec<u32>,
    chain: Vec<u32>,
}
thread_local! {
    static DOMINATORS: std::cell::RefCell<std::mem::ManuallyDrop<DominatorScratch>> = const {
        std::cell::RefCell::new(std::mem::ManuallyDrop::new(DominatorScratch {
            initialized: [false; 10],
            hpreds: OwnedCsr::new(),
            fill: Vec::new(),
            semi: Vec::new(),
            label: Vec::new(),
            ancestor: Vec::new(),
            idom: Vec::new(),
            bucket: Vec::new(),
            next: Vec::new(),
            chain: Vec::new(),
        }))
    };
}
// C++ initializes each local static only when execution reaches its declaration.
// Tags identify static fields without retaining pointers derived from cell
// borrow reborrows. libc invokes the registered callbacks in reverse init order.
fn initialize_dominator_vector(initialized: &mut [bool; 10], tag: usize) {
    if !initialized[tag] {
        crate::compat::static_destructors::register(drop_dominator_vector, tag);
        initialized[tag] = true;
    }
}
// The host calls this non-unwinding process-lifetime callback once per bounded
// integer vector tag. No compiler demand or owner borrow survives process exit.
extern "C" fn drop_dominator_vector(argument: *mut std::ffi::c_void) {
    DOMINATORS.with(|cell| {
        let mut owner = cell.borrow_mut();
        let tag = argument as usize;
        match tag {
            0 => {}
            1 => {
                drop(std::mem::take(&mut owner.hpreds));
            }
            2 => drop(std::mem::take(&mut owner.fill)),
            3 => drop(std::mem::take(&mut owner.semi)),
            4 => drop(std::mem::take(&mut owner.label)),
            5 => drop(std::mem::take(&mut owner.ancestor)),
            6 => drop(std::mem::take(&mut owner.idom)),
            7 => drop(std::mem::take(&mut owner.bucket)),
            8 => drop(std::mem::take(&mut owner.next)),
            9 => drop(std::mem::take(&mut owner.chain)),
            _ => {}
        }
    });
}
// This handler-only path builds the same predecessor rows in the same
// count, prefix and fill order. Scratch registration and allocations
// stay at their original points, including on each failed allocation.
#[cold]
#[inline(never)]
fn build_handler_predecessors<'b>(
    blks: IndexSpace<'b>,
    cfg: &CfgTables,
    initialized: &mut [bool; 10],
    hpreds: &mut OwnedCsr,
    fill: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    let rpo = cfg.rpo.bind(blks);
    let handlers = cfg.handler.bind(blks, blks);
    hpreds.build_counted_with_scratch(
        blks,
        blks,
        fill,
        |counts| {
            for &b in rpo {
                for &target in handlers.row(b) {
                    let c = &mut counts[target];
                    *c = c.wrapping_add(1);
                }
            }
        },
        || initialize_dominator_vector(initialized, 2),
        |w| -> Result<(), BadAlloc> {
            for &b in rpo {
                for &target in handlers.row(b) {
                    w.put(target, b);
                }
            }
            Ok(())
        },
    )
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn build_dominators_lt<'b>(
    blks: IndexSpace<'b>,
    dfs: &crate::compat::indexed::OwnedDfsOrder,
    preds: BoundCsr<'b, 'b, '_>,
    hpreds_bound: Option<BoundCsr<'b, 'b, '_>>,
    block_idom: &mut crate::compat::indexed::DenseSliceMut<'b, '_, OptIdx<'b>>,
    initialized: &mut [bool; 10],
    semi: &mut Vec<u32>,
    label: &mut Vec<u32>,
    ancestor: &mut Vec<u32>,
    idom: &mut Vec<u32>,
    bucket: &mut Vec<u32>,
    next: &mut Vec<u32>,
    chain: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    fn lt_eval<'v>(
        v: crate::compat::indexed::ValidIdx<'v>,
        semi_d: &crate::compat::indexed::DenseSliceMut<
            'v,
            '_,
            crate::compat::indexed::ValidIdx<'v>,
        >,
        label_d: &mut crate::compat::indexed::DenseSliceMut<
            'v,
            '_,
            crate::compat::indexed::ValidIdx<'v>,
        >,
        ancestor_d: &mut crate::compat::indexed::DenseSliceMut<'v, '_, OptIdx<'v>>,
        chain_d: &mut crate::compat::indexed::BoundedVec<'v, '_>,
    ) -> Result<crate::compat::indexed::ValidIdx<'v>, BadAlloc> {
        let Some(mut par) = ancestor_d[v].get() else {
            return Ok(v);
        };
        chain_d.clear();
        let mut x = v;
        while let Some(gp) = ancestor_d[par].get() {
            crate::compat::cpp_try!(chain_d.push(x));
            x = par;
            par = gp;
        }
        for &y in chain_d.as_slice().iter().rev() {
            let a = ancestor_d[y].expect_valid();
            let parent_label = label_d[a];
            if semi_d[parent_label] < semi_d[label_d[y]] {
                label_d[y] = parent_label;
            }
            ancestor_d[y] = ancestor_d[a];
        }
        Ok(label_d[v])
    }
    for tag in 3..=9 {
        initialize_dominator_vector(initialized, tag);
    }
    dfs.bind(
        blks,
        |verts, number, vertex, parent| -> Result<(), BadAlloc> {
            let count = verts.len();
            let mut semi_d = crate::compat::cpp_try!(verts.assign_zero_valid_table(verts, semi));
            let mut label_d = crate::compat::cpp_try!(verts.assign_zero_valid_table(verts, label));
            let mut ancestor_d = crate::compat::cpp_try!(verts.assign_opt_table(verts, ancestor));
            let mut idom_d = crate::compat::cpp_try!(verts.assign_zero_valid_table(verts, idom));
            let mut bucket_d = crate::compat::cpp_try!(verts.assign_opt_table(verts, bucket));
            let mut next_d = crate::compat::cpp_try!(verts.assign_opt_table(verts, next));
            let mut chain_d = verts.bounded_vec(chain);
            for v in verts.iter() {
                semi_d[v] = v;
                label_d[v] = v;
            }
            for w in verts.range(1, count as u32).rev() {
                let b = vertex[w];
                for &p in preds.row(b) {
                    if let Some(predecessor) = number[p].get() {
                        let u = crate::compat::cpp_try!(lt_eval(
                            predecessor,
                            &semi_d,
                            &mut label_d,
                            &mut ancestor_d,
                            &mut chain_d,
                        ));
                        let candidate = semi_d[u];
                        if candidate < semi_d[w] {
                            semi_d[w] = candidate;
                        }
                    }
                }
                if let Some(hp) = hpreds_bound {
                    for &p in hp.row(b) {
                        if let Some(predecessor) = number[p].get() {
                            let u = crate::compat::cpp_try!(lt_eval(
                                predecessor,
                                &semi_d,
                                &mut label_d,
                                &mut ancestor_d,
                                &mut chain_d,
                            ));
                            let candidate = semi_d[u];
                            if candidate < semi_d[w] {
                                semi_d[w] = candidate;
                            }
                        }
                    }
                }
                let sw = semi_d[w];
                next_d[w] = bucket_d[sw];
                bucket_d[sw] = w.opt();
                let p = parent[w].expect_valid();
                ancestor_d[w] = p.opt();
                let mut v_opt = bucket_d[p];
                while let Some(v) = v_opt.get() {
                    let u = crate::compat::cpp_try!(lt_eval(
                        v,
                        &semi_d,
                        &mut label_d,
                        &mut ancestor_d,
                        &mut chain_d,
                    ));
                    idom_d[v] = if semi_d[u] < semi_d[v] { u } else { p };
                    v_opt = next_d[v];
                }
                bucket_d[p] = OptIdx::NONE;
            }
            for w in verts.range(1, count as u32) {
                if idom_d[w] != semi_d[w] {
                    idom_d[w] = idom_d[idom_d[w]];
                }
                block_idom[vertex[w]] = vertex[idom_d[w]].opt();
            }
            Ok(())
        },
    )
}

fn build_dominators(cfg: &mut CfgTables) -> Result<(), BadAlloc> {
    let n = cfg.block_count as usize;
    if cfg.rpo.len() <= 1 {
        crate::compat::cpp_try!(cfg.idom.assign_none(n));
        return Ok(());
    }
    DOMINATORS.with(|cell| {
        let mut guard = cell.borrow_mut();
        let DominatorScratch {
            initialized,
            hpreds,
            fill,
            semi,
            label,
            ancestor,
            idom,
            bucket,
            next,
            chain,
        } = &mut **guard;
        initialize_dominator_vector(initialized, 0);
        initialize_dominator_vector(initialized, 1);
        hpreds.clear();

        IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            let has_handlers = !cfg.handler.is_empty();
            if has_handlers {
                crate::compat::cpp_try!(build_handler_predecessors(
                    blks,
                    cfg,
                    initialized,
                    hpreds,
                    fill,
                ));
            }
            let preds = cfg.pred.bind(blks, blks);
            let hpreds_bound = has_handlers.then(|| hpreds.bind(blks, blks));
            let rpo = cfg.rpo.bind(blks);
            let rpo_index = blks.slice(&cfg.rpo_index);
            let mut block_idom = crate::compat::cpp_try!(cfg.idom.assign_none_dense(blks, blks));
            let entry = rpo[0];
            if rpo.len() <= kIterativeDominatorBlocks {
                block_idom[entry] = entry.opt();
                let mut changed = true;
                while changed {
                    changed = false;
                    for &b in &rpo[1..] {
                        let mut dom = OptIdx::NONE;
                        for &p in preds.row(b) {
                            if block_idom[p].is_some() {
                                dom = match dom.get() {
                                    None => p.opt(),
                                    Some(d) => intersect(rpo_index, &block_idom, p, d).opt(),
                                };
                            }
                        }
                        if let Some(hp) = hpreds_bound {
                            for &p in hp.row(b) {
                                if block_idom[p].is_some() {
                                    dom = match dom.get() {
                                        None => p.opt(),
                                        Some(d) => intersect(rpo_index, &block_idom, p, d).opt(),
                                    };
                                }
                            }
                        }
                        if dom != block_idom[b] {
                            block_idom[b] = dom;
                            changed = true;
                        }
                    }
                }
                block_idom[entry] = OptIdx::NONE;
                return Ok(());
            }
            build_dominators_lt(
                blks,
                &cfg.dfs,
                preds,
                hpreds_bound,
                &mut block_idom,
                initialized,
                semi,
                label,
                ancestor,
                idom,
                bucket,
                next,
                chain,
            )
        })
    })
}
fn build_intervals(cfg: &mut CfgTables) -> Result<(), BadAlloc> {
    let n = cfg.block_count as usize;
    crate::compat::cpp_try!(vector::assign(&mut cfg.dom_in, n, 0));
    crate::compat::cpp_try!(vector::assign(&mut cfg.dom_out, n, 0));
    if cfg.rpo.is_empty() {
        return Ok(());
    }
    // C++ aliases cfg.tree with the shared cfg view. The builder reads only
    // block_count/rpo/idom; split those fields instead of overlapping references.
    IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
        let rpo = cfg.rpo.bind(blks);
        let Some(&entry) = rpo.first() else {
            return Ok(());
        };
        let idom = cfg.idom.bind_dense(blks, blks);
        crate::compat::cpp_try!(cfg.tree.csr.build_from_opt_parents(blks, rpo, idom));
        let children = cfg.tree.csr.bind(blks, blks);
        let child_targets = children.targets();
        let mut clock = 0u32;
        let mut stack = crate::compat::cpp_try!(blks.bounded_pair_vec_with_one(
            &mut cfg.scratch_stack,
            entry,
            children.row_start(entry),
        ));
        let mut dom_in = blks.slice_mut(&mut cfg.dom_in);
        let mut dom_out = blks.slice_mut(&mut cfg.dom_out);
        dom_in[entry] = clock;
        clock = clock.wrapping_add(1);
        while let Some((b, cursor)) = stack.last_mut() {
            let at = *cursor;
            if at < children.row_end(b)
                && let Some(&c) = child_targets.get(at as usize)
            {
                *cursor = at.wrapping_add(1);
                dom_in[c] = clock;
                clock = clock.wrapping_add(1);
                crate::compat::cpp_try!(stack.push(c, children.row_start(c)));
                continue;
            }
            dom_out[b] = clock;
            clock = clock.wrapping_add(1);
            stack.pop();
        }
        Ok(())
    })
}
// Retain the three local-static vectors through failures and subsequent bodies.
// Only the original declaration points register their process-exit destructors.
struct LoopScratch {
    initialized: [bool; 3],
    work: Vec<BlockId>,
    size: Vec<u32>,
    cursor: Vec<u32>,
}
thread_local! {
    static SCRATCH: std::cell::RefCell<std::mem::ManuallyDrop<LoopScratch>> = const {
        std::cell::RefCell::new(std::mem::ManuallyDrop::new(LoopScratch {
            initialized: [false; 3],
            work: Vec::new(),
            size: Vec::new(),
            cursor: Vec::new(),
        }))
    };
}

fn initialize_vector(initialized: &mut [bool; 3], tag: usize) {
    if !initialized[tag] {
        crate::compat::static_destructors::register(drop_vector, tag);
        initialized[tag] = true;
    }
}

/// The host invokes this process-lifetime callback once for each
/// registered bounded tag, after compiler demands and their borrows have ended.
extern "C" fn drop_vector(argument: *mut std::ffi::c_void) {
    SCRATCH.with(|cell| {
        let mut owner = cell.borrow_mut();
        let vector = match argument as usize {
            0 => &mut owner.work,
            1 => &mut owner.size,
            2 => &mut owner.cursor,
            _ => return,
        };
        drop(std::mem::take(vector));
    });
}

#[cold]
#[inline(never)]
fn incomplete_cfg() -> ! {
    panic!("loop discovery needs dominance intervals for every block");
}
#[inline(never)]
pub fn find_loops(
    _body: &FunctionBody,
    cfg: &Cfg,
    forest: &mut LoopForest,
) -> Result<(), BadAlloc> {
    let blocks = cfg.block_count as usize;
    forest.loops.clear();
    IndexSpace::with(blocks, |blks| -> Result<(), BadAlloc> {
        let mut intervals = crate::compat::cpp_try!(forest.innermost.begin_build(blks));
        forest.partial = false;
        if forest.mark.len() < blocks {
            crate::compat::cpp_try!(vector::assign(&mut forest.mark, blocks, 0));
        }
        SCRATCH.with(|cell| {
            let mut guard = cell.borrow_mut();
            let LoopScratch {
                initialized,
                work,
                size,
                cursor,
            } = &mut **guard;
            initialize_vector(initialized, 0);
            let mut memberships = 0u64;
            let budget = 8u64.wrapping_mul(cfg.rpo.len() as u64).wrapping_add(4096);
            assert!(
                cfg.flags.len() >= blocks
                    && cfg.pred.offsets().len() > blocks
                    && cfg.succ.offsets().len() > blocks,
                "cfg edges do not cover its blocks"
            );
            let dominance = cfg.dom_in.len() >= blocks && cfg.dom_out.len() >= blocks;
            let preds = cfg.pred.bind(blks, blks);
            let succs = cfg.succ.bind(blks, blks);
            let flags = blks.slice(&cfg.flags);
            let rpo = cfg.rpo.bind(blks);
            let mut mark = blks.slice_mut(&mut forest.mark);
            let mut work = blks.bounded_vec(work);
            if !dominance {
                for &h in rpo {
                    for &u in preds.row(h) {
                        if flags[u] & BF_REACHABLE != 0 {
                            incomplete_cfg();
                        }
                    }
                }
            } else {
                let din = blks.slice(&cfg.dom_in);
                let dout = blks.slice(&cfg.dom_out);
                let reachable = |b| flags[b] & BF_REACHABLE != 0;
                let dominates = |a, b| din[a] <= din[b] && dout[b] <= dout[a];
                for &h in rpo {
                    let mut r#loop = Loop {
                        header: h.raw(),
                        blocks: Vec::new(),
                        latches: Vec::new(),
                        preheader: kNoId,
                        parent: intervals.innermost_of(h),
                    };
                    {
                        let mut latches = blks.bounded_vec(&mut r#loop.latches);
                        for &u in preds.row(h) {
                            if reachable(u) && dominates(h, u) {
                                crate::compat::cpp_try!(latches.push(u));
                            }
                        }
                        if latches.is_empty() {
                            continue;
                        }
                        forest.epoch = forest.epoch.wrapping_add(1);
                        let epoch = forest.epoch;
                        mark[h] = epoch;
                        let mut loop_blocks = blks.bounded_vec(&mut r#loop.blocks);
                        crate::compat::cpp_try!(loop_blocks.push(h));
                        let mut reducible = true;
                        work.clear();
                        for &u in latches.as_slice() {
                            if mark[u] != epoch {
                                mark[u] = epoch;
                                crate::compat::cpp_try!(loop_blocks.push(u));
                                crate::compat::cpp_try!(work.push(u));
                            }
                        }
                        while reducible {
                            let Some(x) = work.pop() else {
                                break;
                            };
                            for &y in preds.row(x) {
                                if !reachable(y) || mark[y] == epoch {
                                    continue;
                                }
                                if !dominates(h, y) {
                                    reducible = false;
                                    break;
                                }
                                mark[y] = epoch;
                                crate::compat::cpp_try!(loop_blocks.push(y));
                                crate::compat::cpp_try!(work.push(y));
                            }
                        }
                        let mut handlers = false;
                        for &b in loop_blocks.as_slice() {
                            handlers = handlers || (flags[b] & BF_HANDLER) != 0;
                        }
                        if !reducible || handlers {
                            intervals.mark_dropped(loop_blocks.as_slice());
                            continue;
                        }
                        let mut outside = OptIdx::NONE;
                        let mut outside_count = 0u32;
                        for &p in preds.row(h) {
                            if mark[p] != epoch {
                                outside = p.opt();
                                outside_count = outside_count.wrapping_add(1);
                            }
                        }
                        if outside_count == 1
                            && let Some(o) = outside.get()
                            && succs.row_len(o) == 1
                        {
                            r#loop.preheader = o.raw();
                        }
                        memberships = memberships.wrapping_add(loop_blocks.len() as u64);
                        if memberships > budget {
                            forest.partial = true;
                            break;
                        }
                        let _index = intervals.assign_loop(loop_blocks.as_slice());
                        debug_assert_eq!(_index as usize, forest.loops.len());
                    }
                    crate::compat::cpp_try!(vector::push(&mut forest.loops, r#loop));
                }
            }
            let n = forest.loops.len();
            initialize_vector(initialized, 1);
            initialize_vector(initialized, 2);
            crate::compat::cpp_try!(vector::assign(size, n, 1));
            crate::compat::cpp_try!(intervals.finish_intervals(
                n,
                cursor,
                |lps, mut enter_d, mut leave_d, mut cursor_d| {
                    let loops = lps.slice(&forest.loops);
                    let mut size_d = lps.slice_mut(size);
                    for k in lps.iter().rev() {
                        if let Some(p) = lps.next_link(loops[k].parent) {
                            size_d[p] = size_d[p].wrapping_add(size_d[k]);
                        }
                    }
                    let mut roots = 0u32;
                    for k in lps.iter() {
                        let p_opt = lps.next_link(loops[k].parent);
                        let start = match p_opt {
                            None => {
                                let s = roots;
                                roots = roots.wrapping_add(size_d[k]);
                                s
                            }
                            Some(p) => {
                                let s = cursor_d[p];
                                cursor_d[p] = s.wrapping_add(size_d[k]);
                                s
                            }
                        };
                        enter_d[k] = start;
                        cursor_d[k] = start.wrapping_add(1);
                        leave_d[k] = start.wrapping_add(size_d[k]);
                    }
                },
            ));
            Ok(())
        })
    })
}

#[inline(always)]
pub fn in_loop(forest: &LoopForest, l: u32, b: BlockId) -> bool {
    forest.innermost.contains(l, b)
}

#[inline(never)]
pub fn build_cfg_light_with_no_eh(
    program: &Program,
    body: &FunctionBody,
    cfg: &mut Cfg,
    no_eh: bool,
) -> Result<(), BadAlloc> {
    let cfg = cfg.build_tables(CfgBuildKey(()));
    let n = body.blocks.len() as u32;
    cfg.block_count = n;
    crate::compat::cpp_try!(cfg.succ.ensure_offsets_cap(n as usize));
    crate::compat::cpp_try!(cfg.handler.ensure_offsets_cap(n as usize));
    cfg.succ.clear_targets();
    crate::compat::cpp_try!(cfg.succ.reserve_targets_exact(2 * (n as usize)));
    cfg.handler.clear_targets();
    crate::compat::cpp_try!(vector::assign(&mut cfg.flags, n as usize, 0));
    cfg.rpo.clear();
    crate::compat::cpp_try!(build_edges(program, body, cfg, no_eh));
    build_order(body, cfg)
}
#[inline(never)]
pub fn complete_cfg(cfg: &mut Cfg) -> Result<(), BadAlloc> {
    let cfg = cfg.build_tables(CfgBuildKey(()));
    crate::compat::cpp_try!(build_dominators(cfg));
    build_intervals(cfg)
}
// Rust has no default arguments: retain explicit wrappers for the source's
// no_eh=false calls; the parameterized bodies preserve the same call sequence.
pub fn build_cfg_light(
    program: &Program,
    body: &FunctionBody,
    cfg: &mut Cfg,
) -> Result<(), BadAlloc> {
    build_cfg_light_with_no_eh(program, body, cfg, false)
}
pub fn build_cfg(program: &Program, body: &FunctionBody, cfg: &mut Cfg) -> Result<(), BadAlloc> {
    build_cfg_with_no_eh(program, body, cfg, false)
}
pub fn build_cfg_with_no_eh(
    program: &Program,
    body: &FunctionBody,
    cfg: &mut Cfg,
    no_eh: bool,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(build_cfg_light_with_no_eh(program, body, cfg, no_eh));
    complete_cfg(cfg)
}
pub fn build_cfg_edges(
    body: &FunctionBody,
    placed: &[BlockId],
    edges: &[(BlockId, BlockId)],
    cfg: &mut Cfg,
) -> Result<(), BadAlloc> {
    let owner = cfg;
    let cfg = owner.build_tables(CfgBuildKey(()));
    let n = body.blocks.len() as u32;
    cfg.block_count = n;
    crate::compat::cpp_try!(vector::assign(&mut cfg.flags, n as usize, 0));
    for &block in placed {
        cfg.flags[block as usize] = BF_PLACED;
    }
    crate::compat::cpp_try!(cfg.handler.commit_empty(n as usize));
    crate::compat::cpp_try!(IndexSpace::with(n as usize, |blks| {
        OwnedCsr::build_pair_from_edges(&mut cfg.succ, &mut cfg.pred, blks, edges, &mut cfg.scratch)
    }));
    crate::compat::cpp_try!(build_order(body, cfg));
    complete_cfg(owner)
}
pub fn build_dom_children(
    block_count: u32,
    rpo: &[BlockId],
    idom: &[BlockId],
    out: &mut DomChildren,
) -> Result<(), BadAlloc> {
    let n = block_count as usize;
    IndexSpace::with(n, |blks| {
        let rpo_v = blks.validate_slice(rpo);
        let idom_v = blks.slice(blks.validate_opt_slice(idom));
        out.csr.build_counted_inplace(
            blks,
            blks,
            |counts| {
                for &b in rpo_v {
                    if let Some(parent) = idom_v[b].get() {
                        let c = &mut counts[parent];
                        *c = c.wrapping_add(1);
                    }
                }
            },
            |w| -> Result<(), BadAlloc> {
                for &b in rpo_v {
                    if let Some(parent) = idom_v[b].get() {
                        w.put(parent, b);
                    }
                }
                Ok(())
            },
        )
    })
}
pub fn first_handler_exit(
    program: &Program,
    body: &FunctionBody,
    cfg: &Cfg,
    block: BlockId,
) -> InstId {
    let b = block as usize;
    if cfg.handler.row_len(block) == 0 {
        return kNoId;
    }
    let mut opened = false;
    let mut i = body.blocks[b].first;
    while i != kNoId {
        let inst = &body.instructions[i as usize];
        if matches!(inst.op, Opcode::EhTry | Opcode::EhCleanup) && inst.ops[0].is(ValueKind::Block)
        {
            opened = true;
        } else if opened && may_unwind(program, inst) {
            return i;
        }
        i = inst.next;
    }
    kNoId
}

pub fn find_handler_reached(cfg: &Cfg, reached: &mut Vec<u8>) -> Result<(), BadAlloc> {
    let n = cfg.block_count as usize;
    crate::compat::cpp_try!(vector::assign(reached, n, 0));
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut work, cfg.handler.targets()));
    IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
        let mut reached_d = blks.slice_mut(reached);
        let succs = cfg.succ.bind(blks, blks);
        let handlers = cfg.handler.bind(blks, blks);
        for &b in handlers.targets() {
            reached_d[b] = 1;
        }
        while let Some(b_raw) = work.pop() {
            let b = blks.expect(b_raw);
            for &s in succs.row(b) {
                if reached_d[s] == 0 {
                    reached_d[s] = 1;
                    crate::compat::cpp_try!(vector::push(&mut work, s.raw()));
                }
            }
            for &s in handlers.row(b) {
                if reached_d[s] == 0 {
                    reached_d[s] = 1;
                    crate::compat::cpp_try!(vector::push(&mut work, s.raw()));
                }
            }
        }
        Ok(())
    })
}

pub fn find_handler_readers(
    body: &FunctionBody,
    cfg: &Cfg,
    reached: &[u8],
    reader: &mut Vec<BlockId>,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(vector::assign(reader, body.temps.len(), kNoId));
    IndexSpace::with4(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        cfg.block_count as usize,
        |blks, insts, tmps, cfg_blks| {
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let mut reader_d = tmps.slice_mut(reader);
            let reached_d = cfg_blks.slice(reached);
            let mut read = |v: &Value, b: BlockId| {
                if v.is(ValueKind::Temp) {
                    let prior = &mut reader_d[tmps.expect(v.index)];
                    *prior = if *prior == kNoId || *prior == b {
                        b
                    } else {
                        kSeveralBlocks
                    };
                }
            };
            for &b_raw in &body.layout {
                let b = blks.expect(b_raw);
                let b_reached = cfg_blks.get(b_raw).is_some_and(|idx| reached_d[idx] != 0);
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instructions[id];
                    if inst.op != Opcode::Phi {
                        if !b_reached {
                            break;
                        }
                        let Ok(()) = for_each_operand_const(body, inst, |v| {
                            read(v, b_raw);
                            Ok::<(), std::convert::Infallible>(())
                        });
                    } else if inst.extra_count >= 2 {
                        let first = inst.extra_first as usize;
                        let end = inst.extra_first.wrapping_add(inst.extra_count) as usize;
                        for pair in body.operands[first..end].as_chunks::<2>().0 {
                            let from = pair[0].index;
                            if let Some(f_idx) = cfg_blks.get(from)
                                && reached_d[f_idx] != 0
                            {
                                read(&pair[1], from);
                            }
                        }
                    }
                    i = inst.next;
                }
            }
        },
    );
    Ok(())
}

fn reserve_exact<T: Copy>(v: &mut Vec<T>, count: usize) -> Result<(), BadAlloc> {
    if count > v.capacity() {
        let mut out = Vec::new();
        crate::compat::cpp_try!(out.try_reserve_exact(count).map_err(|_| BadAlloc));
        out.extend_from_slice(v);
        *v = out;
    }
    Ok(())
}
pub fn map_instruction_blocks(
    body: &FunctionBody,
    block_of: &mut Vec<BlockId>,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(vector::assign(block_of, body.instructions.len(), kNoId));
    IndexSpace::with2(
        body.blocks.len(),
        body.instructions.len(),
        |blk_sp, inst_sp| {
            let blocks = blk_sp.slice(&body.blocks);
            let instructions = inst_sp.slice(&body.instructions);
            let mut map = inst_sp.slice_mut(block_of);
            for &b in &body.layout {
                let mut i = blocks[blk_sp.expect(b)].first;
                while let Some(id) = inst_sp.next_link(i) {
                    map[id] = b;
                    i = instructions[id].next;
                }
            }
        },
    );
    Ok(())
}

const kAccessIndexDepth: u32 = 8;

#[derive(Default)]
struct NameHash;
impl FlatMapHash<NameId> for NameHash {
    fn hash(&self, name: &NameId) -> u64 {
        *name as u64
    }
}

trait Named: Copy {
    fn explicit(&self) -> bool;
    fn name(&self) -> NameId;
    fn clear_name(&mut self);
}
impl Named for Temp {
    fn explicit(&self) -> bool {
        explicit_name_temp(self)
    }
    fn name(&self) -> NameId {
        self.name
    }
    fn clear_name(&mut self) {
        self.name = 0;
    }
}
impl Named for Slot {
    fn explicit(&self) -> bool {
        explicit_name_slot(self)
    }
    fn name(&self) -> NameId {
        self.name
    }
    fn clear_name(&mut self) {
        self.name = 0;
    }
}
impl Named for Block {
    fn explicit(&self) -> bool {
        explicit_name_block(self)
    }
    fn name(&self) -> NameId {
        self.name
    }
    fn clear_name(&mut self) {
        self.name = 0;
    }
}

/// An instruction map borrows the initialized prefix of the body it numbers.
/// Entries stay kNoId until the numbering walk visits them.
#[cfg(test)]
struct CompactInstructions<'body> {
    source: &'body [Instruction],
    numbers: Vec<InstId>,
}

#[cfg(test)]
impl<'body> CompactInstructions<'body> {
    fn new(source: &'body [Instruction]) -> Result<Self, BadAlloc> {
        let mut numbers = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut numbers, source.len(), kNoId));
        Ok(Self { source, numbers })
    }

    fn number(&mut self, id: InstId, new_id: InstId) -> &'body Instruction {
        let index = id as usize;
        let instruction = &self.source[index];
        self.numbers[index] = new_id;
        instruction
    }

    #[inline(always)]
    fn numbered_entry(&self, id: InstId) -> (&'body Instruction, InstId) {
        let index = id as usize;
        (&self.source[index], self.numbers[index])
    }

    fn mapped_call(&self, id: InstId) -> InstId {
        self.numbers.get(id as usize).copied().unwrap_or(kNoId)
    }
}

#[cfg(test)]
#[path = "dominance/compact_instruction_tests.rs"]
mod compact_instruction_tests;

pub fn find_unwritten_globals(
    program: &Program,
    unwritten: &mut Vec<u8>,
    skip_function: SymbolId,
    skip: Option<&[u8]>,
) -> Result<(), BadAlloc> {
    mark_unwritten_candidates(program, unwritten)?;
    // Separate locals retain C++'s reverse declaration destruction order.
    let mut carried = Vec::new();
    let mut held = Vec::new();
    let mut taken = Vec::new();
    for (f_idx, symbol) in program.symbols.iter().enumerate() {
        let f = f_idx as SymbolId;
        if symbol.kind != SymbolKind::FunctionDefinition {
            continue;
        }
        let Some(body) = program.functions[symbol.detail as usize].body.get() else {
            continue;
        };
        crate::compat::cpp_try!(vector::assign(&mut carried, body.temps.len(), kNoId));
        crate::compat::cpp_try!(vector::assign(&mut held, body.slots.len(), kNoId));
        crate::compat::cpp_try!(vector::assign(&mut taken, body.slots.len(), 0u8));
        IndexSpace::with4(
            program.symbols.len(),
            body.blocks.len(),
            body.instructions.len(),
            body.slots.len(),
            |syms, blks, insts, slots| {
                let mut unwritten_d = syms.slice_mut(unwritten);
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let mut held_d = slots.slice_mut(&mut held);
                let mut taken_d = slots.slice_mut(&mut taken);
                let layout = blks.validate_slice(&body.layout);
                for &b in layout {
                    let mut i = blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &instructions[id];
                        let direct = (inst.op == Opcode::Load && inst.ops[0].is(ValueKind::Slot))
                            || (inst.op == Opcode::Store
                                && inst.ops[1].is(ValueKind::Slot)
                                && !inst.ops[0].is(ValueKind::Slot));
                        if !direct {
                            let Ok(()) = for_each_operand_const(
                                body,
                                inst,
                                #[inline(always)]
                                |v| {
                                    if v.is(ValueKind::Slot) {
                                        taken_d[slots.expect(v.index)] = 1;
                                    }
                                    Ok::<(), std::convert::Infallible>(())
                                },
                            );
                        }
                        i = inst.next;
                    }
                }
                for _round in 0..8 {
                    let mut changed = false;
                    for &b in layout {
                        let mut i = blocks[b].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &instructions[id];
                            match inst.op {
                                Opcode::Addr | Opcode::Copy | Opcode::Convert => {
                                    if let Some(s) =
                                        candidate(syms, inst.ops[0], &carried, &unwritten_d).get()
                                    {
                                        carry(
                                            syms,
                                            inst.result,
                                            s,
                                            &mut changed,
                                            &mut carried,
                                            &mut unwritten_d,
                                        );
                                    }
                                }
                                Opcode::Index | Opcode::Binary => {
                                    if let Some(s) =
                                        candidate(syms, inst.ops[0], &carried, &unwritten_d).get()
                                    {
                                        carry(
                                            syms,
                                            inst.result,
                                            s,
                                            &mut changed,
                                            &mut carried,
                                            &mut unwritten_d,
                                        );
                                    }
                                    if let Some(s) =
                                        candidate(syms, inst.ops[1], &carried, &unwritten_d).get()
                                    {
                                        carry(
                                            syms,
                                            inst.result,
                                            s,
                                            &mut changed,
                                            &mut carried,
                                            &mut unwritten_d,
                                        );
                                    }
                                }
                                Opcode::Phi => {
                                    if inst.extra_count >= 2 {
                                        let first = inst.extra_first as usize;
                                        let end = inst.extra_first.wrapping_add(inst.extra_count)
                                            as usize;
                                        for pair in body.operands[first..end].as_chunks::<2>().0 {
                                            if let Some(s) =
                                                candidate(syms, pair[1], &carried, &unwritten_d)
                                                    .get()
                                            {
                                                carry(
                                                    syms,
                                                    inst.result,
                                                    s,
                                                    &mut changed,
                                                    &mut carried,
                                                    &mut unwritten_d,
                                                );
                                            }
                                        }
                                    }
                                }
                                Opcode::Store => {
                                    if inst.ops[1].is(ValueKind::Slot) {
                                        let slot = slots.expect(inst.ops[1].index);
                                        if taken_d[slot] == 0
                                            && let Some(s) =
                                                candidate(syms, inst.ops[0], &carried, &unwritten_d)
                                                    .get()
                                        {
                                            hold(
                                                syms,
                                                slot,
                                                s,
                                                &mut changed,
                                                &mut held_d,
                                                &mut unwritten_d,
                                            );
                                        }
                                    }
                                }
                                Opcode::Load if inst.ops[0].is(ValueKind::Slot) => {
                                    let h = held_d[slots.expect(inst.ops[0].index)];
                                    if h != kConflict
                                        && let Some(s) = syms.get(h)
                                    {
                                        carry(
                                            syms,
                                            inst.result,
                                            s,
                                            &mut changed,
                                            &mut carried,
                                            &mut unwritten_d,
                                        );
                                    }
                                }
                                _ => {}
                            }
                            i = inst.next;
                        }
                    }
                    if !changed {
                        break;
                    }
                }
                for &b in layout {
                    let mut i = blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &instructions[id];
                        if f == skip_function
                            && skip.is_some_and(|sk| sk.get(id.usize()).is_some_and(|&v| v != 0))
                        {
                            i = inst.next;
                            continue;
                        }
                        let mut position = 0u32;
                        let Ok(()) = for_each_operand_const(
                            body,
                            inst,
                            #[inline(always)]
                            |v| {
                                let at = position;
                                position = position.wrapping_add(1);
                                let Some(s) = candidate(syms, *v, &carried, &unwritten_d).get()
                                else {
                                    return Ok::<(), std::convert::Infallible>(());
                                };
                                let reads = match inst.op {
                                    Opcode::Load
                                    | Opcode::Compare
                                    | Opcode::Addr
                                    | Opcode::Copy
                                    | Opcode::Convert
                                    | Opcode::Index
                                    | Opcode::Binary
                                    | Opcode::Phi => true,
                                    Opcode::CopyObject => at == 0,
                                    Opcode::Store => {
                                        at == 0
                                            && inst.ops[1].is(ValueKind::Slot)
                                            && taken_d[slots.expect(inst.ops[1].index)] == 0
                                    }
                                    _ => false,
                                };
                                if !reads {
                                    unwritten_d[s] = 0;
                                }
                                Ok(())
                            },
                        );
                        i = inst.next;
                    }
                }
            },
        );
    }
    Ok(())
}

fn mark_unwritten_candidates(program: &Program, unwritten: &mut Vec<u8>) -> Result<(), BadAlloc> {
    let symbols = program.symbols.len() as SymbolId;
    crate::compat::cpp_try!(vector::assign(unwritten, symbols as usize, 0));
    for (symbol, entry) in program.symbols.iter().zip(unwritten.iter_mut()) {
        *entry = u8::from(
            symbol.kind == SymbolKind::GlobalDefinition
                && symbol.metadata.facts.binding == SBM_INTERNAL
                && symbol.metadata.facts.storage == GSM_DEFAULT
                && (symbol.metadata.facts.flags & SF_REPLACEABLE.0) == 0,
        );
    }
    for alias in &program.aliases {
        unwritten[alias.target as usize] = 0;
    }
    clear_assembly_symbols(program, unwritten);
    for (s_idx, symbol) in program.symbols.iter().enumerate() {
        let s = s_idx as SymbolId;
        if symbol.kind != SymbolKind::GlobalDefinition {
            continue;
        }
        let g = &program.globals[symbol.detail as usize];
        if g.init == GlobalInit::Address && g.address < symbols && g.address != s {
            unwritten[g.address as usize] = 0;
        }
        if g.init == GlobalInit::Data {
            let start = g.first_item as usize;
            let end = start + g.item_count as usize;
            for item in &program.data_items[start..end] {
                if item.has_address() && item.address < symbols && item.address != s {
                    unwritten[item.address as usize] = 0;
                }
            }
        }
    }

    Ok(())
}

/// Clears the marks of the globals that module assembly may write: its
/// operands, and those that the object keeps for text that names them.
fn clear_assembly_symbols(program: &Program, marks: &mut [u8]) {
    let Some(assembly) = program.assembly.get() else {
        return;
    };
    let Ok(()) = program.for_each_assembly_symbol(|symbol| {
        marks[symbol as usize] = 0;
        Ok::<(), std::convert::Infallible>(())
    });
    if assembly.globals.is_empty() && assembly.functions.is_empty() {
        return;
    }
    for (symbol, mark) in program.symbols.iter().zip(marks) {
        if symbol.metadata.facts.flags & SF_OBJECT_ROOT.0 != 0 {
            *mark = 0;
        }
    }
}

#[inline(always)]
fn candidate<'s>(
    syms: IndexSpace<'s>,
    v: Value,
    carried: &[u32],
    unwritten: &DenseSliceMut<'s, '_, u8>,
) -> OptIdx<'s> {
    if v.is(ValueKind::Symbol) {
        if let Some(sym) = syms.get(v.index)
            && unwritten[sym] != 0
        {
            return sym.opt();
        }
        return OptIdx::NONE;
    }
    if v.is(ValueKind::Temp)
        && let Some(&c) = carried.get(v.index as usize)
        && c != kConflict
        && let Some(sym) = syms.get(c)
    {
        return sym.opt();
    }
    OptIdx::NONE
}
#[inline(always)]
fn carry<'s>(
    syms: IndexSpace<'s>,
    t: TempId,
    s: ValidIdx<'s>,
    changed: &mut bool,
    carried: &mut [u32],
    unwritten: &mut DenseSliceMut<'s, '_, u8>,
) {
    let Some(entry) = carried.get_mut(t as usize) else {
        return;
    };
    if *entry == s.raw() || *entry == kConflict {
        return;
    }
    if *entry != kNoId {
        unwritten[syms.expect(*entry)] = 0;
        unwritten[s] = 0;
        *entry = kConflict;
    } else {
        *entry = s.raw();
    }
    *changed = true;
}
#[inline(always)]
fn hold<'s, 'sl>(
    syms: IndexSpace<'s>,
    slot: ValidIdx<'sl>,
    s: ValidIdx<'s>,
    changed: &mut bool,
    held: &mut DenseSliceMut<'sl, '_, u32>,
    unwritten: &mut DenseSliceMut<'s, '_, u8>,
) {
    let h = &mut held[slot];
    if *h == s.raw() || *h == kConflict {
        return;
    }
    if *h != kNoId {
        unwritten[syms.expect(*h)] = 0;
        unwritten[s] = 0;
        *h = kConflict;
    } else {
        *h = s.raw();
    }
    *changed = true;
}

const kConflict: u32 = kNoId - 1;

pub fn find_sealed_globals(program: &Program, sealed: &mut Vec<u8>) -> Result<(), BadAlloc> {
    let symbols = program.symbols.len() as SymbolId;
    crate::compat::cpp_try!(vector::assign(sealed, symbols as usize, 0));
    let mut any = false;
    for (symbol, entry) in program.symbols.iter().zip(sealed.iter_mut()) {
        let m = &symbol.metadata;
        *entry = u8::from(
            symbol.kind == SymbolKind::GlobalDefinition
                && m.facts.binding == SBM_INTERNAL
                && m.facts.storage == GSM_DEFAULT
                && m.facts.role == SR_NONE
                && m.facts.flags & (SF_KEEP_ALIAS.0 | SF_OBJECT_ROOT.0 | SF_REPLACEABLE.0) == 0
                && m.section == 0
                && m.tls_for == kNoId,
        );
        any = any || *entry != 0;
    }
    if !any {
        sealed.clear();
        return Ok(());
    }
    for alias in &program.aliases {
        if alias.target < symbols {
            sealed[alias.target as usize] = 0;
        }
    }
    clear_assembly_symbols(program, sealed);
    for symbol in &program.symbols {
        if symbol.kind != SymbolKind::GlobalDefinition {
            continue;
        }
        let g = &program.globals[symbol.detail as usize];
        if g.init == GlobalInit::Address && g.address < symbols {
            sealed[g.address as usize] = 0;
        }
        if g.init == GlobalInit::Data {
            let start = g.first_item as usize;
            let end = start + g.item_count as usize;
            for item in &program.data_items[start..end] {
                if item.has_address() && item.address < symbols {
                    sealed[item.address as usize] = 0;
                }
            }
        }
    }
    let mut carried = Vec::new();
    for symbol in &program.symbols {
        if symbol.kind != SymbolKind::FunctionDefinition {
            continue;
        }
        let Some(body) = program.functions[symbol.detail as usize].body.get() else {
            continue;
        };
        let carrier = |inst: &Instruction| {
            inst.result != kNoId
                && (inst.op == Opcode::Addr
                    || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
                    || (inst.op == Opcode::Index && inst.ops[1].is(ValueKind::Integer)))
        };
        let accessed = |inst: &Instruction, at: u32| {
            (inst.op == Opcode::Load && at == 0)
                || (inst.op == Opcode::Store && at == 1)
                || (inst.op == Opcode::CopyObject && at < 2)
                || (inst.op == Opcode::ZeroInit && at == 0)
        };
        crate::compat::cpp_try!(IndexSpace::with4(
            program.symbols.len(),
            body.blocks.len(),
            body.instructions.len(),
            body.temps.len(),
            |syms, blks, insts, tmps| -> Result<(), BadAlloc> {
                let mut sealed_d = syms.slice_mut(sealed);
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let layout = blks.validate_slice(&body.layout);
                let mut carries = false;
                for &b in layout {
                    let mut i = blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &instructions[id];
                        let mut position = 0u32;
                        let Ok(()) = for_each_operand_const(
                            body,
                            inst,
                            #[inline(always)]
                            |v| {
                                let at = position;
                                position = position.wrapping_add(1);
                                if !v.is(ValueKind::Symbol) {
                                    return Ok::<(), std::convert::Infallible>(());
                                }
                                let Some(sym) = syms.get(v.index) else {
                                    return Ok(());
                                };
                                if sealed_d[sym] == 0 || accessed(inst, at) {
                                    return Ok(());
                                }
                                if at == 0 && carrier(inst) {
                                    carries = true;
                                } else {
                                    sealed_d[sym] = 0;
                                }
                                Ok(())
                            },
                        );
                        i = inst.next;
                    }
                }
                if !carries {
                    return Ok(());
                }
                let mut carried_d =
                    crate::compat::cpp_try!(tmps.assign_opt_table(syms, &mut carried));
                #[inline(always)]
                fn named<'s, 't>(
                    syms: IndexSpace<'s>,
                    tmps: IndexSpace<'t>,
                    v: Value,
                    carried: &DenseSliceMut<'t, '_, OptIdx<'s>>,
                    sealed: &DenseSliceMut<'s, '_, u8>,
                ) -> OptIdx<'s> {
                    if v.is(ValueKind::Symbol) {
                        if let Some(sym) = syms.get(v.index)
                            && sealed[sym] != 0
                        {
                            return sym.opt();
                        }
                        return OptIdx::NONE;
                    }
                    if v.is(ValueKind::Temp)
                        && let Some(t) = tmps.get(v.index)
                    {
                        return carried[t];
                    }
                    OptIdx::NONE
                }
                let mut changed = true;
                while changed {
                    changed = false;
                    for &b in layout {
                        let mut i = blocks[b].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &instructions[id];
                            if carrier(inst) {
                                let res = tmps.expect(inst.result);
                                if carried_d[res].is_none() {
                                    let s = named(syms, tmps, inst.ops[0], &carried_d, &sealed_d);
                                    if s.is_some() {
                                        carried_d[res] = s;
                                        changed = true;
                                    }
                                }
                            }
                            i = inst.next;
                        }
                    }
                }
                for &b in layout {
                    let mut i = blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &instructions[id];
                        let carries_on = carrier(inst);
                        let mut position = 0u32;
                        let Ok(()) = for_each_operand_const(
                            body,
                            inst,
                            #[inline(always)]
                            |v| {
                                let at = position;
                                position = position.wrapping_add(1);
                                if !v.is(ValueKind::Temp) {
                                    return Ok::<(), std::convert::Infallible>(());
                                }
                                let Some(t) = tmps.get(v.index) else {
                                    return Ok(());
                                };
                                let Some(sym) = carried_d[t].get() else {
                                    return Ok(());
                                };
                                if !accessed(inst, at) && !(carries_on && at == 0) {
                                    sealed_d[sym] = 0;
                                }
                                Ok(())
                            },
                        );
                        i = inst.next;
                    }
                }
                Ok(())
            },
        ));
    }
    if !sealed.contains(&1) {
        sealed.clear();
    }
    Ok(())
}
fn data_item_start(cursor: u64, alignment: u64) -> u64 {
    let align = alignment.min(16);
    cursor.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}

fn seek_data_item(
    program: &Program,
    global: &Global,
    want: u64,
    at: &mut u64,
) -> Result<u32, BadAlloc> {
    let stride = 64;
    *at = 0;
    if global.item_count <= 4096 {
        return Ok(0);
    }
    let key = u64::from(global.first_item) << 32 | u64::from(global.item_count);
    let mut cache = program
        .data_item_offsets
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let offsets = cache.entry(key).or_default();
    if offsets.is_empty() {
        vector::reserve(offsets, ((global.item_count - 1) / stride + 1) as usize)?;
        let mut cursor = 0u64;
        for i in 0..global.item_count {
            if i % stride == 0 {
                vector::push(offsets, cursor)?;
            }
            let item = &program.data_items[global.first_item.wrapping_add(i) as usize];
            if item.kind == DataItemKind::Zero {
                cursor = cursor.wrapping_add(item.amount as u64);
            } else {
                let storage = if item.has_address() {
                    program.pointer_type()
                } else {
                    item.r#type
                };
                cursor = data_item_start(cursor, item.placement_alignment(storage))
                    .wrapping_add(storage_bytes(storage));
            }
        }
    }
    let found = offsets.partition_point(|&offset| offset <= want) - 1;
    *at = offsets[found];
    Ok(found as u32 * stride)
}
pub fn read_readonly_address(
    program: &Program,
    symbol: SymbolId,
    offset: i64,
    unwritten: Option<&[u8]>,
    target: &mut SymbolId,
    mut addend: Option<&mut i64>,
) -> Result<bool, BadAlloc> {
    if !constant_contents(program, symbol, unwritten) || offset < 0 {
        return Ok(false);
    }
    let g = &program.globals[program.symbols[symbol as usize].detail as usize];
    if g.init == GlobalInit::Address {
        if offset != 0
            || (g.addend != 0 && addend.is_none())
            || g.address as usize >= program.symbols.len()
        {
            return Ok(false);
        }
        *target = g.address;
        if let Some(addend) = addend {
            *addend = g.addend;
        }
        return Ok(true);
    }
    if g.init != GlobalInit::Data {
        return Ok(false);
    }
    let want = offset as u64;
    let mut at = 0u64;
    let mut i = seek_data_item(program, g, want, &mut at)?;
    while i < g.item_count && at <= want {
        let item = &program.data_items[g.first_item.wrapping_add(i) as usize];
        i = i.wrapping_add(1);
        if item.kind == DataItemKind::Zero {
            at = at.wrapping_add(item.amount as u64);
            continue;
        }
        let t = if item.has_address() {
            program.pointer_type()
        } else {
            item.r#type
        };
        let bytes = storage_bytes(t);
        at = data_item_start(at, item.placement_alignment(t));
        if want == at {
            if !item.has_address()
                || (item.amount != 0 && addend.is_none())
                || item.address as usize >= program.symbols.len()
            {
                return Ok(false);
            }
            *target = item.address;
            if let Some(addend) = addend.as_deref_mut() {
                *addend = item.amount;
            }
            return Ok(true);
        }
        at = at.wrapping_add(bytes);
    }
    Ok(false)
}
fn item_bytes_known(item: &DataItem) -> bool {
    if item.kind != DataItemKind::Scalar {
        return false;
    }
    if item.constant.kind == ValueKind::Integer {
        return item.r#type.is_integer() || item.r#type.is_pointer();
    }
    item.constant.kind == ValueKind::Float && item.constant.float_kind == item.r#type.kind()
}
pub fn read_readonly_scalar(
    program: &Program,
    symbol: SymbolId,
    offset: i64,
    r#type: Type,
    out: &mut Constant,
    unwritten: Option<&[u8]>,
) -> Result<bool, BadAlloc> {
    let s = &program.symbols[symbol as usize];
    let floating = r#type.kind() == TypeKind::F32 || r#type.kind() == TypeKind::F64;
    if !constant_contents(program, symbol, unwritten)
        || !(r#type.is_integer() || floating)
        || offset < 0
    {
        return Ok(false);
    }
    let g = &program.globals[s.detail as usize];
    let want = offset as u64;
    let size = storage_bytes(r#type);
    out.kind = if floating {
        ValueKind::Float
    } else {
        ValueKind::Integer
    };
    out.float_kind = if floating {
        r#type.kind()
    } else {
        TypeKind::Void
    };
    out.bits = Literal { low: 0, high: 0 };
    if g.init == GlobalInit::Zero {
        return Ok(true);
    }
    if g.init == GlobalInit::Constant {
        if !g.typed
            || want != 0
            || storage_bytes(g.r#type) != size
            || g.constant.kind != out.kind
            || (if floating {
                g.constant.float_kind != r#type.kind()
            } else {
                !g.r#type.is_integer()
            })
        {
            return Ok(false);
        }
        out.bits = g.constant.bits;
        return Ok(true);
    }
    if g.init != GlobalInit::Data || size == 0 || size > 16 {
        return Ok(false);
    }
    let mut bytes_of = [0u8; 16];
    let mut covered = 0u32;
    let mut at = 0u64;
    let mut i = seek_data_item(program, g, want, &mut at)?;
    while i < g.item_count && at < want.wrapping_add(size) {
        let item = &program.data_items[g.first_item.wrapping_add(i) as usize];
        i = i.wrapping_add(1);
        if item.kind == DataItemKind::Zero {
            let end = at.wrapping_add(item.amount as u64);
            let mut b = if at > want { at } else { want };
            while b < end && b < want.wrapping_add(size) {
                covered = covered.wrapping_add(1);
                b = b.wrapping_add(1);
            }
            at = end;
            continue;
        }
        let t = if item.has_address() {
            program.pointer_type()
        } else {
            item.r#type
        };
        let bytes = storage_bytes(t);
        at = data_item_start(at, item.placement_alignment(t));
        if want < at.wrapping_add(bytes) && want.wrapping_add(size) > at {
            if !item_bytes_known(item) || t.is_pointer() {
                return Ok(false);
            }
            let mut b = if at > want { at } else { want };
            while b < at.wrapping_add(bytes) && b < want.wrapping_add(size) {
                let k = b.wrapping_sub(at);
                let word = if k < 8 {
                    item.constant.bits.low
                } else {
                    item.constant.bits.high
                };
                bytes_of[b.wrapping_sub(want) as usize] = (word >> (8 * (k % 8))) as u8;
                covered = covered.wrapping_add(1);
                b = b.wrapping_add(1);
            }
        }
        at = at.wrapping_add(bytes);
    }
    if covered as u64 != size {
        return Ok(false);
    }
    for b in 0..size {
        let word = if b < 8 {
            &mut out.bits.low
        } else {
            &mut out.bits.high
        };
        *word |= (bytes_of[b as usize] as u64) << (8 * (b % 8));
    }
    Ok(true)
}
pub fn instruction_count(body: &FunctionBody) -> u64 {
    let instructions = InstructionWindow::new(body);
    let mut count = 0u64;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            count = count.wrapping_add(1);
            i = inst.next;
        }
    }
    count
}

#[cfg(test)]
#[path = "dominance/propagation_user_columns.rs"]
mod propagation_user_columns;

/// A linked order validated as it was collected from this exact table.
/// The ID storage is the caller's original scratch. No reference or
/// copied instruction is inserted, and a failed append leaves the
/// previous prefix in the vector.
pub struct InstructionOrder<'body, 'ids> {
    table: &'body [Instruction],
    ids: &'ids [InstId],
}

impl<'body> InstructionWindow<'body> {
    #[inline(always)]
    pub fn collect_order<'ids>(
        self,
        mut id: InstId,
        scratch: &'ids mut Vec<InstId>,
    ) -> Result<InstructionOrder<'body, 'ids>, BadAlloc> {
        scratch.clear();
        while let Some(inst) = self.link(id) {
            crate::compat::cpp_try!(crate::compat::vector::push(scratch, id));
            id = inst.next;
        }
        Ok(InstructionOrder {
            table: self.as_slice(),
            ids: scratch,
        })
    }
}

impl<'body, 'ids> InstructionOrder<'body, 'ids> {
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    #[inline(always)]
    pub fn items(
        self,
    ) -> impl DoubleEndedIterator<Item = (InstId, &'body Instruction)>
    + ExactSizeIterator
    + use<'body, 'ids> {
        let table = self.table;
        self.ids.iter().map(move |&id| (id, &table[id as usize]))
    }
}

/// A paired read of the current linked instruction and its move mark.
/// Unlinking only changes link fields, so it can't change either extent.
pub(super) struct MarkedInstructions<'a> {
    body: &'a mut FunctionBody,
    marks: &'a [u8],
    count: usize,
}

impl<'a> MarkedInstructions<'a> {
    #[inline(always)]
    pub(super) fn new(body: &'a mut FunctionBody, marks: &'a [u8]) -> Self {
        let count = body.instructions.len().min(marks.len()).min(kNoId as usize);
        Self { body, marks, count }
    }

    #[inline(always)]
    pub(super) fn block(&mut self, block: BlockId) -> MarkedBlock<'_, 'a> {
        let current = self.body.blocks[block as usize].first;
        MarkedBlock {
            table: self,
            block,
            prev: kNoId,
            current,
        }
    }
}

pub(super) struct MarkedBlock<'walk, 'body> {
    table: &'walk mut MarkedInstructions<'body>,
    block: BlockId,
    prev: InstId,
    current: InstId,
}

impl<'walk, 'body> MarkedBlock<'walk, 'body> {
    #[inline(always)]
    pub(super) fn link(&mut self) -> Option<MarkedLink<'_, 'walk, 'body>> {
        let index = self.current as usize;
        let table = &self.table;
        if index >= table.count {
            debug_assert!(self.current == kNoId, "invalid instruction link");
            return None;
        }
        let next = table.body.instructions[index].next;
        let mark = table.marks[index];
        Some(MarkedLink {
            walk: self,
            next,
            mark,
        })
    }
}

pub(super) struct MarkedLink<'step, 'walk, 'body> {
    walk: &'step mut MarkedBlock<'walk, 'body>,
    next: InstId,
    mark: u8,
}

impl MarkedLink<'_, '_, '_> {
    #[inline(always)]
    pub(super) fn marked(&self) -> bool {
        self.mark != 0
    }

    #[inline(always)]
    pub(super) fn keep(self) {
        self.walk.prev = self.walk.current;
        self.walk.current = self.next;
    }

    #[inline(always)]
    pub(super) fn unlink(self) {
        // block was admitted by the original first-instruction load, current
        // by link, and prev is either the sentinel or a previously kept link.
        let walk = self.walk;
        unlink_after(walk.table.body, walk.block, walk.prev, walk.current);
        walk.current = self.next;
    }
}

/// The four columns published together by completed CFG construction.
pub(super) struct DominanceColumns<'a> {
    quad: AlignedQuad<'a, u32>,
}

#[derive(Clone, Copy)]
pub(super) struct DominanceRow<'a> {
    row: AlignedQuadRow<'a, u32>,
}

impl<'a> DominanceColumns<'a> {
    #[inline(always)]
    pub(super) fn pair(&self, a: BlockId, b: BlockId) -> (DominanceRow<'a>, DominanceRow<'a>) {
        let (ra, rb) = self.quad.pair_rows(a, b);
        (DominanceRow { row: ra }, DominanceRow { row: rb })
    }
}

impl DominanceRow<'_> {
    #[inline(always)]
    pub(super) fn start(&self) -> u32 {
        self.row.c0()
    }

    #[inline(always)]
    pub(super) fn end(&self) -> u32 {
        self.row.c1()
    }

    #[inline(always)]
    pub(super) fn rpo(&self) -> u32 {
        self.row.c2()
    }

    #[inline(always)]
    pub(super) fn parent(&self) -> BlockId {
        self.row.c3()
    }
}

impl Cfg {
    #[inline(always)]
    pub(super) fn dominance_columns(&self) -> Option<DominanceColumns<'_>> {
        if self.rpo.is_empty() {
            return None;
        }
        let count = self.block_count as usize;
        assert!(
            self.dom_in.len() >= count
                && self.dom_out.len() >= count
                && self.rpo_index.len() >= count
                && self.idom.len() >= count,
            "incomplete cfg"
        );
        Some(DominanceColumns {
            quad: AlignedQuad::new(
                count,
                &self.dom_in,
                &self.dom_out,
                &self.rpo_index,
                &self.idom,
            ),
        })
    }
}

#[cfg(test)]
#[path = "dominance/sinking_loans.rs"]
mod sinking_loans;

#[path = "dominance/propagation.rs"]
mod propagation;
pub use propagation::{
    accessed_pointer, append_block, append_instruction, append_operands, append_temp, compact_body,
    constant_contents, count_uses, insert_after, integer_value, literal_value, literal_value_in,
    materialize_call_target, phi_incoming, phi_input, previous_in_block, remove_phi_incoming,
    rename_phi_incoming, rename_phi_successors, replace_all_uses, unlink_after,
};
pub(super) use propagation::{copy_argument_facts, count_uses_and_map, with_propagation_users};
use propagation::{explicit_name_block, explicit_name_slot, explicit_name_temp};
