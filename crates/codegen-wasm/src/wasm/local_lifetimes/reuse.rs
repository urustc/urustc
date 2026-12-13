//! Translation of dev/src/wasm/local_lifetimes.cpp.

use super::{
    machine_interval_slots_h::IntervalSlots,
    machine_model_h::MayThrow,
    wasm_mir_h::{CatchKind, Function, Instruction, Op, ValueType, effects, is_reference},
};
use crate::compat::{BadAlloc, sort, vector};

const none: u32 = !0;

fn local_op(op: Op) -> bool {
    op == Op::LocalGet || op == Op::LocalSet || op == Op::LocalTee
}

fn stops(op: Op) -> bool {
    op == Op::Br
        || op == Op::BrTable
        || op == Op::Else
        || op == Op::Return
        || op == Op::Unreachable
        || op == Op::ReturnCallIndirect
        || op == Op::Throw
        || op == Op::ThrowRef
}

#[derive(Clone, Copy)]
struct Edge {
    from: u32,
    to: u32,
}

#[derive(Default)]
struct Graph {
    predecessors: Vec<u32>,
    predecessor_first: Vec<u32>,
    first: Vec<u32>,
    block: Vec<u32>,
}

#[derive(Default)]
struct Handlers {
    targets: Vec<u32>,
    first: Vec<u32>,
}

