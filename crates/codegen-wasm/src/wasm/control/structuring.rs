//! Translation of dev/src/wasm/control.cpp.
use super::{
    function_ir_cpp::build_cfg,
    function_ir_h::Cfg,
    loops_cpp::find_loops,
    loops_h::LoopForest,
    lowir_instruction_h::kNoId,
    lowir_program_h::{FunctionBody, Program},
    wasm_control_h::ControlPlan,
    wasm_control_regions_cpp::order_control_region,
};
use crate::compat::{BadAlloc, vector};

fn project(forest: &LoopForest, block: u32, owner: u32, blocks: u32) -> u32 {
    let mut inner = forest.innermost[block as usize];
    if inner == owner {
        return block;
    }
    while inner != kNoId && forest.loops[inner as usize].parent != owner {
        inner = forest.loops[inner as usize].parent;
    }
    if inner == kNoId {
        kNoId
    } else {
        blocks.wrapping_add(inner)
    }
}

pub fn structure_control(
    program: &Program,
    body: &FunctionBody,
    result: &mut ControlPlan,
    explicit_edges: Option<&Cfg>,
) -> Result<bool, BadAlloc> {
    let mut ordinary = Cfg::default();
    if explicit_edges.is_none() {
        build_cfg(program, body, &mut ordinary)?;
    }
    let cfg = explicit_edges.unwrap_or(&ordinary);
    let mut forest = LoopForest::default();
    find_loops(body, cfg, &mut forest)?;
    if forest.partial || forest.innermost.dropped.contains(&1) {
        return Ok(false);
    }
    let blocks = body.blocks.len() as u32;
    result.regions.clear();
    result.dispatch_region.clear();
    result.dispatch_case.clear();
    result.dispatch_children = 0;
    result.block_count = blocks;
    vector::resize_default(&mut result.regions, forest.loops.len() + 1)?;
    result.regions[0].header = body.layout[0];
    for (i, lp) in forest.loops.iter().enumerate() {
        result.regions[i + 1].header = lp.header;
        let parent = if lp.parent == kNoId { 0 } else { lp.parent + 1 };
        vector::push(
            &mut result.regions[parent as usize].children,
            blocks.wrapping_add(i as u32),
        )?;
    }
    for &block in &cfg.rpo {
        let owner = forest.innermost[block as usize];
        let region = if owner == kNoId { 0 } else { owner + 1 };
        vector::push(&mut result.regions[region as usize].children, block)?;
    }
    let mut edges = Vec::new();
    vector::resize_default(&mut edges, result.regions.len())?;
    for &block in &cfg.rpo {
        let mut owner = forest.innermost[block as usize];
        loop {
            let region = if owner == kNoId { 0 } else { owner + 1 };
            let from = project(&forest, block, owner, blocks);
            for i in cfg.succ.offsets()[block as usize]..cfg.succ.offsets()[block as usize + 1] {
                let successor = cfg.succ.targets()[i as usize];
                if owner != kNoId && successor == forest.loops[owner as usize].header {
                    continue;
                }
                let to = project(&forest, successor, owner, blocks);
                if to != kNoId && to != from {
                    vector::push(&mut edges[region as usize], (from, to))?;
                }
            }
            if owner == kNoId {
                break;
            }
            owner = forest.loops[owner as usize].parent;
        }
    }
    let mut indices = Vec::new();
    vector::resize(&mut indices, blocks as usize + forest.loops.len(), 0)?;
    // Appended local dispatch regions are cyclic by construction.
    for (i, edges) in edges.iter().enumerate() {
        if !order_control_region(result, i as u32, edges, cfg, &mut indices)? {
            return Ok(false);
        }
    }
    Ok(true)
}
