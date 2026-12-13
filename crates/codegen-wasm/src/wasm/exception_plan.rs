//! Translation of dev/src/wasm/exception_plan.cpp.
use super::{
    function_ir_h::{build_cfg_edges, is_eh_instruction},
    lowir_instruction_h::{SymbolId, kNoId},
    lowir_program_h::{FunctionBody, Program},
    lowir_types_h::{ExceptionAbi, Opcode},
    machine_exception_analysis_h::{Error as AnalysisError, ExceptionAnalysis},
    machine_exception_layout_h::analyze_exception_layout,
    machine_exception_tables_h::ExceptionTables,
    wasm_bytes_h::Bytes,
    wasm_exceptions_h::ExceptionPlan,
    wasm_mir_h::{Error, Relocation, RelocationKind, WasmError},
    wasm_object_h::{Object, ObjectData, ObjectSymbol},
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};
use std::ffi::CStr;

fn lsda(tables: &ExceptionTables, data: &mut ObjectData) -> Result<(), Error> {
    let mut actions = Bytes::default();
    let mut calls = Bytes::default();
    for landing in &tables.landings {
        let cleanup = landing.count == 0
            || (landing.count == 1 && tables.filters[landing.first as usize] == 0);
        calls.unsigned_leb(0)?;
        calls.unsigned_leb(if cleanup {
            0
        } else {
            actions.data.len() as u64 + 1
        })?;
        if !cleanup {
            for k in 0..landing.count {
                actions
                    .signed_leb(tables.filters[landing.first.wrapping_add(k) as usize] as i64)?;
                actions.signed_leb(if k + 1 == landing.count { 0 } else { 1 })?;
            }
        }
    }
    let mut rest = Bytes::default();
    rest.byte(1)?;
    rest.unsigned_leb(calls.data.len() as u64)?;
    rest.append(&calls)?;
    rest.append(&actions)?;
    let out = &mut data.contents.bytes;
    out.byte(0xff)?;
    if tables.types.is_empty() && tables.specs.is_empty() {
        out.byte(0xff)?;
        out.append(&rest)?;
        return Ok(());
    }
    out.byte(0)?;
    let padding = (4 - (7 + rest.data.len()) % 4) % 4;
    let mut offset = (rest.data.len() + padding + 4 * tables.types.len()) as u32;
    for i in 0..5 {
        out.byte(((offset & 127) | if i == 4 { 0 } else { 128 }) as u8)?;
        offset >>= 7;
    }
    out.append(&rest)?;
    for _ in 0..padding {
        out.byte(0)?;
    }
    for k in (0..tables.types.len()).rev() {
        if tables.types[k] != kNoId {
            vector::push(
                &mut data.contents.relocations,
                Relocation {
                    kind: RelocationKind::MemoryAddressI32,
                    offset: out.data.len() as u32,
                    index: tables.types[k],
                    addend: 0,
                },
            )?;
        }
        out.fixed(0, 4)?;
    }
    for &byte in &tables.specs {
        out.byte(byte)?;
    }
    Ok(())
}

fn control_edges(body: &FunctionBody, plan: &mut ExceptionPlan) -> Result<(), BadAlloc> {
    let mut placed = Vec::new();
    let mut edges = Vec::new();
    let mut seen = Vec::new();
    vector::assign(&mut seen, body.blocks.len(), kNoId)?;
    for (b, &block) in body.layout.iter().enumerate() {
        if plan.layout.analysis.live_sites()[b] == 0 {
            continue;
        }
        vector::push(&mut placed, block)?;
        let mut add = |to: u32| -> Result<(), BadAlloc> {
            if seen[to as usize] != block {
                seen[to as usize] = block;
                vector::push(&mut edges, (block, to))?;
            }
            Ok(())
        };
        let last = body.blocks[block as usize].last as usize;
        let term = &body.instructions[last];
        if term.op != Opcode::Jump || plan.layout.analysis.eh_sites_[last] == 0 {
            for k in plan.layout.succ_first[b]..plan.layout.succ_first[b + 1] {
                add(body.layout[plan.layout.succs[k as usize] as usize])?;
            }
        }
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let site = plan.layout.analysis.eh_sites_[i as usize];
            if (inst.op == Opcode::Call || inst.op == Opcode::Throw) && site != 0 {
                add(plan.layout.landing_blocks[(site - 1) as usize])?;
            }
            if (inst.op == Opcode::Resume || inst.op == Opcode::Jump)
                && site != 0
                && site != ExceptionAnalysis::kResumeTerminal
            {
                add(body.layout[(site - 1) as usize])?;
            }
            i = inst.next;
        }
    }
    build_cfg_edges(body, &placed, &edges, &mut plan.control)
}

pub fn prepare_exception_plan(
    program: &Program,
    symbol: SymbolId,
    object: &mut Object,
    symbols: &mut Vec<u32>,
    group: u32,
    plan: &mut ExceptionPlan,
) -> Result<(), Error> {
    let body = program.functions[program.symbols[symbol as usize].detail as usize]
        .body
        .get()
        .expect("Wasm exception plan requires a function definition");
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let op = inst.op;
            if program.exception_abi == ExceptionAbi::Opaque
                && (op == Opcode::EhCatch || op == Opcode::EhFilter)
            {
                return Err(WasmError::from_literal(
                    b"typed catches require the C++ exception ABI",
                )?
                .into());
            }
            if program.exception_abi == ExceptionAbi::Cxx && op == Opcode::Throw {
                return Err(WasmError::from_literal(
                    b"opaque throw requires the opaque exception ABI",
                )?
                .into());
            }
            plan.active = plan.active || is_eh_instruction(op);
            i = inst.next;
        }
    }
    if !plan.active {
        return Ok(());
    }
    match analyze_exception_layout(program, symbol, &mut plan.layout, true) {
        Ok(()) => {}
        Err(AnalysisError::Exception(error)) => {
            return Err(WasmError::from_literal(error.0.what().to_bytes())?.into());
        }
        Err(AnalysisError::Allocation(error)) => return Err(error.into()),
        Err(AnalysisError::String(error)) => return Err(error.into()),
    }
    control_edges(body, plan)?;
    if plan.layout.tables.landings.is_empty() || program.exception_abi != ExceptionAbi::Cxx {
        return Ok(());
    }
    let mut data = ObjectData {
        alignment: 2,
        ..Default::default()
    };
    let mut name = ByteString::from_bytes(b".gcc_except_table.")?;
    let function = &program.symbols[symbol as usize];
    let object_name = if function.metadata.object != 0 {
        function.metadata.object
    } else {
        function.name
    };
    name.append(program.spelling_cstr(object_name).to_bytes())?;
    data.name.move_assign(name);
    lsda(&plan.layout.tables, &mut data)?;
    let table = ObjectSymbol {
        kind: 1,
        flags: 2,
        name: ByteString::from_bytes(data.name.as_bytes())?,
        index: object.data.len() as u32,
        size: data.contents.bytes.data.len() as u32,
        ..Default::default()
    };
    if group != kNoId {
        vector::push(&mut object.groups[group as usize].members, (0, table.index))?;
    }
    plan.lsda_symbol = symbols.len() as u32;
    vector::push(symbols, object.symbols.len() as u32)?;
    vector::push(&mut object.symbols, table)?;
    vector::push(&mut object.data, data)?;
    Ok(())
}