impl Handlers {
    fn enter(
        &mut self,
        function: &Function,
        inst: &Instruction,
        labels: &[u32],
    ) -> Result<(), BadAlloc> {
        vector::push(&mut self.first, self.targets.len() as u32)?;
        let first = inst.operands.first;
        let mut at = first.wrapping_add(2);
        for _ in 0..function.operands[first.wrapping_add(1) as usize] {
            let kind = CatchKind(function.operands[at as usize] as u8);
            at = at.wrapping_add(1);
            if kind == CatchKind::Tag || kind == CatchKind::TagRef {
                at = at.wrapping_add(1);
            }
            let depth = function.operands[at as usize];
            at = at.wrapping_add(1);
            vector::push(&mut self.targets, labels[labels.len() - 1 - depth as usize])?;
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.targets.truncate(*self.first.last().unwrap() as usize);
        self.first.pop();
    }
}

// Resolve enclosing labels, including the function label, before partitioning
// the instruction stream. Catch depths are relative to the outer labels.
fn control_edges(function: &Function, edges: &mut Vec<Edge>) -> Result<bool, BadAlloc> {
    let size = function.instructions.len() as u32;
    let mut open = Vec::new();
    vector::resize(&mut open, 1, size)?;
    let mut end = Vec::new();
    vector::resize(&mut end, size.wrapping_add(1) as usize, size)?;
    let mut other = Vec::new();
    vector::resize(&mut other, size as usize, none)?;
    let mut branches = Vec::new();
    let mut handlers = Handlers::default();
    for i in 0..size {
        let inst = &function.instructions[i as usize];
        if inst.op == Op::TryTable {
            handlers.enter(function, inst, &open)?;
        }
        if inst.op == Op::Block
            || inst.op == Op::Loop
            || inst.op == Op::If
            || inst.op == Op::TryTable
        {
            vector::push(&mut open, i)?;
        } else if inst.op == Op::End && open.len() > 1 {
            let label = *open.last().unwrap() as usize;
            end[label] = i.wrapping_add(1);
            if function.instructions[label].op == Op::TryTable {
                handlers.leave();
            }
            open.pop();
        } else if inst.op == Op::Else {
            let label = *open.last().unwrap();
            other[label as usize] = i.wrapping_add(1);
            vector::push(&mut branches, Edge { from: i, to: label })?;
        } else if inst.op == Op::Br || inst.op == Op::BrIf || inst.op == Op::BrTable {
            for k in 0..inst.operands.count {
                let depth = function.operands[inst.operands.first.wrapping_add(k) as usize];
                vector::push(
                    &mut branches,
                    Edge {
                        from: i,
                        to: open[open.len() - 1 - depth as usize],
                    },
                )?;
            }
        }
        if !handlers.targets.is_empty() && effects(inst.op) & MayThrow != 0 {
            for &target in &handlers.targets {
                vector::push(
                    &mut branches,
                    Edge {
                        from: i,
                        to: target,
                    },
                )?;
            }
        }
    }
    for edge in branches.iter() {
        let to = if edge.to < size && function.instructions[edge.to as usize].op == Op::Loop {
            edge.to.wrapping_add(1)
        } else {
            end[edge.to as usize]
        };
        vector::push(
            edges,
            Edge {
                from: edge.from,
                to,
            },
        )?;
    }
    for i in 0..size {
        let op = function.instructions[i as usize].op;
        if op == Op::If {
            let to = if other[i as usize] == none {
                end[i as usize]
            } else {
                other[i as usize]
            };
            vector::push(edges, Edge { from: i, to })?;
        }
        if stops(op) && op != Op::Br && op != Op::BrTable && op != Op::Else {
            vector::push(edges, Edge { from: i, to: size })?;
        }
    }
    Ok(true)
}

fn graph_for(function: &Function, graph: &mut Graph) -> Result<bool, BadAlloc> {
    let mut edges = Vec::new();
    if !control_edges(function, &mut edges)? {
        return Ok(false);
    }
    let size = function.instructions.len() as u32;
    let mut leader = Vec::new();
    vector::resize(&mut leader, size.wrapping_add(1) as usize, 0u8)?;
    leader[size as usize] = 1;
    leader[0] = 1;
    for edge in &edges {
        leader[edge.from.wrapping_add(1) as usize] = 1;
        leader[edge.to as usize] = 1;
    }
    vector::resize(&mut graph.block, size.wrapping_add(1) as usize, 0)?;
    for i in 0..size {
        if leader[i as usize] != 0 {
            vector::push(&mut graph.first, i)?;
        }
        graph.block[i as usize] = (graph.first.len() - 1) as u32;
    }
    let count = graph.first.len();
    vector::push(&mut graph.first, size)?;
    graph.block[size as usize] = count as u32;
    vector::assign(&mut graph.predecessor_first, count + 1, 0)?;
    let mut links = Vec::new();
    for b in 0..count.saturating_sub(1) {
        let next = graph.first[b + 1];
        if !stops(function.instructions[(next - 1) as usize].op) {
            vector::push(
                &mut edges,
                Edge {
                    from: next - 1,
                    to: next,
                },
            )?;
        }
    }
    for edge in &edges {
        if edge.to != size {
            vector::push(
                &mut links,
                Edge {
                    from: graph.block[edge.from as usize],
                    to: graph.block[edge.to as usize],
                },
            )?;
            let count = &mut graph.predecessor_first[links.last().unwrap().to as usize + 1];
            *count = count.wrapping_add(1);
        }
    }
    for i in 0..count {
        graph.predecessor_first[i + 1] =
            graph.predecessor_first[i + 1].wrapping_add(graph.predecessor_first[i]);
    }
    vector::resize(&mut graph.predecessors, links.len(), 0)?;
    let mut fill = Vec::new();
    vector::assign_copy(&mut fill, &graph.predecessor_first)?;
    for link in &links {
        let next = &mut fill[link.to as usize];
        graph.predecessors[*next as usize] = link.from;
        *next = next.wrapping_add(1);
    }
    Ok(true)
}

#[derive(Clone, Copy)]
struct Life {
    local: u32,
    first: u32,
    last: u32,
}

impl Life {
    fn new(index: u32) -> Self {
        Self {
            local: index,
            first: none,
            last: 0,
        }
    }
}

struct Accesses {
    positions: Vec<u32>,
    first: Vec<u32>,
}

impl Accesses {
    fn new(function: &Function) -> Result<Self, BadAlloc> {
        let mut first = Vec::new();
        vector::resize(&mut first, function.locals.len() + 1, 0u32)?;
        for inst in &function.instructions {
            if local_op(inst.op) {
                let count =
                    &mut first[function.operands[inst.operands.first as usize] as usize + 1];
                *count = count.wrapping_add(1);
            }
        }
        for i in 1..first.len() {
            first[i] = first[i].wrapping_add(first[i - 1]);
        }
        let mut positions = Vec::new();
        vector::resize(&mut positions, *first.last().unwrap() as usize, 0)?;
        let mut fill = Vec::new();
        vector::assign_copy(&mut fill, &first)?;
        for (i, inst) in function.instructions.iter().enumerate() {
            if local_op(inst.op) {
                let next = &mut fill[function.operands[inst.operands.first as usize] as usize];
                positions[*next as usize] = i as u32;
                *next = next.wrapping_add(1);
            }
        }
        Ok(Self { first, positions })
    }
}

// Follow predecessors only from a read before a write in the block.
fn lifetimes(function: &Function, graph: &Graph, lives: &mut Vec<Life>) -> Result<bool, BadAlloc> {
    let accesses = Accesses::new(function)?;
    let blocks = graph.first.len() - 1;
    let mut seen = Vec::new();
    vector::resize(&mut seen, blocks, none)?;
    let mut written = Vec::new();
    vector::resize(&mut written, blocks, none)?;
    let mut definition = Vec::new();
    vector::resize(&mut definition, blocks, 0)?;
    let mut work = Vec::new();
    let mut steps = 0u64;
    let budget = 32u64
        .wrapping_mul(
            function
                .instructions
                .len()
                .wrapping_add(graph.predecessors.len()) as u64,
        )
        .wrapping_add(1024);
    for local in function.parameter_count..function.locals.len() as u32 {
        vector::push(lives, Life::new(local))?;
        let life = lives.last_mut().unwrap();
        let mut last_block = none;
        for k in accesses.first[local as usize]..accesses.first[local as usize + 1] {
            let position = accesses.positions[k as usize];
            let block = graph.block[position as usize];
            life.first = life.first.min(position);
            life.last = position;
            if last_block != block && function.instructions[position as usize].op == Op::LocalGet {
                vector::push(&mut work, block)?;
                seen[block as usize] = local;
            }
            last_block = block;
            if function.instructions[position as usize].op != Op::LocalGet
                && written[block as usize] != local
            {
                written[block as usize] = local;
                definition[block as usize] = position;
            }
        }
        while let Some(block) = work.pop() {
            let b = block as usize;
            life.first = life.first.min(graph.first[b]);
            for p in graph.predecessor_first[b]..graph.predecessor_first[b + 1] {
                steps = steps.wrapping_add(1);
                if steps > budget {
                    return Ok(false);
                }
                let pred = graph.predecessors[p as usize] as usize;
                life.last = life.last.max(graph.first[pred + 1] - 1);
                life.first = life.first.min(if written[pred] == local {
                    definition[pred]
                } else {
                    graph.first[pred]
                });
                if written[pred] != local && seen[pred] != local {
                    seen[pred] = local;
                    vector::push(&mut work, pred as u32)?;
                }
            }
        }
    }
    Ok(true)
}

fn place(function: &mut Function, lives: &mut [Life]) -> Result<(), BadAlloc> {
    sort::sort(lives, |a, b| {
        a.first < b.first || (a.first == b.first && a.local < b.local)
    });
    let mut slots: [IntervalSlots; 8] = std::array::from_fn(|_| IntervalSlots::default());
    let mut mapping = Vec::new();
    vector::resize(&mut mapping, function.locals.len(), 0)?;
    let mut placed = Vec::new();
    vector::assign_copy(
        &mut placed,
        &function.locals[..function.parameter_count as usize],
    )?;
    for i in 0..function.parameter_count {
        mapping[i as usize] = i;
    }
    let group = |ty: ValueType| {
        if is_reference(ty) {
            if ty == ValueType::FuncRef {
                5
            } else if ty == ValueType::ExternRef {
                6
            } else {
                7
            }
        } else {
            0x7f - ty.0 as usize
        }
    };
    for life in lives {
        let ty = function.locals[life.local as usize];
        mapping[life.local as usize] =
            slots[group(ty)].assign::<BadAlloc>(life.first, life.last, || {
                let id = placed.len() as u32;
                vector::push(&mut placed, ty)?;
                Ok(id)
            })?;
    }
    for inst in &function.instructions {
        if local_op(inst.op) {
            let operand = &mut function.operands[inst.operands.first as usize];
            *operand = mapping[*operand as usize] as u64;
        }
    }
    vector::swap(&mut function.locals, &mut placed);
    Ok(())
}

pub fn reuse_locals(function: &mut Function) -> Result<(), BadAlloc> {
    if function.locals.len() < function.parameter_count.wrapping_add(2) as usize
        || function.instructions.is_empty()
    {
        return Ok(());
    }
    let mut graph = Graph::default();
    let mut lives = Vec::new();
    if graph_for(function, &mut graph)? && lifetimes(function, &graph, &mut lives)? {
        place(function, &mut lives)?;
    }
    Ok(())
}
