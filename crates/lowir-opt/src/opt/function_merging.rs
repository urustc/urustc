//! Fold definitions with indistinguishable bodies and unobservable addresses.
//! Dense function numbers are in program order, including every tie break.
use super::call_graph_h::{CallGraph, build_call_graph, discardable, this_adjusting_thunk};
use super::function_ir_h::{InstructionWindow, for_each_operand_const, instruction_count};
use super::ir_symbol_model_h::SF_REPLACEABLE;
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_program_h::{FunctionBody, Program, SymbolKind};
use super::lowir_types_h::{Opcode, ValueKind};
use super::optimizer_h::OptimizerStats;
use super::telemetry_h::Counter;
use crate::compat::{BadAlloc, vector};
use std::hash::{DefaultHasher, Hash, Hasher};

fn body_of(program: &Program, symbol: SymbolId) -> &FunctionBody {
    program.functions[program.symbols[symbol as usize].detail as usize]
        .body
        .get()
        .expect("call graph definition")
}

/// One encoding for both hashing and exact comparison. Only two scratch
/// buffers survive between comparisons, even for a very large unit.
#[derive(Default, PartialEq, Eq)]
struct BodyKey(Vec<u64>);

/// Where the words of an encoding go: into a buffer to be compared, or
/// into a running hash that keeps none of them.
trait Words {
    fn add(&mut self, words: &[u64]) -> Result<(), BadAlloc>;
}

impl Words for BodyKey {
    fn add(&mut self, words: &[u64]) -> Result<(), BadAlloc> {
        self.0.try_reserve(words.len()).map_err(|_| BadAlloc)?;
        self.0.extend_from_slice(words);
        Ok(())
    }
}

/// Every function of a unit is hashed and few are compared, so the hash
/// takes a rotation and a multiplication for a word. Equal hashes are
/// only candidates: the buffers decide.
#[derive(Default)]
struct KeyHash(u64);

impl Words for KeyHash {
    #[inline]
    fn add(&mut self, words: &[u64]) -> Result<(), BadAlloc> {
        for &word in words {
            self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        Ok(())
    }
}

impl KeyHash {
    fn finish(&self) -> u64 {
        let mixed = (self.0 ^ (self.0 >> 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        mixed ^ (mixed >> 29)
    }
}

struct Encoding<'w, W: Words>(&'w mut W);

impl<W: Words> Encoding<'_, W> {
    fn add(&mut self, words: &[u64]) -> Result<(), BadAlloc> {
        self.0.add(words)
    }

    fn header(&mut self, program: &Program, id: SymbolId) -> Result<(), BadAlloc> {
        let symbol = &program.symbols[id as usize];
        let function = &program.functions[symbol.detail as usize];
        let sig = &program.signatures[function.signature as usize];
        let facts = symbol.metadata.facts;
        let boundary = sig.boundary;
        let shape = boundary.result_shape;
        self.add(&[
            u64::from_le_bytes([
                facts.role.0,
                facts.linkage.0,
                facts.binding.0,
                facts.storage.0,
                facts.visibility.0,
                facts.flags,
                facts.no_builtin as u8,
                0,
            ]),
            symbol.metadata.section as u64,
            symbol.metadata.tls_for as u64,
            sig.result.0,
            sig.parameter_count as u64,
            u64::from_le_bytes([
                boundary.arity.0,
                boundary.effects.0,
                boundary.unwind.0,
                boundary.returns.0,
                boundary.repeatable as u8,
                boundary.noalias_result as u8,
                boundary.this_return as u8,
                boundary.result_classes,
            ]),
            shape.count as u64,
            shape.element.0 as u64,
            shape.reserved as u64,
        ])?;
        for param in program.parameter_list(sig) {
            let m = param.metadata;
            self.add(&[
                param.r#type.0,
                m.pass.0 as u64,
                m.alias.0 as u64,
                m.classes as u64,
                m.shape.count as u64,
                m.shape.element.0 as u64,
                m.shape.reserved as u64,
                m.object_bytes,
            ])?;
        }
        Ok(())
    }

