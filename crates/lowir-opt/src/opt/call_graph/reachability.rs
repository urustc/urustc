use super::call_graph_h::CallGraph;
use super::function_ir_h::{InstructionWindow, for_each_operand_const};
use super::ir_symbol_model_h::{
    GSM_DEFAULT, GSM_READONLY, LLM_C, SBM_INTERNAL, SBM_WEAK, SF_FORCE_INLINE, SF_OBJECT_ROOT,
    SF_REPLACEABLE, SR_NONE,
};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_h::OptimizerStats;
use crate::compat::{BadAlloc, sort, vector};
use std::mem;

fn is_definition(program: &Program, s: SymbolId) -> bool {
    let symbol = &program.symbols[s as usize];
    symbol.kind == SymbolKind::FunctionDefinition
        && !program.functions[symbol.detail as usize].body.is_null()
}

pub(super) fn mark_initializer(
    program: &Program,
    symbol: &Symbol,
    mark: &mut impl FnMut(SymbolId) -> Result<(), BadAlloc>,
) -> Result<(), BadAlloc> {
    let global = &program.globals[symbol.detail as usize];
    if global.init == GlobalInit::Address {
        mark(global.address)?;
    }
    if global.init == GlobalInit::Data {
        for k in 0..global.item_count {
            let item = &program.data_items[global.first_item.wrapping_add(k) as usize];
            if item.has_address() {
                mark(item.address)?;
            }
        }
    }
    Ok(())
}

fn private_constant_data(symbol: &Symbol) -> bool {
    let m = &symbol.metadata;
    symbol.kind == SymbolKind::GlobalDefinition
        && m.facts.binding == SBM_INTERNAL
        && m.facts.linkage == LLM_C
        && m.facts.storage == GSM_READONLY
        && m.facts.role == SR_NONE
        && m.section == 0
        && m.object == 0
        && (m.facts.flags & (SF_OBJECT_ROOT.0 | SF_REPLACEABLE.0)) == 0
}

fn private_c_data(symbol: &Symbol) -> bool {
    let m = &symbol.metadata;
    symbol.kind == SymbolKind::GlobalDefinition
        && m.facts.binding == SBM_INTERNAL
        && m.facts.linkage == LLM_C
        && (m.facts.storage == GSM_DEFAULT || m.facts.storage == GSM_READONLY)
        && m.facts.role == SR_NONE
        && m.section == 0
        && m.object == 0
        && (m.facts.flags & (SF_OBJECT_ROOT.0 | SF_REPLACEABLE.0)) == 0
}

fn mark_data_references(
    program: &Program,
    mut mark: impl FnMut(SymbolId) -> Result<(), BadAlloc>,
    targets: &[SymbolId],
    follow_all_initializers: bool,
    literal_assembly_roots: bool,
) -> Result<(), BadAlloc> {
    for &s in &program.order {
        if is_definition(program, s) {
            let body = program.functions[program.symbols[s as usize].detail as usize]
                .body
                .get()
                .expect("definition owns a body");
            if !body.code_labels.is_empty() {
                mark(s)?;
            }
        }
    }
    if follow_all_initializers {
        for symbol in &program.symbols {
            if symbol.kind == SymbolKind::GlobalDefinition {
                mark_initializer(program, symbol, &mut mark)?;
            }
        }
    }
    if let Some(assembly) = program.assembly.get() {
        for global in &assembly.globals {
            for &value in &global.arguments {
                if value.kind == ValueKind::Symbol {
                    mark(value.index)?;
                }
            }
        }
        for function in &assembly.functions {
            let body = function.body.get().expect("assembly function owns a body");
            for &value in &body.operands {
                if value.kind == ValueKind::Symbol {
                    mark(value.index)?;
                }
            }
        }
        if literal_assembly_roots
            && (!assembly.globals.is_empty() || !assembly.functions.is_empty())
        {
            for &symbol in &program.order {
                if is_definition(program, symbol) && program.literal_assembly_root(symbol) {
                    mark(symbol)?;
                }
            }
        }
    }
    for &id in &program.order {
        if !targets.is_empty()
            && targets[id as usize] != kNoId
            && program.symbols[id as usize].metadata.facts.binding != SBM_INTERNAL
        {
            mark(targets[id as usize])?;
        }
    }
    Ok(())
}

