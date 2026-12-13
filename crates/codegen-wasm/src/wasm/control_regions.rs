//! Translation of dev/src/wasm/control_regions.cpp.
use super::{
    function_ir_h::Cfg,
    lowir_instruction_h::kNoId,
    wasm_control_h::{ControlPlan, Region},
};
use crate::compat::{BadAlloc, heap, sort, vector};

type Graph = Vec<Vec<u32>>;

fn topological(graph: &Graph, rank: &[u32]) -> Result<Vec<u32>, BadAlloc> {
    let mut incoming = Vec::new();
    vector::resize(&mut incoming, graph.len(), 0u32)?;
    let mut result = Vec::new();
    for edges in graph {
        for &to in edges {
            incoming[to as usize] = incoming[to as usize].wrapping_add(1);
        }
    }
    let mut ready = Vec::new();
    for i in 0..graph.len() {
        if incoming[i] == 0 {
            vector::push(&mut ready, (rank[i], i as u32))?;
            heap::push_heap(&mut ready, |a, b| a > b);
        }
    }
    while let Some(&(_, from)) = ready.first() {
        heap::pop_heap(&mut ready, |a, b| a > b);
        ready.pop();
        vector::push(&mut result, from)?;
        for &to in &graph[from as usize] {
            incoming[to as usize] = incoming[to as usize].wrapping_sub(1);
            if incoming[to as usize] == 0 {
                vector::push(&mut ready, (rank[to as usize], to))?;
                heap::push_heap(&mut ready, |a, b| a > b);
            }
        }
    }
    Ok(result)
}

fn components(graph: &Graph, component: &mut Vec<u32>) -> Result<Graph, BadAlloc> {
    let mut number = Vec::new();
    vector::resize(&mut number, graph.len(), kNoId)?;
    let mut low = Vec::new();
    vector::resize(&mut low, graph.len(), 0)?;
    let mut stack = Vec::new();
    let mut active = Vec::new();
    vector::resize(&mut active, graph.len(), 0u8)?;
    let mut frames = Vec::<(u32, u32)>::new();
    let mut result = Graph::new();
    vector::resize(component, graph.len(), 0)?;
    let mut next = 0u32;
    for root in 0..graph.len() as u32 {
        if number[root as usize] != kNoId {
            continue;
        }
        let mut enter = |node: u32,
                         number: &mut [u32],
                         low: &mut [u32],
                         active: &mut [u8],
                         stack: &mut Vec<u32>,
                         frames: &mut Vec<(u32, u32)>| {
            low[node as usize] = next;
            number[node as usize] = low[node as usize];
            next = next.wrapping_add(1);
            active[node as usize] = 1;
            vector::push(stack, node)?;
            vector::push(frames, (node, 0))
        };
        enter(
            root,
            &mut number,
            &mut low,
            &mut active,
            &mut stack,
            &mut frames,
        )?;
        while let Some((node, edge)) = frames.last_mut() {
            let node = *node as usize;
            if (*edge as usize) < graph[node].len() {
                let to = graph[node][*edge as usize];
                *edge += 1;
                if number[to as usize] == kNoId {
                    enter(
                        to,
                        &mut number,
                        &mut low,
                        &mut active,
                        &mut stack,
                        &mut frames,
                    )?;
                } else if active[to as usize] != 0 {
                    low[node] = low[node].min(number[to as usize]);
                }
                continue;
            }
            frames.pop();
            if let Some(&(parent, _)) = frames.last() {
                low[parent as usize] = low[parent as usize].min(low[node]);
            }
            if low[node] != number[node] {
                continue;
            }
            vector::push(&mut result, Vec::new())?;
            loop {
                let member = stack.pop().unwrap() as usize;
                active[member] = 0;
                component[member] = (result.len() - 1) as u32;
                vector::push(result.last_mut().unwrap(), member as u32)?;
                if member == node {
                    break;
                }
            }
        }
    }
    Ok(result)
}

fn dispatch_group(
    plan: &mut ControlPlan,
    members: &[u32],
    children: &[u32],
    rank: &[u32],
) -> Result<u32, BadAlloc> {
    let mut ordered = Vec::new();
    vector::assign_copy(&mut ordered, members)?;
    sort::sort(&mut ordered, |a, b| rank[a as usize] < rank[b as usize]);
    if plan.dispatch_region.is_empty() {
        vector::assign(&mut plan.dispatch_region, plan.block_count as usize, kNoId)?;
        vector::assign(&mut plan.dispatch_case, plan.block_count as usize, kNoId)?;
    }
    let id = plan.regions.len() as u32;
    vector::push(&mut plan.regions, Region::default())?;
    plan.regions[id as usize].dispatch = true;
    plan.regions[id as usize].header = plan.entry(children[ordered[0] as usize]);
    // Borrow the ranked list through publication of dispatch_children.
    for (i, &member) in ordered.iter().enumerate() {
        let child = children[member as usize];
        let entry = plan.entry(child) as usize;
        plan.dispatch_region[entry] = id;
        plan.dispatch_case[entry] = i as u32;
        vector::push(&mut plan.regions[id as usize].children, child)?;
    }
    plan.dispatch_children = plan.dispatch_children.wrapping_add(members.len() as u32);
    Ok(plan.block_count.wrapping_add(id).wrapping_sub(1))
}

pub(super) fn order_control_region(
    plan: &mut ControlPlan,
    region: u32,
    edges: &[(u32, u32)],
    cfg: &Cfg,
    indices: &mut [u32],
) -> Result<bool, BadAlloc> {
    let region = region as usize;
    let mut children = Vec::new();
    vector::assign_copy(&mut children, &plan.regions[region].children)?;
    let mut graph = Graph::new();
    vector::resize_default(&mut graph, children.len())?;
    let mut rank = Vec::new();
    for (i, &child) in children.iter().enumerate() {
        indices[child as usize] = i as u32;
        vector::push(&mut rank, cfg.rpo_index[plan.entry(child) as usize])?;
    }
    for &(from, to) in edges {
        vector::push(
            &mut graph[indices[from as usize] as usize],
            indices[to as usize],
        )?;
    }
    let mut order = topological(&graph, &rank)?;
    if order.len() == children.len() {
        for (i, &node) in order.iter().enumerate() {
            plan.regions[region].children[i] = children[node as usize];
        }
        return Ok(true);
    }
    let mut component = Vec::new();
    let groups = components(&graph, &mut component)?;
    let mut total = plan.dispatch_children;
    for group in &groups {
        if group.len() > 1
            && (group.len() > 32 || {
                total = total.wrapping_add(group.len() as u32);
                total > 128
            })
        {
            return Ok(false);
        }
    }
    let mut condensed = Graph::new();
    vector::resize_default(&mut condensed, groups.len())?;
    let mut nodes = Vec::new();
    let mut ranks = Vec::new();
    for group in &groups {
        let child = if group.len() == 1 {
            children[group[0] as usize]
        } else {
            dispatch_group(plan, group, &children, &rank)?
        };
        vector::push(&mut nodes, child)?;
        vector::push(&mut ranks, cfg.rpo_index[plan.entry(child) as usize])?;
    }
    for (from, successors) in graph.iter().enumerate() {
        for &to in successors {
            if component[from] != component[to as usize] {
                vector::push(
                    &mut condensed[component[from] as usize],
                    component[to as usize],
                )?;
            }
        }
    }
    order = topological(&condensed, &ranks)?;
    plan.regions[region].children.clear();
    for &i in &order {
        vector::push(&mut plan.regions[region].children, nodes[i as usize])?;
    }
    Ok(order.len() == groups.len())
}