    fn locals(&mut self, body: &FunctionBody) -> Result<(), BadAlloc> {
        self.add(&[
            body.parameter_count as u64,
            body.construction_state as u64,
            body.pointer_bytes as u64,
            body.layout.len() as u64,
            body.argument_facts.len() as u64,
            body.temps.len() as u64,
            body.slots.len() as u64,
            body.blocks.len() as u64,
        ])?;
        for &b in &body.layout {
            self.add(&[b as u64])?;
        }
        for fact in &body.argument_facts {
            self.add(&[
                fact.call as u64,
                fact.argument as u64,
                fact.classes as u64,
                fact.kind as u64,
                fact.count as u64,
            ])?;
        }
        for t in &body.temps {
            self.add(&[t.r#type.0, t.kind.0 as u64])?;
        }
        for s in &body.slots {
            self.add(&[s.r#type.0, s.kind.0 as u64, s.index as u64])?;
        }
        for b in &body.blocks {
            self.add(&[b.kind.0 as u64, b.first as u64, b.last as u64])?;
        }
        Ok(())
    }

    fn function(&mut self, program: &Program, graph: &CallGraph, f: u32) -> Result<(), BadAlloc> {
        let id = graph.functions[f as usize];
        let body = body_of(program, id);
        self.header(program, id)?;
        self.locals(body)?;
        let instructions = InstructionWindow::new(body);
        for &block in &body.layout {
            let mut next = body.blocks[block as usize].first;
            while let Some(inst) = instructions.link(next) {
                // An explicitly typed call also compares its stored signature
                // ID in immediate. Leave distinct IDs in separate groups.
                self.add(&[
                    u64::from_le_bytes([inst.op.0, inst.sub, inst.flags, inst.order.0, 0, 0, 0, 0]),
                    inst.result as u64,
                    inst.next as u64,
                    inst.r#type.0,
                    inst.immediate as u64,
                    inst.extra_first as u64,
                    inst.extra_count as u64,
                ])?;
                let mut direct = inst.op == Opcode::Call;
                for_each_operand_const(body, inst, |value| {
                    let callee = direct
                        && value.kind == ValueKind::Symbol
                        && graph.function_of(value.index) != kNoId;
                    direct = false;
                    self.add(&[value.kind.0 as u64, value.float_kind.0 as u64])?;
                    if matches!(value.kind, ValueKind::Integer | ValueKind::Float) {
                        let literal = body.literals[value.index as usize];
                        self.add(&[literal.low, literal.high])
                    } else {
                        // Every placeholder corresponds to one edge, in graph order.
                        self.add(&[if callee { u64::MAX } else { value.index as u64 }])
                    }
                })?;
                next = inst.next;
            }
        }
        Ok(())
    }
}

impl BodyKey {
    fn set(&mut self, program: &Program, graph: &CallGraph, f: u32) -> Result<(), BadAlloc> {
        self.0.clear();
        Encoding(self).function(program, graph, f)
    }
}

fn hashed(program: &Program, graph: &CallGraph, f: u32) -> Result<u64, BadAlloc> {
    let mut hash = KeyHash::default();
    Encoding(&mut hash).function(program, graph, f)?;
    Ok(hash.finish())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Member {
    key: u64,
    function: u32,
}

fn hash(value: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

fn same_key(a: &Member, b: &Member) -> bool {
    a.key == b.key
}

fn group_candidates(
    program: &Program,
    graph: &CallGraph,
    classes: &mut [u32],
) -> Result<Vec<Member>, BadAlloc> {
    let mut members = Vec::new();
    vector::reserve(&mut members, graph.functions.len())?;
    for (f, &id) in graph.functions.iter().enumerate() {
        let facts = program.symbols[id as usize].metadata.facts;
        let body = body_of(program, id);
        if facts.flags & SF_REPLACEABLE.0 != 0
            || !body.code_labels.is_empty()
            || this_adjusting_thunk(program, id)
        {
            continue;
        }
        let key = hash(&(
            body.parameter_count,
            instruction_count(body),
            body.blocks.len(),
            facts.binding.0,
        ));
        members.push(Member {
            key,
            function: f as u32,
        });
    }
    members.sort_unstable();
    for bucket in members.chunk_by_mut(same_key) {
        if bucket.len() == 1 {
            bucket[0].function = kNoId;
            continue;
        }
        for member in bucket {
            member.key = hashed(program, graph, member.function)?;
        }
    }
    members.retain(|m| m.function != kNoId);
    members.sort_unstable();
    // Most functions are alone under their hash and are never encoded
    // into a buffer.
    let mut left = BodyKey::default();
    let mut right = BodyKey::default();
    for bucket in members.chunk_by(same_key) {
        // A hash collision may contain multiple exact groups.
        for (i, pivot) in bucket.iter().enumerate().take(bucket.len() - 1) {
            if classes[pivot.function as usize] != pivot.function {
                continue;
            }
            left.set(program, graph, pivot.function)?;
            for other in &bucket[i + 1..] {
                if classes[other.function as usize] == other.function {
                    right.set(program, graph, other.function)?;
                    if left == right {
                        classes[other.function as usize] = pivot.function;
                    }
                }
            }
        }
    }
    for m in &mut members {
        m.key = classes[m.function as usize] as u64;
    }
    members.sort_unstable();
    Ok(members)
}

/// Start with the coarsest exact body partition. Split it using a snapshot of
/// callee classes until stable, including through cycles of recursive calls.
fn refine(graph: &CallGraph, members: &mut [Member], classes: &mut [u32]) -> Result<(), BadAlloc> {
    let mut edges = Vec::new();
    vector::reserve(&mut edges, graph.callees.len())?;
    loop {
        edges.clear();
        edges.extend(graph.callees.iter().map(|&g| classes[g as usize]));
        let calls = |m: &Member| {
            let f = m.function as usize;
            &edges[graph.callee_first[f] as usize..graph.callee_first[f + 1] as usize]
        };
        let mut split = false;
        for group in members.chunk_by_mut(same_key) {
            if group.len() < 2 || group[1..].iter().all(|m| calls(m) == calls(&group[0])) {
                continue;
            }
            split = true;
            group.sort_unstable_by(|a, b| calls(a).cmp(calls(b)).then(a.function.cmp(&b.function)));
            for part in group.chunk_by_mut(|a, b| calls(a) == calls(b)) {
                let first = part[0].function;
                for m in part {
                    m.key = first as u64;
                    classes[m.function as usize] = first;
                }
            }
        }
        if !split {
            return Ok(());
        }
    }
}

fn protect_entries(program: &Program, graph: &mut CallGraph) {
    let mut protect = |symbol| {
        let f = graph.function_of(symbol);
        if f != kNoId {
            graph.observed[f as usize] = 1;
        }
    };
    for alias in &program.aliases {
        protect(alias.target);
    }
    for entry in &program.equivalent_entries {
        protect(entry.symbol);
        protect(entry.target);
    }
    for thunk in &program.jump_thunks {
        protect(thunk.symbol);
        protect(thunk.target);
    }
}

fn count(counter: &mut Counter, n: u64) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        *counter = counter.wrapping_add(n);
    }
    #[cfg(feature = "telemetry-off")]
    counter.add_value(n);
}

fn apply(
    program: &mut Program,
    graph: &CallGraph,
    members: &[Member],
    stats: &mut OptimizerStats,
) -> Result<u32, BadAlloc> {
    let mut targets = Vec::new();
    let mut live = Vec::new();
    vector::assign(&mut targets, program.symbols.len(), kNoId)?;
    vector::assign(&mut live, program.symbols.len(), 1u8)?;
    let symbol = |m: &Member| graph.functions[m.function as usize];
    let observed = |m: &Member| graph.observed[m.function as usize] != 0;
    let mut merged = 0;
    for group in members.chunk_by(same_key).filter(|g| g.len() > 1) {
        let keep = group
            .iter()
            .find(|m| observed(m) || !discardable(program, symbol(m)))
            .unwrap_or(&group[0]);
        for m in group {
            let id = symbol(m);
            if id == symbol(keep) {
                continue;
            }
            // Count only the extra copies. A strong definition cannot be
            // discarded even if its address is otherwise unobserved.
            if !discardable(program, id) {
                count(&mut stats.duplicates_retained_binding, 1);
            } else if observed(m) {
                count(&mut stats.duplicates_observed, 1);
            } else {
                targets[id as usize] = symbol(keep);
                live[id as usize] = 0;
                merged += 1;
                count(
                    &mut stats.instructions_merged,
                    instruction_count(body_of(program, id)),
                );
            }
        }
    }
    if merged == 0 {
        return Ok(0);
    }
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if symbol.kind == SymbolKind::FunctionDefinition
            && live[id as usize] != 0
            && let Some(body) = program.functions[symbol.detail as usize].body.get_mut()
        {
            super::object_aliases_cpp::rewrite_body(body, &targets);
        }
        #[cfg(debug_assertions)]
        if symbol.kind == SymbolKind::GlobalDefinition {
            super::call_graph_cpp::mark_initializer(program, symbol, &mut |s| {
                debug_assert_eq!(targets[s as usize], kNoId);
                Ok(())
            })?;
        }
    }
    let removed = super::call_graph_cpp::remove_dead_definitions(program, &live, false)?;
    debug_assert_eq!(merged, removed);
    count(&mut stats.functions_merged, removed as u64);
    Ok(removed)
}

pub(super) fn merge_identical_functions(
    program: &mut Program,
    stats: &mut OptimizerStats,
) -> Result<u32, BadAlloc> {
    let mut graph = CallGraph::default();
    build_call_graph(program, &mut graph, false)?;
    protect_entries(program, &mut graph);
    let mut classes = Vec::new();
    vector::reserve(&mut classes, graph.functions.len())?;
    classes.extend(0..graph.functions.len() as u32);
    let mut members = group_candidates(program, &graph, &mut classes)?;
    if !members.windows(2).any(|w| same_key(&w[0], &w[1])) {
        return Ok(0);
    }
    refine(&graph, &mut members, &mut classes)?;
    apply(program, &graph, &members, stats)
}

#[cfg(test)]
#[path = "function_merging/tests.rs"]
mod tests;