pub fn build_call_graph(
    program: &Program,
    graph: &mut CallGraph,
    forced_calls_only: bool,
) -> Result<(), BadAlloc> {
    graph.functions.clear();
    crate::compat::cpp_try!(vector::assign(
        &mut graph.index_of,
        program.symbols.len(),
        kNoId,
    ));
    for &s in &program.order {
        if is_definition(program, s) && graph.index_of[s as usize] == kNoId {
            graph.index_of[s as usize] = graph.functions.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut graph.functions, s));
        }
    }
    let n = graph.functions.len() as u32;
    crate::compat::cpp_try!(vector::assign(
        &mut graph.callee_first,
        n.wrapping_add(1) as usize,
        0,
    ));
    graph.callees.clear();
    crate::compat::cpp_try!(vector::assign(&mut graph.calls_in, n as usize, 0));
    crate::compat::cpp_try!(vector::assign(&mut graph.observed, n as usize, 0));
    let mut aliases = Vec::new();
    if !program.aliases.is_empty()
        && super::lowir_program_cpp::object_alias_targets(program, &[], &mut aliases)? != kNoId
    {
        aliases.clear();
    }
    // Borrow the captured graph only for each invocation, so the intervening
    // source writes do not overlap a retained exclusive closure borrow.
    let observe = {
        #[inline(always)]
        |graph: &mut CallGraph, mut s: SymbolId| {
            if !aliases.is_empty() && (s as usize) < aliases.len() && aliases[s as usize] != kNoId {
                s = aliases[s as usize];
            }
            if (s as usize) < graph.index_of.len() && graph.index_of[s as usize] != kNoId {
                graph.observed[graph.index_of[s as usize] as usize] = 1;
            }
        }
    };
    for f in 0..n {
        graph.callee_first[f as usize] = graph.callees.len() as u32;
        let symbol = &program.symbols[graph.functions[f as usize] as usize];
        if symbol.metadata.facts.role != SR_NONE
            || (symbol.metadata.facts.flags & SF_OBJECT_ROOT.0) != 0
            || (symbol.metadata.facts.flags & SF_REPLACEABLE.0) != 0
        {
            graph.observed[f as usize] = 1;
        }
        let body = program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("definition owns a body");
        let instructions = InstructionWindow::new(body);
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while let Some(inst) = instructions.link(i) {
                if forced_calls_only {
                    if inst.op == Opcode::Call
                        && inst.ops[0].is(ValueKind::Symbol)
                        && (program.symbols[inst.ops[0].index as usize]
                            .metadata
                            .facts
                            .flags
                            & SF_FORCE_INLINE.0)
                            != 0
                        && graph.index_of[inst.ops[0].index as usize] != kNoId
                    {
                        let callee = graph.index_of[inst.ops[0].index as usize];
                        crate::compat::cpp_try!(vector::push(&mut graph.callees, callee));
                        graph.calls_in[callee as usize] =
                            graph.calls_in[callee as usize].wrapping_add(1);
                    }
                    i = inst.next;
                    continue;
                }
                let mut position = 0u32;
                let walked = for_each_operand_const(
                    body,
                    inst,
                    #[inline(always)]
                    |v| {
                        let at = position;
                        position = position.wrapping_add(1);
                        if !v.is(ValueKind::Symbol) {
                            return Ok(());
                        }
                        if inst.op == Opcode::Call
                            && at == 0
                            && graph.index_of[v.index as usize] != kNoId
                        {
                            crate::compat::cpp_try!(vector::push(
                                &mut graph.callees,
                                graph.index_of[v.index as usize],
                            ));
                            let g = graph.index_of[v.index as usize] as usize;
                            graph.calls_in[g] = graph.calls_in[g].wrapping_add(1);
                        } else {
                            observe(graph, v.index);
                        }
                        Ok(())
                    },
                );
                crate::compat::cpp_try!(walked);
                i = inst.next;
            }
        }
    }
    graph.callee_first[n as usize] = graph.callees.len() as u32;
    crate::compat::cpp_try!(vector::assign(&mut graph.callers_in, n as usize, 0));
    {
        let mut last = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut last, n as usize, kNoId));
        for f in 0..n {
            for k in graph.callee_first[f as usize]..graph.callee_first[f.wrapping_add(1) as usize]
            {
                let g = graph.callees[k as usize] as usize;
                if last[g] != f {
                    last[g] = f;
                    graph.callers_in[g] = graph.callers_in[g].wrapping_add(1);
                }
            }
        }
    }
    if !forced_calls_only {
        crate::compat::cpp_try!(mark_data_references(
            program,
            |s| {
                observe(graph, s);
                Ok(())
            },
            &aliases,
            true,
            true,
        ));
    }
    crate::compat::cpp_try!(vector::assign(&mut graph.component, n as usize, kNoId));
    crate::compat::cpp_try!(vector::assign(&mut graph.recursive, n as usize, 0));
    graph.bottom_up.clear();
    let mut number = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut number, n as usize, kNoId));
    let mut low = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut low, n as usize, 0));
    let mut stack = Vec::new();
    let mut on_stack = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut on_stack, n as usize, 0u8));
    let mut frames = Vec::new();
    let mut counter = 0u32;
    let mut components = 0u32;
    for root in 0..n {
        if number[root as usize] != kNoId {
            continue;
        }
        crate::compat::cpp_try!(vector::push(
            &mut frames,
            (root, graph.callee_first[root as usize]),
        ));
        low[root as usize] = counter;
        number[root as usize] = counter;
        counter = counter.wrapping_add(1);
        crate::compat::cpp_try!(vector::push(&mut stack, root));
        on_stack[root as usize] = 1;
        while !frames.is_empty() {
            let f = frames.last().unwrap().0;
            let next = &mut frames.last_mut().unwrap().1;
            if *next < graph.callee_first[f.wrapping_add(1) as usize] {
                let g = graph.callees[*next as usize];
                *next = next.wrapping_add(1);
                if g == f {
                    graph.recursive[f as usize] = 1;
                }
                if number[g as usize] == kNoId {
                    low[g as usize] = counter;
                    number[g as usize] = counter;
                    counter = counter.wrapping_add(1);
                    crate::compat::cpp_try!(vector::push(&mut stack, g));
                    on_stack[g as usize] = 1;
                    crate::compat::cpp_try!(vector::push(
                        &mut frames,
                        (g, graph.callee_first[g as usize]),
                    ));
                } else if on_stack[g as usize] != 0 && number[g as usize] < low[f as usize] {
                    low[f as usize] = number[g as usize];
                }
                continue;
            }
            frames.pop();
            if !frames.is_empty() && low[f as usize] < low[frames.last().unwrap().0 as usize] {
                low[frames.last().unwrap().0 as usize] = low[f as usize];
            }
            if low[f as usize] != number[f as usize] {
                continue;
            }
            let base = stack.len();
            let mut first = base;
            loop {
                first -= 1;
                if stack[first] == f {
                    break;
                }
            }
            let cycle = base - first > 1;
            for stack_entry in stack[..base].iter().skip(first) {
                let g = *stack_entry as usize;
                on_stack[g] = 0;
                graph.component[g] = components;
                if cycle {
                    graph.recursive[g] = 1;
                }
            }
            let mut members = Vec::new();
            crate::compat::cpp_try!(vector::assign_copy(&mut members, &stack[first..]));
            sort::sort(&mut members, |a, b| a < b);
            crate::compat::cpp_try!(vector::insert_copy(&mut graph.bottom_up, &members));
            stack.truncate(first);
            components = components.wrapping_add(1);
        }
    }
    Ok(())
}

