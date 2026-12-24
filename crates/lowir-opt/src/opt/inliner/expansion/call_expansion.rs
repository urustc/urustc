use super::*;
use crate::eh_regions_cpp::never_unwinds;
#[cold]
#[inline(never)]
pub(super) fn fold_high_products(
    body: &FunctionBody,
    high_products: &[InstId],
    folded: &mut Vec<u8>,
    cost: &mut u32,
) -> Result<(), BadAlloc> {
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| -> Result<(), BadAlloc> {
            let blocks = blks.slice(&body.blocks);
            let instrs = insts.slice(&body.instructions);
            let temps_s = tmps.slice(&body.temps);
            let layout = blks.validate_slice(&body.layout);
            let mut uses = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut uses, tmps.len(), 0u32));
            let mut uses_d = tmps.slice_mut(&mut uses);
            for &b in layout {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instrs[id];
                    let Ok(()) = for_each_operand_const(body, inst, |v| {
                        if v.is(ValueKind::Temp)
                            && let Some(t) = tmps.get(v.index)
                        {
                            let count = &mut uses_d[t];
                            *count = count.wrapping_add(1);
                        }
                        Ok::<(), std::convert::Infallible>(())
                    });
                    i = inst.next;
                }
            }
            let uses_r = uses_d.into_shared();
            if folded.is_empty() {
                crate::compat::cpp_try!(vector::assign(folded, tmps.len(), 0u8));
            }
            let mut folded_d = tmps.slice_mut(folded);
            for &i_raw in high_products {
                let i = insts.expect(i_raw);
                let shift_id = insts.expect(temps_s[tmps.expect(instrs[i].ops[0].index)].def);
                let shift = &instrs[shift_id];
                let prod_id = insts.expect(high_product(body, i_raw));
                let product = &instrs[prod_id];
                let shift_res = tmps.expect(shift.result);
                let prod_res = tmps.expect(product.result);
                if uses_r[shift_res] != 1 || uses_r[prod_res] != 1 {
                    continue;
                }
                let mut saved =
                    crate::compat::cpp_try!(native_inline_instruction_cost(body, shift))
                        .wrapping_add(crate::compat::cpp_try!(native_inline_instruction_cost(
                            body, product
                        )))
                        .wrapping_sub(kHighProductCost);
                folded_d[shift_res] = 1;
                folded_d[prod_res] = 2;
                for k in 0..2 {
                    if product.ops[k].is(ValueKind::Temp) {
                        let op_t = tmps.expect(product.ops[k].index);
                        if uses_r[op_t] == 1 {
                            let def = insts.expect(temps_s[op_t].def);
                            saved = saved.wrapping_add(crate::compat::cpp_try!(
                                native_inline_instruction_cost(body, &instrs[def])
                            ));
                            folded_d[op_t] = 1;
                        }
                    }
                }
                *cost = cost.wrapping_sub(saved);
            }
            Ok(())
        },
    )
}
// The walk runs out of line so its cursor and operand tests keep
// registers of their own, apart from the many facts live in shape_of.
#[inline(never)]
pub(super) fn mark_uses<'b, 'i, 't>(
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    body: &FunctionBody,
    layout: &[ValidIdx<'b>],
    blocks: DenseSlice<'b, '_, Block>,
    instrs: DenseSlice<'i, '_, Instruction>,
    folded_d: &mut DenseSliceMut<'t, '_, u8>,
) {
    for &b in layout {
        let mut i = blocks[b].first;
        while let Some(id) = insts.next_link(i) {
            let inst = &instrs[id];
            let Ok(()) = for_each_operand_const(
                body,
                inst,
                #[inline(always)]
                |v| {
                    if !v.is(ValueKind::Temp) {
                        return Ok::<(), std::convert::Infallible>(());
                    }
                    if let Some(t) = tmps.get(v.index) {
                        let mark = &mut folded_d[t];
                        if *mark == 0 {
                            return Ok(());
                        }
                        let address = (inst.op == Opcode::Load && *v == inst.ops[0])
                            || (inst.op == Opcode::Store && *v == inst.ops[1] && *v != inst.ops[0]);
                        *mark = if address && *mark == 1 { 2 } else { 3 };
                    }
                    Ok(())
                },
            );
            i = inst.next;
        }
    }
}
fn indirect_call_parameter(body: &FunctionBody, mut v: Value) -> Option<u32> {
    let mut loaded = false;
    for _ in 0..12 {
        if !v.is(ValueKind::Temp) {
            return None;
        }
        if v.index < body.parameter_count {
            return (v.index < 64).then_some(v.index);
        }
        let def = body.temps[v.index as usize].def;
        if def == kNoId {
            return None;
        }
        let inst = &body.instructions[def as usize];
        match inst.op {
            Opcode::Copy | Opcode::Addr => v = inst.ops[0],
            Opcode::Convert
                if inst.r#type.is_pointer()
                    || (ConvertOp(inst.sub) == ConvertOp::Trunc
                        && storage_bytes(inst.r#type) == 8
                        && convert_source_type(inst).kind() == TypeKind::I128) =>
            {
                v = inst.ops[0];
            }
            Opcode::Binary
                if BinaryOp(inst.sub) == BinaryOp::UShr
                    && inst.r#type.kind() == TypeKind::I128
                    && inst.ops[1].is(ValueKind::Integer)
                    && body.literals[inst.ops[1].index as usize].low == 64
                    && body.literals[inst.ops[1].index as usize].high == 0 =>
            {
                v = inst.ops[0];
            }
            Opcode::Index if inst.ops[1].is(ValueKind::Integer) => v = inst.ops[0],
            Opcode::Load if !loaded => {
                loaded = true;
                v = inst.ops[0];
            }
            _ => return None,
        }
    }
    None
}

fn inline_instruction_cost(
    wasm: bool,
    body: &FunctionBody,
    inst: &Instruction,
) -> Result<u32, BadAlloc> {
    if wasm {
        wasm_inline_instruction_cost(body, inst)
    } else {
        native_inline_instruction_cost(body, inst)
    }
}
pub(super) fn shape_of<const SOURCE_REQUIRED: bool>(
    program: &Program,
    symbol: SymbolId,
    nounwind: &[u8],
    graph: Option<&CallGraph>,
) -> Result<Shape, BadAlloc> {
    let mut shape = Shape::default();
    let component = graph.map_or(kNoId, |g| g.component[g.function_of(symbol) as usize]);
    let function = &program.functions[program.symbols[symbol as usize].detail as usize];
    let body = program.body_of(symbol);
    let body = &*body.expect("an inline shape has a live body");
    let sig = &program.signatures[function.signature as usize];
    shape.r#unsafe = body.layout.is_empty() || !body.code_labels.is_empty();
    shape.constant_body = !SOURCE_REQUIRED && body.layout.len() == 1 && body.parameter_count <= 64;
    let mut unwinding = false;
    let mut unguarded = false;
    let mut has_predictions = false;
    let mut same_result = !SOURCE_REQUIRED && sig.result.is_integer();
    let mut address_candidates = Vec::new();
    let mut high_products = Vec::new();
    let wasm = is_wasm(program.target);
    IndexSpace::with4(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        body.literals.len(),
        |blks, insts, tmps, lits| -> Result<Shape, BadAlloc> {
            let blocks = blks.slice(&body.blocks);
            let instrs = insts.slice(&body.instructions);
            let temps_s = tmps.slice(&body.temps);
            let lits_s = lits.slice(&body.literals);
            let layout = blks.validate_slice(&body.layout);
            // The walks below run only for a nonempty layout, whose first block this is.
            let entry = layout.first().map_or(OptIdx::NONE, |&b| b.opt());
            let mut address_candidates_b = tmps.bounded_vec(&mut address_candidates);
            let mut result_literal = OptIdx::NONE;
            for &b in layout {
                shape.blocks = shape.blocks.wrapping_add(1);
                let mut guard = false;
                let head = blocks[b].first;
                let mut i = head;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instrs[id];
                    shape.size = shape.size.wrapping_add(1);
                    if !SOURCE_REQUIRED
                        && !wasm
                        && let Some(res) = tmps.next_link(inst.result)
                    {
                        let mut candidate =
                            inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot);
                        if inst.op == Opcode::Index
                            && inst.ops[1].is(ValueKind::Integer)
                            && (inst.ops[0].is(ValueKind::Slot)
                                || (inst.ops[0].is(ValueKind::Temp)
                                    && temps_s[tmps.expect(inst.ops[0].index)].r#type.is_pointer()))
                        {
                            let k = lits_s[lits.expect(inst.ops[1].index)].low as i64;
                            let n = storage_bytes(inst.r#type);
                            candidate = n <= 1024 && (-(1i64 << 20)..=(1i64 << 20)).contains(&k);
                        }
                        if candidate {
                            crate::compat::cpp_try!(address_candidates_b.push(res));
                        }
                    }
                    if !SOURCE_REQUIRED
                        && !wasm
                        && inst.op == Opcode::Convert
                        && ConvertOp(inst.sub) == ConvertOp::Trunc
                        && inst.r#type.kind() == TypeKind::I64
                        && convert_source_type(inst).kind() == TypeKind::I128
                        && high_product(body, id.raw()) != kNoId
                    {
                        crate::compat::cpp_try!(vector::push(&mut high_products, id.raw()));
                    }
                    has_predictions = has_predictions
                        || (inst.op == Opcode::Branch && inst.sub != BranchPrediction::None.0);
                    if shape.constant_body {
                        match inst.op {
                            Opcode::Const
                            | Opcode::Copy
                            | Opcode::Unary
                            | Opcode::Binary
                            | Opcode::Compare
                            | Opcode::Convert
                            | Opcode::Select
                            | Opcode::Return => {}
                            _ => shape.constant_body = false,
                        }
                        if shape.constant_body {
                            let Ok(()) = for_each_operand_const(body, inst, |v| {
                                if v.is(ValueKind::Slot) {
                                    shape.constant_body = false;
                                }
                                if v.is(ValueKind::Temp) && v.index < body.parameter_count {
                                    shape.constant_parameters |= 1u64 << v.index;
                                }
                                Ok::<(), std::convert::Infallible>(())
                            });
                        }
                    }
                    if !SOURCE_REQUIRED {
                        let cost =
                            crate::compat::cpp_try!(inline_instruction_cost(wasm, body, inst));
                        if cost == u32::MAX {
                            shape.unpriced = shape.unpriced.wrapping_add(1);
                            shape.atomics = shape
                                .atomics
                                .wrapping_add(u32::from(!wasm && atomic_step(inst.op)));
                        } else {
                            shape.cost = shape.cost.wrapping_add(cost);
                        }
                    }
                    shape.eh = shape.eh || is_eh_instruction(inst.op);
                    let catching = inst.op == Opcode::EhCatch
                        || inst.op == Opcode::EhFilter
                        || inst.op == Opcode::EhCatchAll
                        || inst.op == Opcode::ExceptionSelector
                        || inst.op == Opcode::Exception
                        || inst.op == Opcode::Throw;
                    if catching && i == head {
                        guard = guard_landing(program, body, b.raw());
                    }
                    unguarded = unguarded || (catching && !guard);
                    shape.catches = shape.catches || catching;
                    if inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Symbol) {
                        let nonlocal = program.nonlocal_function(inst.ops[0].index);
                        shape.r#unsafe = shape.r#unsafe
                            || nonlocal == NonlocalFunction::Setjmp
                            || nonlocal == NonlocalFunction::ReturnsTwice;
                    } else if !SOURCE_REQUIRED
                        && inst.op == Opcode::Call
                        && inst.ops[0].is(ValueKind::Temp)
                        && let Some(param) = indirect_call_parameter(body, inst.ops[0])
                    {
                        shape.devirt_params |= 1u64 << param;
                    }
                    shape.call = shape.call || inst.op == Opcode::Call;
                    shape.calls = shape.calls.wrapping_add(u32::from(inst.op == Opcode::Call));
                    if let Some(graph) = graph
                        && inst.op == Opcode::Call
                        && inst.ops[0].is(ValueKind::Symbol)
                    {
                        let target = graph.function_of(inst.ops[0].index);
                        shape.self_calls = shape
                            .self_calls
                            .wrapping_add(u32::from(inst.ops[0].index == symbol));
                        shape.component_calls = shape.component_calls.wrapping_add(u32::from(
                            target != kNoId && graph.component[target as usize] == component,
                        ));
                    }
                    shape.returns = shape
                        .returns
                        .wrapping_add(u32::from(inst.op == Opcode::Return));
                    if inst.op == Opcode::Return && same_result {
                        let value = inst.ops[0];
                        if value.kind != ValueKind::Integer {
                            same_result = false;
                        } else {
                            let next_lit = lits.expect(value.index);
                            if let Some(prev_lit) = result_literal.get() {
                                let first = &lits_s[prev_lit];
                                let next = &lits_s[next_lit];
                                same_result = first.low == next.low && first.high == next.high;
                            }
                            result_literal = next_lit.opt();
                        }
                    }
                    unwinding = unwinding
                        || (!SOURCE_REQUIRED
                            && (may_unwind(program, inst)
                                && !(inst.op == Opcode::Call
                                    && inst.ops[0].is(ValueKind::Symbol)
                                    && never_unwinds(program, nounwind, inst.ops[0].index))));
                    if inst.op == Opcode::VaStart
                        || inst.op == Opcode::VaArg
                        || (!SOURCE_REQUIRED && is_stack_instruction(inst.op))
                        || (b.raw() == entry.raw() && inst.op == Opcode::Phi)
                    {
                        shape.r#unsafe = true;
                    }
                    i = inst.next;
                }
            }
            let folded = price_folded_operands(
                body,
                &mut shape,
                (blocks, layout),
                (insts, instrs),
                tmps,
                address_candidates_b.as_slice(),
                &high_products,
            )?;
            let folded_d = (!folded.is_empty()).then(|| tmps.slice(&folded));
            let priced_instruction = |inst: &Instruction| {
                let mark = if let Some(folded_d) = folded_d
                    && let Some(res) = tmps.next_link(inst.result)
                {
                    folded_d[res]
                } else {
                    0
                };
                if mark == 1 {
                    Ok(0)
                } else if mark == 2 {
                    Ok(kHighProductCost)
                } else {
                    inline_instruction_cost(wasm, body, inst)
                }
            };
            if shape.returns > 1 {
                shape.cost = shape
                    .cost
                    .wrapping_add(2u32.wrapping_mul(shape.returns - 1));
            }
            shape.constant_result = same_result && shape.returns != 0;
            shape.unwinds =
                unwinding && sig.boundary.unwind != CUM_NO && nounwind[symbol as usize] == 0;
            shape.guarded = shape.catches && !unguarded;
            shape.hot = shape.size;
            shape.hot_cost = shape.cost;
            shape.hot_unpriced = shape.unpriced;
            shape.hot_call = shape.call;
            if SOURCE_REQUIRED {
                return Ok(shape);
            }
            price_inline_regions(
                program,
                body,
                shape,
                (blks, blocks, entry),
                (insts, instrs),
                (tmps, temps_s),
                (has_predictions, priced_instruction),
            )
        },
    )
}

fn price_folded_operands<'b, 'i, 't>(
    body: &FunctionBody,
    shape: &mut Shape,
    (blocks, layout): (DenseSlice<'b, '_, Block>, &[ValidIdx<'b>]),
    (insts, instrs): (IndexSpace<'i>, DenseSlice<'i, '_, Instruction>),
    tmps: IndexSpace<'t>,
    address_candidates: &[ValidIdx<'t>],
    high_products: &[InstId],
) -> Result<Vec<u8>, BadAlloc> {
    let mut folded = Vec::new();
    if !address_candidates.is_empty() {
        crate::compat::cpp_try!(vector::assign(&mut folded, tmps.len(), 0u8));
        let mut folded_d = tmps.slice_mut(&mut folded);
        for &t in address_candidates {
            folded_d[t] = 1;
        }
        mark_uses(insts, tmps, body, layout, blocks, instrs, &mut folded_d);
        for &t in address_candidates {
            let is_folded = u8::from(folded_d[t] == 2);
            folded_d[t] = is_folded;
            shape.cost = shape.cost.wrapping_sub(u32::from(is_folded));
        }
    }
    if !high_products.is_empty() {
        crate::compat::cpp_try!(fold_high_products(
            body,
            high_products,
            &mut folded,
            &mut shape.cost
        ));
    }

    Ok(folded)
}

fn price_inline_regions<'b, 'i, 't>(
    program: &Program,
    body: &FunctionBody,
    mut shape: Shape,
    (blks, blocks, entry): (IndexSpace<'b>, DenseSlice<'b, '_, Block>, OptIdx<'b>),
    (insts, instrs): (IndexSpace<'i>, DenseSlice<'i, '_, Instruction>),
    (tmps, temps_s): (IndexSpace<'t>, DenseSlice<'t, '_, Temp>),
    (has_predictions, priced_instruction): (
        bool,
        impl Fn(&Instruction) -> Result<u32, BadAlloc> + Copy,
    ),
) -> Result<Shape, BadAlloc> {
    let mut cheap = 0u32;
    if shape.blocks > 1 {
        let entry_b = entry.expect_valid();
        crate::compat::cpp_try!(SHAPE_CFG.with(|cell| -> Result<(), BadAlloc> {
            let mut scratch = cell.borrow_mut();
            let cfg = get_cfg_slot(&mut scratch, 0);
            crate::compat::cpp_try!(build_cfg_light(program, body, cfg));
            let cfg = &*cfg;
            let block_count = cfg.block_count as usize;
            let flags = blks.slice(&cfg.flags);
            let rpo_index = blks.slice(&cfg.rpo_index);
            let rpo = cfg.rpo.bind(blks);
            let succs = cfg.succ.bind(blks, blks);
            let preds = cfg.pred.bind(blks, blks);
            for &b in rpo {
                if shape.r#loop {
                    break;
                }
                let rb = rpo_index[b];
                for &s in succs.row(b) {
                    if flags[s] & BF_REACHABLE != 0 && rpo_index[s] <= rb {
                        shape.r#loop = true;
                        break;
                    }
                }
            }
            let mut cold_vec = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut cold_vec, block_count, 0u8));
            {
                let mut cold = blks.slice_mut(&mut cold_vec);
                for (r_idx, &b) in rpo.iter().enumerate().rev() {
                    let r = r_idx as u32;
                    let mut ends = false;
                    let first = blocks[b].first;
                    let mut i = first;
                    while !ends {
                        let Some(id) = insts.next_link(i) else {
                            break;
                        };
                        let inst = &instrs[id];
                        ends = program.rare_call(inst);
                        i = inst.next;
                    }
                    let s_row = succs.row(b);
                    let mut all = !s_row.is_empty();
                    for &s in s_row {
                        all = all && cold[s] != 0 && rpo_index[s] > r;
                    }
                    let cold_block = u8::from((ends || all) && b != entry_b);
                    cold[b] = cold_block;
                    if cold_block != 0 {
                        let mut i = first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &instrs[id];
                            shape.hot = shape.hot.wrapping_sub(1);
                            let cost = crate::compat::cpp_try!(priced_instruction(inst));
                            if cost == u32::MAX {
                                shape.hot_unpriced = shape.hot_unpriced.wrapping_sub(1);
                            } else {
                                shape.hot_cost = shape.hot_cost.wrapping_sub(cost);
                            }
                            i = inst.next;
                        }
                    }
                }
            }
            let cold = blks.slice(&cold_vec);
            let mut rare_vec = Vec::new();
            if has_predictions {
                crate::compat::cpp_try!(vector::assign_copy(&mut rare_vec, &cold_vec));
                let mut rare = blks.slice_mut(&mut rare_vec);
                for &b in rpo {
                    if b == entry_b {
                        continue;
                    }
                    let p_row = preds.row(b);
                    let rb = rpo_index[b];
                    let mut inherited = !p_row.is_empty();
                    for &p in p_row {
                        if rare[p] == 0 || rpo_index[p] >= rb {
                            inherited = false;
                            break;
                        }
                    }
                    if inherited {
                        rare[b] = 1;
                    }
                    if p_row.len() == 1 {
                        let from = p_row[0];
                        if let Some(last) = insts.next_link(blocks[from].last) {
                            let branch = &instrs[last];
                            if branch.op == Opcode::Branch
                                && branch.ops[1].index != branch.ops[2].index
                            {
                                let prediction = BranchPrediction(branch.sub);
                                if (prediction == BranchPrediction::Unlikely
                                    && branch.ops[1].index == b.raw())
                                    || (prediction == BranchPrediction::Likely
                                        && branch.ops[2].index == b.raw())
                                {
                                    rare[b] = 1;
                                }
                            }
                        }
                    }
                    if rare[b] != 0 && cold[b] == 0 {
                        let mut cost = 0u32;
                        let mut i = blocks[b].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &instrs[id];
                            let part = crate::compat::cpp_try!(priced_instruction(inst));
                            if part != u32::MAX {
                                cost = cost.wrapping_add(part);
                            }
                            i = inst.next;
                        }
                        shape.hot_cost = shape.hot_cost.wrapping_sub(
                            cost.wrapping_sub(cost / 4 + u32::from(!cost.is_multiple_of(4))),
                        );
                    }
                }
            }
            let rare_d = (!rare_vec.is_empty()).then(|| blks.slice(&rare_vec));
            crate::compat::cpp_try!(summarize_entry_cost(
                blks,
                insts,
                tmps,
                body,
                entry_b,
                blocks,
                instrs,
                temps_s,
                succs,
                preds,
                rpo,
                cold,
                rare_d,
                priced_instruction,
                &mut shape.entry_cost
            ));
            shape.hot_call = false;
            for &b in rpo {
                if cold[b] != 0 {
                    continue;
                }
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instrs[id];
                    cheap =
                        cheap.wrapping_add(u32::from(!shape.eh && cheap_shape_instruction(inst)));
                    shape.hot_call = shape.hot_call || inst.op == Opcode::Call;
                    shape.allocates = shape.allocates
                        || (inst.op == Opcode::Call
                            && inst.ops[0].is(ValueKind::Symbol)
                            && program.symbols[inst.ops[0].index as usize]
                                .metadata
                                .facts
                                .role
                                == SR_ALLOCATE_MEMORY);
                    i = inst.next;
                }
            }
            let mut region_vec = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut region_vec, block_count, 0u8));
            let mut region = blks.slice_mut(&mut region_vec);
            let mut work_vec = Vec::new();
            let mut work = blks.bounded_vec(&mut work_vec);
            let calls = |b| {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instrs[id];
                    if inst.op == Opcode::Call {
                        return true;
                    }
                    i = inst.next;
                }
                false
            };
            if !calls(entry_b) {
                region[entry_b] = 1;
                crate::compat::cpp_try!(work.push(entry_b));
            }
            while let Some(b) = work.pop() {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instrs[id];
                    shape.fast_return = shape.fast_return || inst.op == Opcode::Return;
                    i = inst.next;
                }
                for &s in succs.row(b) {
                    if region[s] == 0 && flags[s] & BF_REACHABLE != 0 && !calls(s) {
                        region[s] = 1;
                        crate::compat::cpp_try!(work.push(s));
                    }
                }
            }
            Ok(())
        }));
    }
    if shape.blocks == 1
        && let Some(entry_b) = entry.get()
    {
        let mut i = blocks[entry_b].first;
        while let Some(id) = insts.next_link(i) {
            let inst = &instrs[id];
            cheap = cheap.wrapping_add(u32::from(!shape.eh && cheap_shape_instruction(inst)));
            i = inst.next;
        }
    }
    if !shape.eh && !shape.hot_call {
        shape.hot = shape.hot.wrapping_sub(cheap / 2);
    }
    Ok(shape)
}

