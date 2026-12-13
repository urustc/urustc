//! Translation of dev/src/machine/exception_layout.cpp.
use super::{
    function_ir_h::{BF_HANDLER, Cfg, build_cfg_light},
    lowir_instruction_h::{SymbolId, kNoId},
    lowir_program_h::Program,
    machine_exception_analysis_h::{Error, ExceptionBlock, ExceptionGraph},
    machine_exception_layout_h::ExceptionLayout,
    machine_exception_regions_cpp::exception_entry_selector,
};
use crate::compat::vector;

pub fn analyze_exception_layout(
    program: &Program,
    symbol: SymbolId,
    plan: &mut ExceptionLayout,
    rematch: bool,
) -> Result<(), Error> {
    let body = program.functions[program.symbols[symbol as usize].detail as usize]
        .body
        .get()
        .expect("exception layout requires a function definition");
    let mut cfg = Cfg::default();
    build_cfg_light(program, body, &mut cfg)?;
    vector::assign(&mut plan.layout_of, body.blocks.len(), kNoId)?;
    for (b, &block) in body.layout.iter().enumerate() {
        plan.layout_of[block as usize] = b as u32;
    }
    for &b in &body.layout {
        let index = b as usize;
        vector::push(
            &mut plan.analysis.blocks_,
            ExceptionBlock {
                id: b,
                reachable: cfg.reachable(b),
                handler: cfg.flags[index] & BF_HANDLER != 0,
            },
        )?;
        vector::push(&mut plan.succ_first, plan.succs.len() as u32)?;
        vector::push(&mut plan.handler_first, plan.handlers.len() as u32)?;
        vector::push(&mut plan.pred_first, plan.preds.len() as u32)?;
        for k in cfg.succ.offsets()[index]..cfg.succ.offsets()[index + 1] {
            vector::push(
                &mut plan.succs,
                plan.layout_of[cfg.succ.targets()[k as usize] as usize],
            )?;
        }
        for k in cfg.handler.offsets()[index]..cfg.handler.offsets()[index + 1] {
            vector::push(
                &mut plan.handlers,
                plan.layout_of[cfg.handler.targets()[k as usize] as usize],
            )?;
        }
        for k in cfg.pred.offsets()[index]..cfg.pred.offsets()[index + 1] {
            vector::push(
                &mut plan.preds,
                plan.layout_of[cfg.pred.targets()[k as usize] as usize],
            )?;
        }
    }
    vector::push(&mut plan.succ_first, plan.succs.len() as u32)?;
    vector::push(&mut plan.handler_first, plan.handlers.len() as u32)?;
    vector::push(&mut plan.pred_first, plan.preds.len() as u32)?;
    let graph = ExceptionGraph {
        layout_of: &plan.layout_of,
        succ_first: &plan.succ_first,
        succs: &plan.succs,
        preds_first: &plan.pred_first,
        preds: &plan.preds,
        handler_first: &plan.handler_first,
        handlers: &plan.handlers,
    };
    plan.analysis
        .analyze(program, symbol, body, graph, &mut plan.tables, rematch)?;
    vector::assign(&mut plan.entry_selectors, body.blocks.len(), 0)?;
    vector::assign(&mut plan.landing_blocks, plan.tables.landings.len(), kNoId)?;
    for (b, &block) in body.layout.iter().enumerate() {
        plan.entry_selectors[block as usize] =
            exception_entry_selector(body, block, plan.analysis.blocks_[b].handler);
        let landing = plan.analysis.eh_landing_index_[b];
        if landing != kNoId {
            plan.landing_blocks[landing as usize] = block;
        }
    }
    Ok(())
}