pub fn discardable(program: &Program, symbol: SymbolId) -> bool {
    let m = &program.symbols[symbol as usize].metadata;
    (m.facts.binding == SBM_WEAK || m.facts.binding == SBM_INTERNAL)
        && m.facts.role == SR_NONE
        && (m.facts.flags & (SF_OBJECT_ROOT.0 | SF_REPLACEABLE.0)) == 0
        && m.tls_for == kNoId
}

pub fn this_adjusting_thunk(program: &Program, symbol: SymbolId) -> bool {
    let object = program.symbols[symbol as usize].metadata.object;
    if object == 0 || program.names().length(object) < 4 {
        return false;
    }
    // Both prefixes contain no NUL; a shorter match stops at its first
    // unequal byte, exactly as strncmp.
    let spelling = &program.spelling_bytes(object)[..4];
    spelling == b"_ZTh" || spelling == b"_ZTv"
}

pub fn prune_private_constant_data(program: &mut Program) -> Result<bool, BadAlloc> {
    if !program.debug.is_null()
        || !program
            .order
            .iter()
            .any(|&id| private_constant_data(&program.symbols[id as usize]))
    {
        return Ok(false);
    }
    let mut live = Vec::new();
    vector::assign(&mut live, program.symbols.len(), 0u8)?;
    let mut work = Vec::new();
    let mark = |id: SymbolId, live: &mut [u8], work: &mut Vec<SymbolId>| {
        if (id as usize) < live.len()
            && live[id as usize] == 0
            && program.symbols[id as usize].kind == SymbolKind::GlobalDefinition
        {
            live[id as usize] = 1;
            vector::push(work, id)?;
        }
        Ok(())
    };
    let operand = |value: &Value, live: &mut [u8], work: &mut Vec<SymbolId>| {
        if value.kind == ValueKind::Symbol {
            mark(value.index, live, work)?;
        }
        Ok(())
    };
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if symbol.kind == SymbolKind::GlobalDefinition && !private_constant_data(symbol) {
            mark(id, &mut live, &mut work)?;
        }
        if !is_definition(program, id) {
            continue;
        }
        let body = program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("is_definition admitted a body");
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let instruction = &body.instructions[i as usize];
                for_each_operand_const(body, instruction, |v| operand(v, &mut live, &mut work))?;
                i = instruction.next;
            }
        }
    }
    for alias in &program.aliases {
        mark(alias.target, &mut live, &mut work)?;
    }
    if let Some(assembly) = program.assembly.get() {
        for global in &assembly.globals {
            for argument in &global.arguments {
                operand(argument, &mut live, &mut work)?;
            }
        }
        for function in &assembly.functions {
            let body = function
                .body
                .get()
                .expect("an assembly function has a body");
            for argument in &body.operands {
                operand(argument, &mut live, &mut work)?;
            }
        }
    }
    while let Some(id) = work.pop() {
        mark_initializer(program, &program.symbols[id as usize], &mut |target| {
            mark(target, &mut live, &mut work)
        })?;
    }
    let old_size = program.order.len();
    let mut kept = 0;
    for index in 0..old_size {
        let id = program.order[index];
        let symbol = &mut program.symbols[id as usize];
        if live[id as usize] == 0 && private_constant_data(symbol) {
            program.globals[symbol.detail as usize].init = GlobalInit::Zero;
            symbol.kind = SymbolKind::GlobalDeclaration;
        } else {
            program.order[kept] = id;
            kept += 1;
        }
    }
    program.order.truncate(kept);
    Ok(kept != old_size)
}