pub(super) fn result_copy(
    cb: &FunctionBody,
    cont: BlockId,
    result: TempId,
    r#type: Type,
) -> InstId {
    let first = cb.blocks[cont as usize].first;
    if first == kNoId {
        return kNoId;
    }
    let copy = &cb.instructions[first as usize];
    if copy.op != Opcode::CopyObject
        || (copy.flags & IF_VOLATILE.0) != 0
        || copy.ops[0] != Value::temp(result)
        || copy.ops[1] == Value::temp(result)
        || copy.immediate != r#type.bytes() as i64
    {
        return kNoId;
    }
    let mut uses = 0u32;
    for inst in &cb.instructions {
        for_each_operand_const(cb, inst, |v| {
            uses = uses.wrapping_add(u32::from(*v == Value::temp(result)));
            Ok::<(), BadAlloc>(())
        })
        .expect("infallible operand count");
    }
    if uses == 1 { first } else { kNoId }
}
// Closure state is passed through temporary reborrows, preserving C++'s shared
// block/previous cursor without retaining an exclusive body borrow across emits.
pub(super) fn merge_wide_returns(
    body: &mut FunctionBody,
    result: TempId,
    returns: &[(BlockId, Value)],
    cont: BlockId,
) -> Result<bool, BadAlloc> {
    for r in returns {
        if !r.1.is(ValueKind::Temp) && !r.1.is(ValueKind::Integer) && !r.1.is(ValueKind::Slot) {
            return Ok(false);
        }
    }
    let word = Type::scalar(TypeKind::I64);
    let wide = Type::scalar(TypeKind::I128);
    // Separate declarations retain reverse destruction of C++ pairs[2].
    let mut pairs_lo = Vec::new();
    let mut pairs_hi = Vec::new();
    // C++ initializes captured cursors before defining its closures; explicit
    // closure arguments let Rust initialize each cursor at its first use.
    let mut block;
    let mut prev;
    let emit = |body: &mut FunctionBody,
                block: BlockId,
                prev: &mut InstId,
                inst: Instruction|
     -> Result<Value, BadAlloc> {
        let appended = append_instruction(body, inst);
        let id = crate::compat::cpp_try!(appended);
        body.instructions[id as usize].result =
            crate::compat::cpp_try!(append_temp(body, inst.r#type, id));
        insert_after(body, block, *prev, id);
        *prev = id;
        Ok(Value::temp(body.instructions[id as usize].result))
    };
    let convert = |body: &mut FunctionBody,
                   block: BlockId,
                   prev: &mut InstId,
                   op: ConvertOp,
                   to: Type,
                   from: Type,
                   v: Value| {
        let mut inst = make_instruction(Opcode::Convert, to);
        inst.sub = op.0;
        set_convert_source_type(&mut inst, from);
        inst.ops[0] = v;
        emit(body, block, prev, inst)
    };
    let binary = |body: &mut FunctionBody,
                  block: BlockId,
                  prev: &mut InstId,
                  op: BinaryOp,
                  a: Value,
                  b: Value| {
        let mut inst = make_instruction(Opcode::Binary, wide);
        inst.sub = op.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        emit(body, block, prev, inst)
    };
    let shift = crate::compat::cpp_try!(integer_value(body, Literal { low: 64, high: 0 }));
    for r in returns {
        block = r.0;
        prev = previous_in_block(body, block, body.blocks[block as usize].last);
        let mut parts = [Value::none(); 2];
        let mut value = r.1;
        if value.is(ValueKind::Integer) {
            let literal = body.literals[value.index as usize];
            parts[0] =
                crate::compat::cpp_try!(integer_value(body, integer_literal(literal.low as i64)));
            parts[1] =
                crate::compat::cpp_try!(integer_value(body, integer_literal(literal.high as i64)));
        } else {
            if value.is(ValueKind::Slot) {
                let mut load = make_instruction(Opcode::Load, wide);
                load.ops[0] = value;
                value = crate::compat::cpp_try!(emit(body, block, &mut prev, load));
            }
            parts[0] = crate::compat::cpp_try!(convert(
                body,
                block,
                &mut prev,
                ConvertOp::Trunc,
                word,
                wide,
                value
            ));
            let shifted = crate::compat::cpp_try!(binary(
                body,
                block,
                &mut prev,
                BinaryOp::UShr,
                value,
                shift
            ));
            parts[1] = crate::compat::cpp_try!(convert(
                body,
                block,
                &mut prev,
                ConvertOp::Trunc,
                word,
                wide,
                shifted
            ));
        }
        for (half, part_entry) in parts.iter().enumerate() {
            let pairs = if half == 0 {
                &mut pairs_lo
            } else {
                &mut pairs_hi
            };
            crate::compat::cpp_try!(vector::push(pairs, Value::block(block)));
            crate::compat::cpp_try!(vector::push(pairs, *part_entry));
        }
    }
    block = cont;
    prev = kNoId;
    let mut words = [Value::none(); 2];
    for (half, word_entry) in words.iter_mut().enumerate() {
        let pairs = if half == 0 { &pairs_lo } else { &pairs_hi };
        let mut phi = make_instruction(Opcode::Phi, word);
        let appended = append_operands(body, pairs, pairs.len() as u32);
        phi.extra_first = crate::compat::cpp_try!(appended);
        phi.extra_count = pairs.len() as u32;
        *word_entry = crate::compat::cpp_try!(emit(body, block, &mut prev, phi));
    }
    let lo = crate::compat::cpp_try!(convert(
        body,
        block,
        &mut prev,
        ConvertOp::ZExt,
        wide,
        word,
        words[0]
    ));
    let hi = crate::compat::cpp_try!(convert(
        body,
        block,
        &mut prev,
        ConvertOp::ZExt,
        wide,
        word,
        words[1]
    ));
    let mut merged = make_instruction(Opcode::Binary, wide);
    merged.sub = BinaryOp::Or.0;
    merged.ops[0] = lo;
    merged.ops[1] =
        crate::compat::cpp_try!(binary(body, block, &mut prev, BinaryOp::Shl, hi, shift));
    merged.result = result;
    let appended = append_instruction(body, merged);
    let id = crate::compat::cpp_try!(appended);
    body.temps[result as usize].def = id;
    insert_after(body, block, prev, id);
    Ok(true)
}
#[inline(never)]
pub(super) fn merge_returns(
    cb: &mut FunctionBody,
    result: TempId,
    r#type: Type,
    returns: &[(BlockId, Value)],
    repl: &mut Vec<Value>,
) -> Result<(), BadAlloc> {
    let mut same = true;
    for r in returns {
        same = same && r.1 == returns[0].1;
    }
    if repl.len() <= result as usize {
        crate::compat::cpp_try!(vector::resize(repl, cb.temps.len(), Value::none()));
    }
    if same {
        repl[result as usize] = returns[0].1;
        return Ok(());
    }
    let cont = cb.instructions[cb.blocks[returns[0].0 as usize].last as usize].ops[0].index;
    if r#type.kind() == TypeKind::I128
        && crate::compat::cpp_try!(merge_wide_returns(cb, result, returns, cont))
    {
        return Ok(());
    }
    let into = if r#type.is_object() {
        result_copy(cb, cont, result, r#type)
    } else {
        kNoId
    };
    let merge = cb.slots.len() as SlotId;
    if into == kNoId {
        crate::compat::cpp_try!(vector::push(
            &mut cb.slots,
            Slot {
                name: 0,
                kind: if r#type.is_object() {
                    SlotKind::Retmergeobj
                } else {
                    SlotKind::Retmerge
                },
                reserved: 0,
                index: 0,
                r#type,
            },
        ));
    }
    for r in returns {
        let jump = cb.blocks[r.0 as usize].last;
        let before = previous_in_block(cb, r.0, jump);
        let at = before;
        if r#type.is_object() && into != kNoId {
            let mut copy = cb.instructions[into as usize];
            copy.ops[0] = r.1;
            copy.next = kNoId;
            let id = crate::compat::cpp_try!(append_instruction(cb, copy));
            insert_after(cb, r.0, at, id);
        } else if r#type.is_object() {
            let mut addr = make_instruction(Opcode::Addr, cb.pointer_type());
            addr.ops[0] = Value::slot(merge);
            let a = crate::compat::cpp_try!(append_instruction(cb, addr));
            cb.instructions[a as usize].result =
                crate::compat::cpp_try!(append_temp(cb, cb.pointer_type(), a,));
            insert_after(cb, r.0, at, a);
            let mut copy = make_instruction(Opcode::CopyObject, Type::scalar(TypeKind::Void));
            copy.ops[0] = r.1;
            copy.ops[1] = Value::temp(cb.instructions[a as usize].result);
            copy.immediate = r#type.bytes() as i64;
            copy.sub = r#type.align_log2() as u8;
            let c = crate::compat::cpp_try!(append_instruction(cb, copy));
            insert_after(cb, r.0, a, c);
        } else {
            let mut store = make_instruction(Opcode::Store, r#type);
            store.ops[0] = r.1;
            store.ops[1] = Value::slot(merge);
            let id = crate::compat::cpp_try!(append_instruction(cb, store));
            insert_after(cb, r.0, at, id);
        }
    }
    if r#type.is_object() {
        if into != kNoId {
            unlink_after(cb, cont, kNoId, into);
        } else {
            repl[result as usize] = Value::slot(merge);
        }
        return Ok(());
    }
    let mut load = make_instruction(Opcode::Load, r#type);
    load.ops[0] = Value::slot(merge);
    load.result = result;
    let l = crate::compat::cpp_try!(append_instruction(cb, load));
    cb.temps[result as usize].def = l;
    insert_after(cb, cont, kNoId, l);
    Ok(())
}
pub(super) fn partial_region(
    kb: &FunctionBody,
    cfg: &Cfg,
    out: &mut PartialCut,
    returns: &mut bool,
) -> Result<(), BadAlloc> {
    let n = cfg.block_count as usize;
    let entry = kb.layout[0];
    crate::compat::cpp_try!(vector::assign(&mut out.copy, n, 0));
    out.cuts = 0;
    out.size = 0;
    *returns = false;
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut work, 1, entry));
    crate::compat::cpp_try!(IndexSpace::with2(
        n,
        kb.instructions.len(),
        |blks, insts| -> Result<(), BadAlloc> {
            let blocks = blks.slice(&kb.blocks);
            let instrs = insts.slice(&kb.instructions);
            let succs = cfg.succ.bind(blks, blks);
            let mut copy = blks.slice_mut(&mut out.copy);
            let mut cut = blks.slice_mut(&mut out.cut);
            copy[blks.expect(entry)] = 1;
            while let Some(b_raw) = work.pop() {
                let b = blks.expect(b_raw);
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instrs[id];
                    out.size = out.size.wrapping_add(1);
                    *returns = *returns || inst.op == Opcode::Return;
                    i = inst.next;
                }
                for &s in succs.row(b) {
                    if copy[s] != 0 || cut[s] == 2 {
                        continue;
                    }
                    if cut[s] != 0 {
                        cut[s] = 2;
                        out.cuts = out.cuts.wrapping_add(1);
                        out.size = out.size.wrapping_add(2);
                        continue;
                    }
                    copy[s] = 1;
                    crate::compat::cpp_try!(vector::push(&mut work, s.raw()));
                }
            }
            Ok(())
        },
    ));
    for c in &mut out.cut {
        *c = u8::from(*c == 2);
    }
    Ok(())
}
// Stop before calls that would reenter the loop or repeat observable effects.
pub(super) fn first_iteration_cut(
    body: &FunctionBody,
    cfg: &Cfg,
    calls: &[u8],
    side: &[u8],
    out: &mut PartialCut,
    cap: u32,
) -> Result<bool, BadAlloc> {
    if calls[body.layout[0] as usize] != 0 {
        return Ok(false);
    }
    let n = cfg.block_count as usize;
    crate::compat::cpp_try!(vector::assign_copy(&mut out.cut, calls));
    // A single call on an acyclic suffix ending in a return can also be copied.
    let mut remaining = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut remaining, n, 2u8));
    IndexSpace::with2(n, body.instructions.len(), |blks, insts| {
        let blocks = blks.slice(&body.blocks);
        let instrs = insts.slice(&body.instructions);
        let succs = cfg.succ.bind(blks, blks);
        let rpo = cfg.rpo.bind(blks);
        let calls_d = blks.slice(calls);
        let mut rem_d = blks.slice_mut(&mut remaining);
        let mut cut_d = blks.slice_mut(&mut out.cut);
        for &b in rpo.iter().rev() {
            let Some(last) = insts.next_link(blocks[b].last) else {
                continue;
            };
            let row = succs.row(b);
            let mut after = if instrs[last].op == Opcode::Return || !row.is_empty() {
                0u8
            } else {
                2u8
            };
            for &s in row {
                after = after.max(rem_d[s]);
            }
            let r = (after + calls_d[b]).min(2);
            rem_d[b] = r;
            if calls_d[b] != 0 && r == 1 {
                cut_d[b] = 0;
            }
        }
    });
    let mut returns = false;
    crate::compat::cpp_try!(partial_region(body, cfg, out, &mut returns));
    if out.cuts == 0 || !returns || out.size > cap {
        return Ok(false);
    }
    let mut dirty = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut dirty, n, 0u8));
    let ok = IndexSpace::with(n, |blks| {
        let succs = cfg.succ.bind(blks, blks);
        let rpo = cfg.rpo.bind(blks);
        let rpo_index = blks.slice(&cfg.rpo_index);
        let side_d = blks.slice(side);
        let copy_d = blks.slice(&out.copy);
        let cut_d = blks.slice(&out.cut);
        let mut dirty_d = blks.slice_mut(&mut dirty);
        for &b in rpo {
            if copy_d[b] != 0 {
                let changed = dirty_d[b] != 0 || side_d[b] != 0;
                let rb = rpo_index[b];
                for &to in succs.row(b) {
                    if cut_d[to] != 0 && changed {
                        return false;
                    }
                    if copy_d[to] != 0 {
                        if rpo_index[to] <= rb {
                            return false;
                        }
                        dirty_d[to] |= u8::from(changed);
                    }
                }
            }
        }
        true
    });
    Ok(ok)
}
pub(super) fn short_update_return(body: &FunctionBody, cfg: &Cfg, mut b: BlockId) -> bool {
    let mut steps = 0;
    for _ in 0..3 {
        if !cfg.reachable(b) || (cfg.flags[b as usize] & (BF_EH | BF_HANDLER)) != 0 {
            return false;
        }
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            steps += 1;
            if steps > 24
                || inst.op == Opcode::Call
                || is_eh_instruction(inst.op)
                || inst.op == Opcode::Asm
            {
                return false;
            }
            if inst.op == Opcode::Return {
                return true;
            }
            i = inst.next;
        }
        let last = body.blocks[b as usize].last;
        if last == kNoId || body.instructions[last as usize].op != Opcode::Jump {
            return false;
        }
        b = body.instructions[last as usize].ops[0].index;
    }
    false
}
pub(super) fn partial_cut(
    program: &Program,
    kb: &FunctionBody,
    out: &mut PartialCut,
    cap: u32,
    first_iteration: bool,
    arm_fast_paths: bool,
) -> Result<bool, BadAlloc> {
    PARTIAL_CFG.with(|cell| {
        let mut scratch = cell.borrow_mut();
        let cfg = get_cfg_slot(&mut scratch, 1);
        crate::compat::cpp_try!(build_cfg(program, kb, cfg));
        // A recursive call can see handlers introduced by an earlier inline
        // in this wave, after the callee's shape was recorded. Partial regions
        // follow ordinary successors only, so check the actual body as well.
        if cfg.flags.iter().any(|flags| flags & BF_EH != 0) {
            return Ok(false);
        }
        let n = cfg.block_count as usize;
        let mut side = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut side, n, 0u8));
        let mut calls = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut calls, n, 0u8));
        let mut fast = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut fast, n, 0u8));
        let steps = !is_wasm(program.target);
        IndexSpace::with2(n, kb.instructions.len(), |blks, insts| {
            let blocks = blks.slice(&kb.blocks);
            let instrs = insts.slice(&kb.instructions);
            let mut calls_d = blks.slice_mut(&mut calls);
            let mut side_d = blks.slice_mut(&mut side);
            let mut fast_d = blks.slice_mut(&mut fast);
            for &b_raw in &kb.layout {
                let b = blks.expect(b_raw);
                let mut returns = false;
                let mut has_call = false;
                let mut has_side = false;
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instrs[id];
                    has_call =
                        has_call || inst.op == Opcode::Call || (steps && atomic_step(inst.op));
                    returns = returns || inst.op == Opcode::Return;
                    if !is_pure(inst)
                        && !is_terminator(inst.op)
                        && !(inst.op == Opcode::Load && (inst.flags & IF_VOLATILE.0) == 0)
                    {
                        has_side = true;
                    }
                    i = inst.next;
                }
                calls_d[b] = u8::from(has_call);
                side_d[b] = u8::from(has_side);
                fast_d[b] = u8::from(returns && !has_call);
            }
        });
        let mut clean = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut clean, n, 1u8));
        IndexSpace::with(n, |blks| {
            let rpo = cfg.rpo.bind(blks);
            let preds = cfg.pred.bind(blks, blks);
            let succs = cfg.succ.bind(blks, blks);
            let flags = blks.slice(&cfg.flags);
            let side_d = blks.slice(&side);
            let calls_d = blks.slice(&calls);
            let mut clean_d = blks.slice_mut(&mut clean);
            let mut fast_d = blks.slice_mut(&mut fast);
            let mut changed = true;
            while changed {
                changed = false;
                for &b in rpo {
                    if clean_d[b] == 0 {
                        continue;
                    }
                    let mut all = true;
                    for &p in preds.row(b) {
                        if flags[p] & BF_REACHABLE != 0 && (clean_d[p] == 0 || side_d[p] != 0) {
                            all = false;
                            break;
                        }
                    }
                    if !all {
                        clean_d[b] = 0;
                        changed = true;
                    }
                }
            }
            let mut changed = true;
            while changed {
                changed = false;
                for &b in rpo.iter().rev() {
                    if fast_d[b] != 0 || calls_d[b] != 0 {
                        continue;
                    }
                    let mut found = 0u8;
                    for &s in succs.row(b) {
                        if fast_d[s] != 0 {
                            found = fast_d[s];
                            break;
                        }
                    }
                    if found != 0 {
                        fast_d[b] = found;
                        changed = true;
                    }
                }
            }
        });
        let entry = kb.layout[0];
        let mut returns = false;
        crate::compat::cpp_try!(vector::assign(&mut out.cut, n, 0));
        let tail = kb.blocks[entry as usize].last;
        if arm_fast_paths
            && side[entry as usize] == 0
            && tail != kNoId
            && kb.instructions[tail as usize].op == Opcode::Branch
        {
            let condition = &kb.instructions[tail as usize];
            for arm in 1..=2 {
                let fast_arm = condition.ops[arm].index;
                let slow_arm = condition.ops[3 - arm].index;
                if fast_arm == slow_arm
                    || slow_arm == entry
                    || cfg.pred_count(slow_arm) != 1
                    || !short_update_return(kb, cfg, fast_arm)
                {
                    continue;
                }
                out.cut[slow_arm as usize] = 1;
                crate::compat::cpp_try!(partial_region(kb, cfg, out, &mut returns));
                if out.cuts == 1 && returns && out.size <= cap {
                    return Ok(true);
                }
                crate::compat::cpp_try!(vector::assign(&mut out.cut, n, 0));
            }
        }
        IndexSpace::with(n, |blks| {
            let rpo = cfg.rpo.bind(blks);
            let idom = cfg.idom.bind_dense(blks, blks);
            let flags = blks.slice(&cfg.flags);
            let calls_d = blks.slice(&calls);
            let clean_d = blks.slice(&clean);
            let fast_d = blks.slice(&fast);
            let mut cut_d = blks.slice_mut(&mut out.cut);
            let entry_b = blks.expect(entry);
            for &c in rpo {
                if calls_d[c] == 0 {
                    continue;
                }
                let mut at = OptIdx::NONE;
                let mut d_opt = c.opt();
                while let Some(d) = d_opt.get() {
                    if d == entry_b {
                        break;
                    }
                    if clean_d[d] != 0 && fast_d[d] == 0 && (flags[d] & BF_HANDLER) == 0 {
                        at = d.opt();
                    }
                    d_opt = idom[d];
                }
                if let Some(a) = at.get() {
                    cut_d[a] = 1;
                }
            }
        });
        crate::compat::cpp_try!(partial_region(kb, cfg, out, &mut returns));
        if out.cuts == 0 || !returns || out.size > cap {
            if first_iteration {
                return first_iteration_cut(kb, cfg, &calls, &side, out, cap);
            }
            return Ok(false);
        }
        let mut order = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut order, n, 0u32));
        let acyclic = IndexSpace::with(n, |blks| {
            let rpo = cfg.rpo.bind(blks);
            let succs = cfg.succ.bind(blks, blks);
            let copy_d = blks.slice(&out.copy);
            let mut order_d = blks.slice_mut(&mut order);
            for (r, &b) in rpo.iter().enumerate() {
                order_d[b] = r as u32;
            }
            for &b in rpo {
                if copy_d[b] == 0 {
                    continue;
                }
                let ob = order_d[b];
                for &successor in succs.row(b) {
                    if copy_d[successor] != 0 && order_d[successor] <= ob {
                        return false;
                    }
                }
            }
            true
        });
        Ok(acyclic)
    })
}
// Caller/callee owners are disjoint; instruction values are copied before edits.
pub(super) fn inline_return(
    body: &mut FunctionBody,
    block: BlockId,
    prev: InstId,
    call_id: InstId,
    callee: &FunctionBody,
    tail: &mut InstId,
) -> Result<bool, BadAlloc> {
    if callee.layout.len() != 1 {
        return Ok(false);
    }
    let returned = &callee.instructions[callee.blocks[callee.layout[0] as usize].first as usize];
    if returned.op != Opcode::Return {
        return Ok(false);
    }
    let call = body.instructions[call_id as usize];
    if call.result == kNoId {
        unlink_after(body, block, prev, call_id);
        *tail = prev;
        return Ok(true);
    }
    let mut value = returned.ops[0];
    if !inline_return_type(call.r#type) {
        return Ok(false);
    }
    if value.is(ValueKind::Temp) {
        if value.index >= callee.parameter_count
            || callee.temps[value.index as usize].r#type != call.r#type
        {
            return Ok(false);
        }
        value = body.operands[call.extra_first.wrapping_add(value.index) as usize];
        if !value.is(ValueKind::Temp)
            && !value.is(ValueKind::Integer)
            && !value.is(ValueKind::Float)
        {
            return Ok(false);
        }
    } else if value.is(ValueKind::Integer) || value.is(ValueKind::Float) {
        value = crate::compat::cpp_try!(literal_value(
            body,
            value.kind,
            value.float_kind,
            callee.literals[value.index as usize],
        ));
    } else {
        return Ok(false);
    }
    let mut copy = make_instruction(Opcode::Copy, call.r#type);
    copy.ops[0] = value;
    copy.result = call.result;
    copy.location = call.location;
    copy.next = call.next;
    body.instructions[call_id as usize] = copy;
    *tail = call_id;
    Ok(true)
}
// The runner supplies a distinct callee/snapshot alongside the detached caller body.
pub(super) fn clone_call(
    (program, caller, source): (&Program, SymbolId, SymbolId),
    cb: &mut FunctionBody,
    (block, prev, call_id): (BlockId, InstId, InstId),
    kb: &FunctionBody,
    layout_next: &mut Vec<BlockId>,
    repl: &mut Vec<Value>,
    (partial, straight): (Option<&PartialCut>, bool),
) -> Result<InstId, BadAlloc> {
    let call = cb.instructions[call_id as usize];
    let last = &kb.instructions[kb.blocks[*kb.layout.last().unwrap() as usize].last as usize];
    let flat = straight
        && partial.is_none()
        && kb.layout.len() == 1
        && last.op == Opcode::Return
        && (call.result == kNoId
            || (inline_return_type(call.r#type)
                && !last.ops[0].is(ValueKind::Slot)
                && !last.ops[0].is(ValueKind::Symbol)
                && (!last.ops[0].is(ValueKind::Temp)
                    || kb.temps[last.ops[0].index as usize].r#type == call.r#type)));
    if !flat && layout_next.is_empty() {
        crate::compat::cpp_try!(vector::assign(layout_next, cb.blocks.len(), kNoId,));
        for pair in cb.layout.windows(2) {
            layout_next[pair[0] as usize] = pair[1];
        }
    }
    let old_last = cb.blocks[block as usize].last;
    let cont = if flat {
        block
    } else {
        crate::compat::cpp_try!(append_block(cb, BlockKind::InlineCont))
    };
    if !flat {
        cb.blocks[cont as usize].first = call.next;
        cb.blocks[cont as usize].last = if call.next == kNoId { kNoId } else { old_last };
    }
    cb.blocks[block as usize].last = prev;
    if prev == kNoId {
        cb.blocks[block as usize].first = kNoId;
    } else {
        cb.instructions[prev as usize].next = kNoId;
    }
    cb.instructions[call_id as usize].next = kNoId;
    let last = if !flat {
        cb.blocks[cont as usize].last
    } else {
        kNoId
    };
    if !flat && last != kNoId {
        rename_phi_successors(cb, last, block, cont);
    } else if !flat {
        let unreachable = make_instruction(Opcode::Unreachable, Type::scalar(TypeKind::Void));
        let id = crate::compat::cpp_try!(append_instruction(cb, unreachable));
        insert_after(cb, cont, kNoId, id);
    }
    CLONE_SCRATCH.with(|cell| {
        let mut clone_guard = cell.borrow_mut();
        let clone_scratch = &mut **clone_guard;
        clone_scratch.init(1 << 0, 3);
        map_call_parameters(
            (program, caller, source),
            cb,
            kb,
            block,
            call,
            clone_scratch,
        )?;
        IndexSpace::with5(
            kb.blocks.len(),
            kb.instructions.len(),
            kb.temps.len(),
            kb.slots.len(),
            kb.locations.len(),
            |blks, insts, tmps, slots_sp, locs| -> Result<InstId, BadAlloc> {
                let kb_blocks = blks.slice(&kb.blocks);
                let kb_insts = insts.slice(&kb.instructions);
                let kb_temps = tmps.slice(&kb.temps);
                let kb_slots = slots_sp.slice(&kb.slots);
                let kb_locs = locs.slice(&kb.locations);
                let layout = blks.validate_slice(&kb.layout);
                let p_copy = partial.map(|p| blks.slice(&p.copy));
                let p_cut = partial.map(|p| blks.slice(&p.cut));
                let view = CloneSource {
                    kb,
                    blks,
                    insts,
                    tmps,
                    slots_sp,
                    locs,
                    kb_blocks,
                    kb_insts,
                    kb_temps,
                    kb_slots,
                    kb_locs,
                    layout,
                    p_copy,
                    p_cut,
                };
                map_inline_storage(&view, cb, clone_scratch, block, flat, partial, straight)?;
                clone_scratch.init(1 << 4, 7);
                crate::compat::cpp_try!(vector::assign(
                    &mut clone_scratch.locations,
                    kb.locations.len().wrapping_add(1),
                    0u32,
                ));
                clone_scratch.init(1 << 5, 8);
                clone_scratch.returns.clear();
                clone_scratch.init(1 << 6, 9);
                clone_scratch.extra.clear();
                let CloneScratch {
                    temps,
                    slots,
                    blocks,
                    locations,
                    returns,
                    extra,
                    ..
                } = clone_scratch;
                let map_temps_d = tmps.slice(temps.as_slice());
                let map_slots_d = slots_sp.slice(slots.as_slice());
                let map_blocks_d = blks.slice(blocks.as_slice());
                let mut loc_map_d = locs.slice_mut(&mut locations[1..]);
                let call_scope = if call.location != 0 {
                    cb.locations[call.location as usize - 1].scope
                } else {
                    0
                };
                copy_inline_instructions(
                    &view,
                    cb,
                    (call, call_id, cont, flat),
                    (map_temps_d, map_slots_d, map_blocks_d),
                    (call_scope, &mut loc_map_d),
                    returns,
                    extra,
                )?;
                if flat {
                    let tail = cb.blocks[block as usize].last;
                    if tail == kNoId {
                        cb.blocks[block as usize].first = call.next;
                    } else {
                        cb.instructions[tail as usize].next = call.next;
                    }
                    cb.blocks[block as usize].last =
                        if call.next == kNoId { tail } else { old_last };
                    return Ok(tail);
                }
                let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
                jump.ops[0] = Value::block(map_blocks_d[layout[0]]);
                jump.location = call.location;
                let jump_id = crate::compat::cpp_try!(append_instruction(cb, jump));
                let last = cb.blocks[block as usize].last;
                insert_after(cb, block, last, jump_id);
                crate::compat::cpp_try!(vector::resize(layout_next, cb.blocks.len(), kNoId));
                let mut tail = block;
                let after = layout_next[block as usize];
                for &k in layout {
                    let mapped = map_blocks_d[k];
                    if mapped == kNoId {
                        continue;
                    }
                    layout_next[tail as usize] = mapped;
                    tail = mapped;
                }
                layout_next[tail as usize] = cont;
                layout_next[cont as usize] = after;
                merge_cloned_results(cb, call, cont, returns, repl)?;
                Ok(kNoId)
            },
        )
    })
}

fn copy_inline_instructions<'b, 't, 's, 'l>(
    view: &CloneSource<'_, 'b, '_, 't, 's, 'l>,
    cb: &mut FunctionBody,
    (call, call_id, cont, flat): (Instruction, InstId, BlockId, bool),
    (map_temps_d, map_slots_d, map_blocks_d): (
        DenseSlice<'t, '_, Value>,
        DenseSlice<'s, '_, SlotId>,
        DenseSlice<'b, '_, BlockId>,
    ),
    (call_scope, loc_map_d): (u32, &mut DenseSliceMut<'l, '_, u32>),
    returns: &mut Vec<(BlockId, Value)>,
    extra: &mut Vec<Value>,
) -> Result<(), BadAlloc> {
    let CloneSource {
        kb,
        blks,
        insts,
        tmps,
        slots_sp,
        locs,
        kb_blocks,
        kb_insts,
        kb_locs,
        layout,
        p_copy,
        p_cut,
        ..
    } = *view;
    for &b in layout {
        let nb = map_blocks_d[b];
        if nb == kNoId {
            continue;
        }
        if p_cut.is_some_and(|c| c[b] != 0) {
            let mut again = call;
            again.next = kNoId;
            let mut args = Vec::new();
            crate::compat::cpp_try!(vector::assign_copy(
                &mut args,
                &cb.operands[call.extra_first as usize
                    ..call.extra_first as usize + call.extra_count as usize],
            ));
            again.extra_first = if args.is_empty() {
                0
            } else {
                crate::compat::cpp_try!(append_operands(cb, &args, call.extra_count))
            };
            let id = crate::compat::cpp_try!(append_copy(
                cb,
                ArgumentFactsSource::SameBody,
                call_id,
                &again
            ));
            if call.result != kNoId {
                let ty = cb.temps[call.result as usize].r#type;
                let made = crate::compat::cpp_try!(append_temp(cb, ty, id));
                cb.instructions[id as usize].result = made;
                crate::compat::cpp_try!(vector::push(returns, (nb, Value::temp(made))));
            } else {
                crate::compat::cpp_try!(vector::push(returns, (nb, Value::none())));
            }
            insert_after(cb, nb, kNoId, id);
            let mut leave = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            leave.ops[0] = Value::block(cont);
            leave.location = call.location;
            let j = crate::compat::cpp_try!(append_instruction(cb, leave));
            insert_after(cb, nb, id, j);
            continue;
        }
        let mut i = kb_blocks[b].first;
        while let Some(id_src) = insts.next_link(i) {
            let mut inst = kb_insts[id_src];
            let next_i = inst.next;
            for slot in &mut inst.ops {
                let v = *slot;
                *slot = crate::compat::cpp_try!(remap_value(
                    cb,
                    &kb.literals,
                    tmps,
                    slots_sp,
                    blks,
                    map_temps_d,
                    map_slots_d,
                    map_blocks_d,
                    v,
                ));
            }
            if inst.extra_count != 0 {
                extra.clear();
                let first = inst.extra_first as usize;
                let count = inst.extra_count as usize;
                let src_ops = &kb.operands[first..first + count];
                if inst.op == Opcode::Phi
                    && let Some(copy_mask) = p_copy
                {
                    for pair in src_ops.as_chunks::<2>().0 {
                        let pred_b = blks.expect(pair[0].index);
                        if copy_mask[pred_b] == 0 {
                            continue;
                        }
                        let b_val = if pair[0].kind == ValueKind::Block {
                            Value::block(map_blocks_d[pred_b])
                        } else {
                            crate::compat::cpp_try!(remap_value(
                                cb,
                                &kb.literals,
                                tmps,
                                slots_sp,
                                blks,
                                map_temps_d,
                                map_slots_d,
                                map_blocks_d,
                                pair[0],
                            ))
                        };
                        crate::compat::cpp_try!(vector::push(extra, b_val));
                        let v_val = crate::compat::cpp_try!(remap_value(
                            cb,
                            &kb.literals,
                            tmps,
                            slots_sp,
                            blks,
                            map_temps_d,
                            map_slots_d,
                            map_blocks_d,
                            pair[1],
                        ));
                        crate::compat::cpp_try!(vector::push(extra, v_val));
                    }
                } else {
                    for &op in src_ops {
                        let v = crate::compat::cpp_try!(remap_value(
                            cb,
                            &kb.literals,
                            tmps,
                            slots_sp,
                            blks,
                            map_temps_d,
                            map_slots_d,
                            map_blocks_d,
                            op,
                        ));
                        crate::compat::cpp_try!(vector::push(extra, v));
                    }
                }
                inst.extra_count = extra.len() as u32;
                inst.extra_first = if inst.extra_count != 0 {
                    crate::compat::cpp_try!(append_operands(cb, extra, inst.extra_count))
                } else {
                    0
                };
            } else {
                inst.extra_first = 0;
            }
            if inst.location != 0 {
                let loc_id = locs.expect(inst.location.wrapping_sub(1));
                let loc_slot = &mut loc_map_d[loc_id];
                if *loc_slot == 0 {
                    let mut location = kb_locs[loc_id];
                    location.scope = call_scope;
                    crate::compat::cpp_try!(vector::push(&mut cb.locations, location));
                    *loc_slot = cb.locations.len() as u32;
                }
                inst.location = *loc_slot;
            }
            if flat && inst.op == Opcode::Return {
                if call.result == kNoId {
                    break;
                }
                inst.op = Opcode::Copy;
                inst.r#type = call.r#type;
                inst.result = kNoId;
                let id = crate::compat::cpp_try!(append_copy(
                    cb,
                    ArgumentFactsSource::Other(&kb.argument_facts),
                    i,
                    &inst
                ));
                cb.instructions[id as usize].result = call.result;
                cb.temps[call.result as usize].def = id;
                let last = cb.blocks[nb as usize].last;
                insert_after(cb, nb, last, id);
                break;
            }
            if inst.op == Opcode::Return {
                crate::compat::cpp_try!(vector::push(returns, (nb, inst.ops[0])));
                inst.op = Opcode::Jump;
                inst.r#type = Type::scalar(TypeKind::Void);
                inst.ops[0] = Value::block(cont);
            }
            if let Some(res) = tmps.next_link(inst.result) {
                inst.result = map_temps_d[res].index;
            }
            let id = crate::compat::cpp_try!(append_copy(
                cb,
                ArgumentFactsSource::Other(&kb.argument_facts),
                i,
                &inst
            ));
            if inst.result != kNoId {
                cb.temps[inst.result as usize].def = id;
            }
            let last = cb.blocks[nb as usize].last;
            insert_after(cb, nb, last, id);
            i = next_i;
        }
    }

    Ok(())
}

fn map_inline_storage(
    view: &CloneSource<'_, '_, '_, '_, '_, '_>,
    cb: &mut FunctionBody,
    clone_scratch: &mut CloneScratch,
    block: BlockId,
    flat: bool,
    partial: Option<&PartialCut>,
    straight: bool,
) -> Result<(), BadAlloc> {
    let CloneSource {
        kb,
        blks,
        insts,
        tmps,
        slots_sp,
        kb_blocks,
        kb_insts,
        kb_temps,
        kb_slots,
        layout,
        p_copy,
        p_cut,
        ..
    } = *view;
    {
        let mut temps_d = tmps.slice_mut(&mut clone_scratch.temps);
        let mut copy_temp = |t: TempId| -> Result<(), BadAlloc> {
            let ti = tmps.expect(t);
            let copied = kb_temps[ti];
            let made = crate::compat::cpp_try!(append_temp(cb, copied.r#type, kNoId));
            let slot = &mut cb.temps[made as usize];
            slot.name = copied.name;
            slot.kind = if copied.name != 0 {
                TempKind::Inlined
            } else {
                TempKind::Plain
            };
            temps_d[ti] = Value::temp(made);
            Ok(())
        };
        if partial.is_none() && !straight {
            for t in kb.parameter_count as usize..kb.temps.len() {
                crate::compat::cpp_try!(copy_temp(t as TempId));
            }
        } else {
            for &b in layout {
                if p_copy.is_none_or(|c| c[b] != 0) {
                    let mut i = kb_blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &kb_insts[id];
                        if inst.result != kNoId {
                            crate::compat::cpp_try!(copy_temp(inst.result));
                        }
                        i = inst.next;
                    }
                }
            }
        }
    }
    clone_scratch.init(1 << 1, 4);
    crate::compat::cpp_try!(vector::assign(
        &mut clone_scratch.slots,
        kb.slots.len(),
        kNoId
    ));
    clone_scratch.init(1 << 2, 5);
    {
        let CloneScratch { slots, named, .. } = clone_scratch;
        named.clear();
        if partial.is_some() || straight {
            crate::compat::cpp_try!(vector::assign(named, kb.slots.len(), 0u8));
            let mut named_d = slots_sp.slice_mut(named.as_mut_slice());
            for &b in layout {
                if p_copy.is_none_or(|c| c[b] != 0) {
                    let mut i = kb_blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &kb_insts[id];
                        let Ok(()) = for_each_operand_const(kb, inst, |v| {
                            if v.is(ValueKind::Slot) {
                                named_d[slots_sp.expect(v.index)] = 1;
                            }
                            Ok::<(), std::convert::Infallible>(())
                        });
                        i = inst.next;
                    }
                }
            }
        }
        let mut slots_d = slots_sp.slice_mut(slots.as_mut_slice());
        let named_d = (partial.is_some() || straight).then(|| slots_sp.slice(named.as_slice()));
        for s in slots_sp.iter() {
            if named_d.is_some_and(|n| n[s] == 0) {
                continue;
            }
            slots_d[s] = cb.slots.len() as u32;
            let mut slot = kb_slots[s];
            if slot.kind == SlotKind::Plain || slot.kind == SlotKind::Parameter {
                slot.name = if slot.kind == SlotKind::Plain {
                    slot.name
                } else {
                    0
                };
                slot.kind = SlotKind::Inlined;
                slot.index = 0;
            }
            crate::compat::cpp_try!(vector::push(&mut cb.slots, slot));
        }
    }
    clone_scratch.init(1 << 3, 6);
    crate::compat::cpp_try!(vector::assign(
        &mut clone_scratch.blocks,
        kb.blocks.len(),
        kNoId
    ));
    {
        let mut blocks_d = blks.slice_mut(&mut clone_scratch.blocks);
        let first_b = layout.first().copied();
        for &b in layout {
            if p_copy.is_none_or(|c| c[b] != 0) || p_cut.is_some_and(|c| c[b] != 0) {
                let copied = kb_blocks[b];
                let mapped = if flat {
                    block
                } else {
                    crate::compat::cpp_try!(append_block(
                        cb,
                        if copied.kind != BlockKind::Plain {
                            copied.kind
                        } else if Some(b) == first_b {
                            BlockKind::InlineEntry
                        } else {
                            BlockKind::InlineCopy
                        },
                    ))
                };
                blocks_d[b] = mapped;
                if copied.kind == BlockKind::Plain && Some(b) != first_b {
                    cb.blocks[mapped as usize].name = copied.name;
                }
            }
        }
    }

    Ok(())
}

/// Validated views of the immutable callee, branded by each source index space.
#[derive(Clone, Copy)]
struct CloneSource<'a, 'b, 'i, 't, 's, 'l> {
    kb: &'a FunctionBody,
    blks: IndexSpace<'b>,
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    slots_sp: IndexSpace<'s>,
    locs: IndexSpace<'l>,
    kb_blocks: DenseSlice<'b, 'a, Block>,
    kb_insts: DenseSlice<'i, 'a, Instruction>,
    kb_temps: DenseSlice<'t, 'a, Temp>,
    kb_slots: DenseSlice<'s, 'a, Slot>,
    kb_locs: DenseSlice<'l, 'a, DebugLocation>,
    layout: &'a [ValidIdx<'b>],
    p_copy: Option<DenseSlice<'b, 'a, u8>>,
    p_cut: Option<DenseSlice<'b, 'a, u8>>,
}

#[inline(never)]
fn remap_literal(
    cb: &mut FunctionBody,
    kb_literals: &[Literal],
    v: Value,
) -> Result<Value, BadAlloc> {
    literal_value(cb, v.kind, v.float_kind, kb_literals[v.index as usize])
}
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn remap_value<'t, 's, 'b>(
    cb: &mut FunctionBody,
    kb_literals: &[Literal],
    tmps: IndexSpace<'t>,
    slots_sp: IndexSpace<'s>,
    blks: IndexSpace<'b>,
    map_temps: DenseSlice<'t, '_, Value>,
    map_slots: DenseSlice<'s, '_, SlotId>,
    map_blocks: DenseSlice<'b, '_, BlockId>,
    v: Value,
) -> Result<Value, BadAlloc> {
    match v.kind {
        ValueKind::None => Ok(v),
        ValueKind::Temp => Ok(map_temps[tmps.expect(v.index)]),
        ValueKind::Slot => Ok(Value::slot(map_slots[slots_sp.expect(v.index)])),
        ValueKind::Block => Ok(Value::block(map_blocks[blks.expect(v.index)])),
        ValueKind::Integer | ValueKind::Float => remap_literal(cb, kb_literals, v),
        _ => Ok(v),
    }
}

fn merge_cloned_results(
    cb: &mut FunctionBody,
    call: Instruction,
    cont: BlockId,
    returns: &mut Vec<(BlockId, Value)>,
    repl: &mut Vec<Value>,
) -> Result<(), BadAlloc> {
    if call.result != kNoId {
        let ty = cb.temps[call.result as usize].r#type;
        for r in &mut *returns {
            if phi_type(ty) && (r.1.is(ValueKind::Symbol) || r.1.is(ValueKind::Slot)) {
                let slot = r.1.is(ValueKind::Slot);
                let mut take = make_instruction(
                    if slot { Opcode::Load } else { Opcode::Addr },
                    if slot { ty } else { cb.pointer_type() },
                );
                take.ops[0] = r.1;
                let t = crate::compat::cpp_try!(append_instruction(cb, take));
                let res = crate::compat::cpp_try!(append_temp(cb, take.r#type, t));
                cb.instructions[t as usize].result = res;
                let last_in_r0 = cb.blocks[r.0 as usize].last;
                let before = previous_in_block(cb, r.0, last_in_r0);
                insert_after(cb, r.0, before, t);
                r.1 = Value::temp(res);
            }
            if !r.1.is(ValueKind::Temp) || cb.temps[r.1.index as usize].r#type == ty {
                continue;
            }
            let mut copy = make_instruction(Opcode::Copy, ty);
            copy.ops[0] = r.1;
            let c = crate::compat::cpp_try!(append_instruction(cb, copy));
            let res = crate::compat::cpp_try!(append_temp(cb, ty, c));
            cb.instructions[c as usize].result = res;
            let last_in_r0 = cb.blocks[r.0 as usize].last;
            let before = previous_in_block(cb, r.0, last_in_r0);
            insert_after(cb, r.0, before, c);
            r.1 = Value::temp(res);
        }
        if phi_type(ty) {
            let mut pairs = Vec::new();
            for r in &*returns {
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(r.0)));
                let input = crate::compat::cpp_try!(phi_input(cb, ty, r.1));
                crate::compat::cpp_try!(vector::push(&mut pairs, input));
            }
            let mut phi = make_instruction(Opcode::Phi, ty);
            phi.result = call.result;
            if pairs.is_empty() {
                phi.op = Opcode::Copy;
                let zero = Literal { low: 0, high: 0 };
                phi.ops[0] = if ty.is_float() {
                    crate::compat::cpp_try!(literal_value(cb, ValueKind::Float, ty.kind(), zero))
                } else {
                    crate::compat::cpp_try!(integer_value(cb, zero))
                };
            } else {
                phi.extra_first =
                    crate::compat::cpp_try!(append_operands(cb, &pairs, pairs.len() as u32));
                phi.extra_count = pairs.len() as u32;
            }
            let id = crate::compat::cpp_try!(append_instruction(cb, phi));
            cb.temps[call.result as usize].def = id;
            insert_after(cb, cont, kNoId, id);
        } else if !returns.is_empty() {
            crate::compat::cpp_try!(merge_returns(cb, call.result, ty, returns, repl));
        }
    }

    Ok(())
}

fn map_call_parameters(
    (program, caller, source): (&Program, SymbolId, SymbolId),
    cb: &mut FunctionBody,
    kb: &FunctionBody,
    block: BlockId,
    call: Instruction,
    clone_scratch: &mut CloneScratch,
) -> Result<(), BadAlloc> {
    {
        let temps = &mut clone_scratch.temps;
        crate::compat::cpp_try!(vector::assign(temps, kb.temps.len(), Value::none()));
        let entry = &program.signatures[program.functions
            [program.symbols[source as usize].detail as usize]
            .signature as usize];
        let calling = &program.signatures[program.functions
            [program.symbols[caller as usize].detail as usize]
            .signature as usize];
        for (t, mapped) in temps[..kb.parameter_count as usize].iter_mut().enumerate() {
            let arg = cb.operands[call.extra_first.wrapping_add(t as u32) as usize];
            *mapped = arg;
            let parameter = &program.parameters[entry.first_parameter as usize + t];
            let mut nonnull = parameter.metadata.object_bytes != 0
                && parameter.r#type.is_pointer()
                && !arg.is(ValueKind::Slot);
            if nonnull && arg.is(ValueKind::Temp) {
                let argument = arg.index;
                let id = cb.temps[argument as usize].def;
                let origin = if id == kNoId {
                    None
                } else {
                    Some(cb.instructions[id as usize])
                };
                if (argument < cb.parameter_count
                    && program.parameters[calling.first_parameter as usize + argument as usize]
                        .metadata
                        .object_bytes
                        != 0)
                    || origin.is_some_and(|origin| {
                        (origin.op == Opcode::Copy && (origin.flags & IF_NONNULL.0) != 0)
                            || (origin.op == Opcode::Addr && origin.ops[0].is(ValueKind::Slot))
                    })
                {
                    nonnull = false;
                }
            }
            let kb_ty = kb.temps[t].r#type;
            if !nonnull
                && (!arg.is(ValueKind::Temp) || cb.temps[arg.index as usize].r#type == kb_ty)
            {
                continue;
            }
            let mut retype = make_instruction(Opcode::Copy, kb_ty);
            retype.flags = if nonnull { IF_NONNULL.0 } else { 0 };
            retype.ops[0] = arg;
            retype.location = call.location;
            let id = crate::compat::cpp_try!(append_instruction(cb, retype));
            let made = crate::compat::cpp_try!(append_temp(cb, kb_ty, id));
            cb.instructions[id as usize].result = made;
            let last = cb.blocks[block as usize].last;
            insert_after(cb, block, last, id);
            *mapped = Value::temp(made);
        }
    }

    Ok(())
}

pub(super) fn predict_cold_calls(program: &Program, body: &mut FunctionBody, cfg: &Cfg) {
    for &b in &cfg.rpo {
        // The closure's immutable body reborrow ends before changing a branch.
        let rare = |b: BlockId, cold_only: bool| {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if if cold_only {
                    program.cold_call(inst)
                } else {
                    program.rare_call(inst) || inst.op == Opcode::Unreachable
                } {
                    return true;
                }
                i = body.instructions[i as usize].next;
            }
            false
        };
        if b == body.layout[0] || cfg.pred_count(b) != 1 || !rare(b, true) {
            continue;
        }
        let last =
            body.blocks[cfg.pred.targets()[cfg.pred.offsets()[b as usize] as usize] as usize].last;
        let branch = if last == kNoId {
            None
        } else {
            Some(body.instructions[last as usize])
        };
        let Some(branch) = branch else {
            continue;
        };
        if branch.op != Opcode::Branch
            || branch.ops[1].index == branch.ops[2].index
            || BranchPrediction(branch.sub) != BranchPrediction::None
        {
            continue;
        }
        let taken = branch.ops[1].index == b;
        if !rare(branch.ops[if taken { 2 } else { 1 }].index, false) {
            body.instructions[last as usize].sub = if taken {
                BranchPrediction::Unlikely.0
            } else {
                BranchPrediction::Likely.0
            };
        }
    }
}
// Ordinary successors of a landing can still carry its exception.
pub(super) fn handler_paths(cfg: &Cfg, count: usize) -> Result<Vec<u8>, BadAlloc> {
    let mut handler = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut handler, count, 0u8));
    let mut work = Vec::new();
    if count != 0 {
        for &b in cfg.handler.targets() {
            if handler[b as usize] == 0 {
                handler[b as usize] = 1;
                crate::compat::cpp_try!(vector::push(&mut work, b));
            }
        }
        let mut k = 0;
        while k < work.len() {
            let b = work[k];
            for e in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b as usize + 1] {
                let next = cfg.succ.targets()[e as usize];
                if handler[next as usize] == 0 {
                    handler[next as usize] = 1;
                    crate::compat::cpp_try!(vector::push(&mut work, next));
                }
            }
            k += 1;
        }
    }
    Ok(handler)
}
// A read-only recursive traversal keeps its live values in a small frame.
pub(super) fn read_only_recursive_chain(
    program: &Program,
    body: &FunctionBody,
    caller: SymbolId,
) -> bool {
    let mut reads_memory = false;
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op == Opcode::Call && inst.ops[0] == Value::symbol(caller) {
                i = inst.next;
                continue;
            }
            if may_write_memory(program, inst) {
                return false;
            }
            reads_memory = reads_memory || inst.op == Opcode::Load;
            i = inst.next;
        }
    }
    reads_memory
}