pub fn prune_unreachable(
    program: &mut Program,
    stats: &mut OptimizerStats,
    include_private_data: bool,
    literal_assembly_roots: bool,
) -> Result<u32, BadAlloc> {
    let mut live = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut live, program.symbols.len(), 0u8));
    let mut work = Vec::new();
    let mut aliases = Vec::new();
    if !program.aliases.is_empty()
        && super::lowir_program_cpp::object_alias_targets(program, &[], &mut aliases)? != kNoId
    {
        aliases.clear();
    }
    // Ephemeral parameters represent the lambda's captured mutable vectors.
    // Their owners and scope remain the same across LIFO worklist demands.
    let mark = {
        #[inline(always)]
        |mut s: SymbolId, live: &mut Vec<u8>, work: &mut Vec<SymbolId>| {
            while (s as usize) < live.len() && live[s as usize] == 0 {
                live[s as usize] = 1;
                if is_definition(program, s)
                    || (include_private_data
                        && program.symbols[s as usize].kind == SymbolKind::GlobalDefinition)
                {
                    crate::compat::cpp_try!(vector::push(work, s));
                }
                if aliases.is_empty() || aliases[s as usize] == kNoId {
                    break;
                }
                s = aliases[s as usize];
            }
            Ok(())
        }
    };
    for &s in &program.order {
        if (is_definition(program, s) && !discardable(program, s))
            || (include_private_data
                && program.symbols[s as usize].kind == SymbolKind::GlobalDefinition
                && !private_c_data(&program.symbols[s as usize]))
        {
            crate::compat::cpp_try!(mark(s, &mut live, &mut work));
        }
    }
    crate::compat::cpp_try!(mark_data_references(
        program,
        |s| { mark(s, &mut live, &mut work) },
        &aliases,
        !include_private_data,
        literal_assembly_roots,
    ));
    if include_private_data {
        for alias in &program.aliases {
            if program.symbols[alias.target as usize].kind == SymbolKind::GlobalDefinition {
                mark(alias.target, &mut live, &mut work)?;
            }
        }
    }
    while !work.is_empty() {
        let s = *work.last().unwrap();
        work.pop();
        let symbol = &program.symbols[s as usize];
        if symbol.kind == SymbolKind::GlobalDefinition {
            mark_initializer(program, symbol, &mut |target| {
                mark(target, &mut live, &mut work)
            })?;
            continue;
        }
        let body = program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("definition owns a body");
        let instructions = InstructionWindow::new(body);
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while let Some(inst) = instructions.link(i) {
                crate::compat::cpp_try!(for_each_operand_const(
                    body,
                    inst,
                    #[inline(always)]
                    |v| {
                        if v.is(ValueKind::Symbol) {
                            crate::compat::cpp_try!(mark(v.index, &mut live, &mut work));
                        }
                        Ok(())
                    },
                ));
                i = inst.next;
            }
        }
    }
    for entry in &program.equivalent_entries {
        if !is_definition(program, entry.symbol)
            || !is_definition(program, entry.target)
            || live[entry.symbol as usize] == live[entry.target as usize]
            || !program.same_entry_abi(entry.symbol, entry.target)
        {
            continue;
        }
        let a = &program.symbols[entry.symbol as usize];
        let b = &program.symbols[entry.target as usize];
        if a.metadata.facts.binding != SBM_WEAK
            || b.metadata.facts.binding != SBM_WEAK
            || (a.metadata.facts.flags | b.metadata.facts.flags) & SF_REPLACEABLE.0 != 0
        {
            continue;
        }
        let kept = if live[entry.symbol as usize] != 0 {
            entry.symbol
        } else {
            entry.target
        };
        let dropped = if live[entry.symbol as usize] != 0 {
            b
        } else {
            a
        };
        let object = if dropped.metadata.object != 0 {
            dropped.metadata.object
        } else {
            dropped.name
        };
        vector::push(
            &mut program.aliases,
            ObjectAlias {
                object,
                target: kept,
            },
        )?;
    }
    let removed = remove_dead_definitions(program, &live, include_private_data)?;
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.functions_pruned = stats.functions_pruned.wrapping_add(removed as u64);
    }
    #[cfg(feature = "telemetry-off")]
    stats.functions_pruned.add_value(removed as u64);
    Ok(removed)
}

/// Drop definitions in place so symbol IDs remain stable for other passes.
pub(super) fn remove_dead_definitions(
    program: &mut Program,
    live: &[u8],
    include_private_data: bool,
) -> Result<u32, BadAlloc> {
    let mut removed = 0u32;
    let mut order = Vec::new();
    for &s in &program.order {
        if include_private_data
            && live[s as usize] == 0
            && private_c_data(&program.symbols[s as usize])
        {
            let symbol = &mut program.symbols[s as usize];
            program.globals[symbol.detail as usize].init = GlobalInit::Zero;
            symbol.kind = SymbolKind::GlobalDeclaration;
            continue;
        }
        if is_definition(program, s) && live[s as usize] == 0 {
            let symbol = &mut program.symbols[s as usize];
            program.functions[symbol.detail as usize].body.reset(None);
            symbol.kind = SymbolKind::FunctionDeclaration;
            removed = removed.wrapping_add(1);
            continue;
        }
        crate::compat::cpp_try!(vector::push(&mut order, s));
    }
    mem::swap(&mut program.order, &mut order);
    let mut kept_thunks = 0usize;
    for k in 0..program.jump_thunks.len() {
        let thunk = program.jump_thunks[k];
        if is_definition(program, thunk.symbol) {
            program.jump_thunks[kept_thunks] = thunk;
            kept_thunks += 1;
        }
    }
    program.jump_thunks.truncate(kept_thunks);
    // Equivalence grants sharing of retained implementations; it is not a root.
    let mut kept_entries = 0usize;
    for k in 0..program.equivalent_entries.len() {
        let entry = program.equivalent_entries[k];
        if is_definition(program, entry.symbol)
            && is_definition(program, entry.target)
            && program.same_entry_abi(entry.symbol, entry.target)
        {
            program.equivalent_entries[kept_entries] = entry;
            kept_entries += 1;
        }
    }
    program.equivalent_entries.truncate(kept_entries);
    if removed != 0 {
        let mut aliases = Vec::new();
        for alias in &program.aliases {
            if program.symbols[alias.target as usize].kind != SymbolKind::FunctionDeclaration
                || !((alias.target as usize) < live.len()
                    && live[alias.target as usize] == 0
                    && discardable(program, alias.target))
            {
                crate::compat::cpp_try!(vector::push(&mut aliases, *alias));
            }
        }
        mem::swap(&mut program.aliases, &mut aliases);
    }
    Ok(removed)
}
