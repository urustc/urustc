use super::call_graph_h::{CallGraph, build_call_graph, discardable};
use super::function_ir_h::*;
use super::ir_symbol_model_h::{CAM_FIXED, PPM_DIRECT, SBM_INTERNAL};
use super::loops_cpp::locate;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::TempKind;
use super::lowir_object_classes_h::sysv_object_result_in_memory;
use super::lowir_program_h::{FunctionBody, Parameter, Program, SymbolKind, Temp};
use super::lowir_types_h::*;
use crate::compat::byte_string::StringError;
use crate::compat::{BadAlloc, vector};
use std::convert::Infallible;

#[repr(C)]
struct SnapshotRead {
    inst: InstId,
    word: u32,
}

#[repr(C)]
struct SnapshotSite {
    caller: u32,
    block: BlockId,
    call: InstId,
}

#[repr(C)]
struct SnapshotPlan {
    parameter: u32,
    copy: InstId,
    words: [Type; 6],
    offsets: [u32; 6],
    extent: u64,
    addresses: Vec<InstId>,
    reads: Vec<SnapshotRead>,
    sites: Vec<SnapshotSite>,
    blocked: bool,
}

impl Drop for SnapshotPlan {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.sites));
        drop(std::mem::take(&mut self.reads));
        drop(std::mem::take(&mut self.addresses));
    }
}

fn snapshot_words(
    body: &FunctionBody,
    home: Value,
    bytes: u32,
    plan: &mut SnapshotPlan,
) -> Result<bool, BadAlloc> {
    let incoming = Value::temp(plan.parameter);
    let pointer = plan.copy == kNoId;
    let mut prefix = true;
    for &block in &body.layout {
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            let next = inst.next;
            if id == plan.copy {
                id = next;
                continue;
            }
            if inst.op == Opcode::FrameAddress || inst.op == Opcode::Asm {
                return Ok(false);
            }
            let (mut uses_home, mut uses_incoming) = (false, false);
            let Ok(()) = for_each_operand_const(body, inst, |v| {
                let root = locate(body, *v).root;
                uses_home = uses_home || root == home;
                uses_incoming = uses_incoming || root == incoming;
                Ok::<(), Infallible>(())
            });
            if pointer {
                // Moving a read out of a conditional arm can introduce a new
                // read of uninitialized storage. Require the first read of
                // each field in the straight-line prefix of the entry.
                prefix = prefix
                    && block == body.layout[0]
                    && (is_pure(inst)
                        || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0));
            } else if uses_incoming {
                return Ok(false);
            }
            if !uses_home {
                id = next;
                continue;
            }
            if inst.result != kNoId && locate(body, Value::temp(inst.result)).root == home {
                if pointer {
                    if inst.op == Opcode::Index && !inst.ops[1].is(ValueKind::Integer) {
                        return Ok(false);
                    }
                    vector::push(&mut plan.addresses, id)?;
                }
                id = next;
                continue;
            }
            let at = locate(body, inst.ops[0]);
            if inst.op != Opcode::Load
                || (inst.flags & IF_VOLATILE.0) != 0
                || at.root != home
                || !at.known
                || at.offset < 0
                || at.offset as u64 >= u64::from(bytes)
                || (!inst.r#type.is_integer() && !inst.r#type.is_pointer())
            {
                return Ok(false);
            }
            let width = storage_bytes(inst.r#type);
            let offset = at.offset as u32;
            let mut word = offset / 8;
            if pointer {
                if width > 8 {
                    return Ok(false);
                }
                word = 0;
                while (word as usize) < plan.words.len() {
                    let ty = plan.words[word as usize];
                    if ty.is_void() {
                        if !prefix {
                            return Ok(false);
                        }
                        break;
                    }
                    if plan.offsets[word as usize] == offset && ty == inst.r#type {
                        break;
                    }
                    word += 1;
                }
                if word as usize == plan.words.len() {
                    return Ok(false);
                }
            } else if width != 8
                || offset & 7 != 0
                || (!plan.words[word as usize].is_void()
                    && plan.words[word as usize] != inst.r#type)
            {
                return Ok(false);
            }
            plan.extent = plan.extent.max(u64::from(offset) + width);
            plan.words[word as usize] = inst.r#type;
            plan.offsets[word as usize] = offset;
            crate::compat::cpp_try!(vector::push(
                &mut plan.reads,
                SnapshotRead { inst: id, word }
            ));
            id = next;
        }
    }
    Ok(!plan.reads.is_empty())
}

fn snapshot_plan(
    program: &Program,
    symbol: SymbolId,
    plan: &mut SnapshotPlan,
) -> Result<bool, BadAlloc> {
    let f = &program.functions[program.symbols[symbol as usize].detail as usize];
    let body = f.body.get().expect("snapshot candidate has a body");
    let signature = &program.signatures[f.signature as usize];
    if !body.locations.is_empty()
        || body.layout.is_empty()
        || !body.code_labels.is_empty()
        || signature.boundary.arity != CAM_FIXED
        || signature.parameter_count > 6
    {
        return Ok(false);
    }
    let first = signature.first_parameter as usize;
    for p in 0..signature.parameter_count {
        let param = &program.parameters[first + p as usize];
        let r#type = param.r#type;
        if param.metadata.pass == PPM_DIRECT
            && r#type.is_object()
            && (r#type.bytes() == 24 || r#type.bytes() == 32)
        {
            if plan.parameter != kNoId {
                return Ok(false);
            }
            plan.parameter = p;
        } else if !r#type.is_pointer() && (!r#type.is_integer() || storage_bytes(r#type) > 8) {
            return Ok(false);
        }
    }
    let hidden_result = signature.result.is_object()
        && sysv_object_result_in_memory(
            signature.result.bytes(),
            signature.boundary.result_classes,
        );
    if plan.parameter == kNoId {
        // Only consider pointers actually read on entry. Large private
        // methods frequently have several pointer parameters.
        let mut candidates = 0u32;
        let mut i = body.blocks[body.layout[0] as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0 {
                let root = locate(body, inst.ops[0]).root;
                if root.is(ValueKind::Temp) && root.index < signature.parameter_count {
                    let p = &program.parameters[first + root.index as usize];
                    if p.r#type.is_pointer() && p.metadata.pass == PPM_DIRECT {
                        candidates |= 1 << root.index;
                    }
                }
            } else if !is_pure(inst) {
                break;
            }
            i = inst.next;
        }
        while candidates != 0 {
            let p = candidates.trailing_zeros();
            candidates &= candidates - 1;
            plan.parameter = p;
            plan.reads.clear();
            plan.addresses.clear();
            plan.words = [Type::scalar(TypeKind::Void); 6];
            plan.extent = 0;
            if snapshot_words(body, Value::temp(p), u32::MAX, plan)? {
                let mut count = signature.parameter_count - 1 + u32::from(hidden_result);
                for word in plan.words {
                    count += u32::from(!word.is_void());
                }
                if count <= 6 {
                    return Ok(true);
                }
            }
        }
        return Ok(false);
    }
    // The caller owns the incoming object. Its only use is this private copy.
    let bytes = program.parameters[first + plan.parameter as usize]
        .r#type
        .bytes() as u32;
    let mut i = body.blocks[body.layout[0] as usize].first;
    while i != kNoId {
        let inst = &body.instructions[i as usize];
        if inst.op == Opcode::CopyObject
            && inst.immediate == i64::from(bytes)
            && (inst.flags & IF_VOLATILE.0) == 0
            && inst.ops[0] == Value::temp(plan.parameter)
        {
            let to = locate(body, inst.ops[1]);
            if to.root.is(ValueKind::Slot)
                && to.known
                && to.offset == 0
                && body.slots[to.root.index as usize].r#type.bytes() == u64::from(bytes)
            {
                plan.copy = i;
                if !crate::compat::cpp_try!(snapshot_words(body, to.root, bytes, plan)) {
                    return Ok(false);
                }
                let mut words = 0u32;
                for word in plan.words {
                    words += u32::from(!word.is_void());
                }
                return Ok(words < bytes / 8
                    && signature.parameter_count - 1 + words + u32::from(hidden_result) <= 6);
            }
            return Ok(false);
        }
        if !is_pure(inst) || inst.op == Opcode::FrameAddress {
            break;
        }
        i = inst.next;
    }
    Ok(false)
}

fn rewrite_snapshot(
    program: &mut Program,
    function: usize,
    plan: &SnapshotPlan,
) -> Result<[TempId; 6], BadAlloc> {
    // Read before the body is borrowed from the same function record; the
    // unlink below does not write it.
    let signature_id = program.functions[function].signature;
    let body = program.functions[function]
        .body
        .get_mut()
        .expect("snapshot target has a body");
    let entry = body.layout[0];
    if plan.copy != kNoId {
        let prior = previous_in_block(body, entry, plan.copy);
        unlink_after(body, entry, prior, plan.copy);
    }
    let mut signature = program.signatures[signature_id as usize];
    let first = signature.first_parameter as usize;
    let mut parameters = Vec::new();
    let mut temps = Vec::new();
    let mut map = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut map, body.temps.len(), kNoId));
    let mut fields = [0; 6];
    for (t, mapped_id) in map[..body.temps.len()].iter_mut().enumerate() {
        if t == plan.parameter as usize {
            for (w, field_entry) in fields[..plan.words.len()].iter_mut().enumerate() {
                if !plan.words[w].is_void() {
                    let param = Parameter {
                        metadata: Default::default(),
                        name: 0,
                        r#type: plan.words[w],
                    };
                    crate::compat::cpp_try!(vector::push(&mut parameters, param));
                    *field_entry = temps.len() as TempId;
                    let temp = Temp {
                        name: 0,
                        r#type: param.r#type,
                        def: kNoId,
                        kind: TempKind::Plain,
                    };
                    crate::compat::cpp_try!(vector::push(&mut temps, temp));
                }
            }
            continue;
        }
        if t < signature.parameter_count as usize {
            crate::compat::cpp_try!(vector::push(&mut parameters, program.parameters[first + t]));
        }
        *mapped_id = temps.len() as TempId;
        crate::compat::cpp_try!(vector::push(&mut temps, body.temps[t]));
    }
    signature.first_parameter = program.parameters.len() as u32;
    signature.parameter_count = parameters.len() as u32;
    crate::compat::cpp_try!(vector::insert_copy(
        program.parameters.as_mut_vec(),
        &parameters
    ));
    program.functions[function].signature =
        crate::compat::cpp_try!(program.add_signature(&signature));
    let body = program.functions[function]
        .body
        .get_mut()
        .expect("snapshot target has a body");
    vector::swap(&mut body.temps, &mut temps);
    body.parameter_count = signature.parameter_count;
    let mut address = 0;
    for at in 0..body.layout.len() {
        let block = body.layout[at];
        let mut previous = kNoId;
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            // The only consumers of these address calculations are the
            // replaced loads and other calculations on this same list.
            if plan.addresses.get(address) == Some(&i) {
                let next = body.instructions[i as usize].next;
                unlink_after(body, block, previous, i);
                address += 1;
                i = next;
                continue;
            }
            previous = i;
            let inst = &mut body.instructions[i as usize];
            if inst.result != kNoId {
                inst.result = map[inst.result as usize];
            }
            let Ok(()) = for_each_operand_mut(&mut body.operands, inst, |value| {
                if value.is(ValueKind::Temp) {
                    value.index = map[value.index as usize];
                }
                Ok::<(), Infallible>(())
            });
            i = body.instructions[i as usize].next;
        }
    }
    Ok(fields)
}

fn emit_snapshot_value(
    body: &mut FunctionBody,
    block: BlockId,
    tail: &mut InstId,
    inst: Instruction,
    r#type: Type,
) -> Result<Value, BadAlloc> {
    let id = append_instruction(body, inst)?;
    let temp = crate::compat::cpp_try!(append_temp(body, r#type, id));
    body.instructions[id as usize].result = temp;
    insert_after(body, block, *tail, id);
    *tail = id;
    Ok(Value::temp(temp))
}

fn load_snapshot_arguments(
    body: &mut FunctionBody,
    site: &SnapshotSite,
    plan: &SnapshotPlan,
) -> Result<(), BadAlloc> {
    let call = body.instructions[site.call as usize];
    let slot = body.operands[call.extra_first.wrapping_add(plan.parameter) as usize];
    let mut tail = previous_in_block(body, site.block, site.call);
    let mut arguments = Vec::new();
    for p in 0..call.extra_count {
        if p != plan.parameter {
            crate::compat::cpp_try!(vector::push(
                &mut arguments,
                body.operands[call.extra_first.wrapping_add(p) as usize],
            ));
            continue;
        }
        let base = if plan.copy == kNoId {
            slot
        } else {
            let mut addr = make_instruction(Opcode::Addr, body.pointer_type());
            addr.ops[0] = slot;
            addr.location = call.location;
            crate::compat::cpp_try!(emit_snapshot_value(
                body,
                site.block,
                &mut tail,
                addr,
                body.pointer_type(),
            ))
        };
        for word in 0..plan.words.len() {
            let r#type = plan.words[word];
            if r#type.is_void() {
                continue;
            }
            let mut address = base;
            if plan.offsets[word] != 0 {
                let mut offset = make_instruction(Opcode::Index, Type::scalar(TypeKind::U8));
                offset.ops[0] = base;
                offset.ops[1] = crate::compat::cpp_try!(integer_value(
                    body,
                    integer_literal(i64::from(plan.offsets[word]))
                ));
                offset.location = call.location;
                address = crate::compat::cpp_try!(emit_snapshot_value(
                    body,
                    site.block,
                    &mut tail,
                    offset,
                    body.pointer_type(),
                ));
            }
            let mut load = make_instruction(Opcode::Load, r#type);
            load.ops[0] = address;
            load.location = call.location;
            let value = crate::compat::cpp_try!(emit_snapshot_value(
                body, site.block, &mut tail, load, r#type
            ));
            crate::compat::cpp_try!(vector::push(&mut arguments, value));
        }
    }
    let first = append_operands(body, &arguments, arguments.len() as u32)?;
    body.instructions[site.call as usize].extra_first = first;
    body.instructions[site.call as usize].extra_count = arguments.len() as u32;
    Ok(())
}

// A private producer can write directly into a field of a future
// snapshot. An exclusive result can still escape, so check its body.
fn writes_private_result(program: &Program, symbol: SymbolId) -> Result<bool, BadAlloc> {
    let entry = &program.symbols[symbol as usize];
    if entry.kind != SymbolKind::FunctionDefinition
        || entry.metadata.facts.binding != SBM_INTERNAL
        || exclusive_result_bytes(program, symbol) == 0
    {
        return Ok(false);
    }
    let Some(writer) = program.functions[entry.detail as usize].body.get() else {
        return Ok(false);
    };
    Ok(!exclusive_result_escapes(program, writer)?)
}

// Count exposures once per caller. The argument itself must be the only
// exposure, including among the result and other operands of the same call.
// Reject a derived pointer when locate can no longer trace it to its slot.
fn slot_exposures(
    program: &Program,
    body: &FunctionBody,
    counts: &mut Vec<u8>,
) -> Result<(), BadAlloc> {
    vector::assign(counts, body.slots.len(), 0u8)?;
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            i = inst.next;
            if matches!(inst.op, Opcode::FrameAddress | Opcode::Asm) {
                counts.fill(2);
                return Ok(());
            }
            if matches!(
                inst.op,
                Opcode::Load | Opcode::CopyObject | Opcode::ZeroInit
            ) || (matches!(inst.op, Opcode::Addr | Opcode::Copy | Opcode::Index)
                && inst.result != kNoId
                && locate(body, Value::temp(inst.result))
                    .root
                    .is(ValueKind::Slot))
            {
                continue;
            }
            let mut expose = |v: Value| {
                let root = locate(body, v).root;
                if root.is(ValueKind::Slot) {
                    let n = &mut counts[root.index as usize];
                    *n = n.saturating_add(1);
                }
            };
            if inst.op == Opcode::Store {
                expose(inst.ops[0]);
            } else if inst.op == Opcode::Call
                && inst.ops[0].is(ValueKind::Symbol)
                && inst.flags & IF_SIGNATURE.0 == 0
                && inst.extra_count != 0
            {
                let first = inst.extra_first as usize;
                let args = &body.operands[first..first + inst.extra_count as usize];
                if locate(body, args[0]).root.is(ValueKind::Slot)
                    && !writes_private_result(program, inst.ops[0].index)?
                {
                    expose(args[0]);
                }
                // Even a second occurrence of the same slot must count.
                for &value in &args[1..] {
                    expose(value);
                }
            } else {
                let Ok(()) = for_each_operand_const(body, inst, |v| {
                    expose(*v);
                    Ok::<(), Infallible>(())
                });
            }
        }
    }
    Ok(())
}

pub fn scalarize_private_snapshots(
    program: &mut Program,
    mut simplify: impl FnMut(&mut Program, SymbolId, bool) -> Result<(), StringError>,
) -> Result<bool, StringError> {
    // The call graph marks assembly references as observed. Unrelated
    // inline assembly elsewhere in a joined module is harmless.
    let mut plans = Vec::new();
    let mut symbols = Vec::new();
    for &symbol in &program.order {
        let entry = &program.symbols[symbol as usize];
        if entry.kind != SymbolKind::FunctionDefinition
            || entry.metadata.facts.binding != SBM_INTERNAL
            || !discardable(program, symbol)
            || program.functions[entry.detail as usize].body.is_null()
        {
            continue;
        }
        let mut plan = SnapshotPlan {
            parameter: kNoId,
            copy: kNoId,
            words: [Type::scalar(TypeKind::Void); 6],
            offsets: [0; 6],
            extent: 0,
            addresses: Vec::new(),
            reads: Vec::new(),
            sites: Vec::new(),
            blocked: false,
        };
        if crate::compat::cpp_try!(snapshot_plan(program, symbol, &mut plan)) {
            crate::compat::cpp_try!(vector::push(&mut symbols, symbol));
            crate::compat::cpp_try!(vector::push(&mut plans, plan));
        }
    }
    if plans.is_empty() {
        return Ok(false);
    }
    let mut graph = CallGraph::default();
    crate::compat::cpp_try!(build_call_graph(program, &mut graph, false));
    let mut targets = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut targets, graph.functions.len(), kNoId));
    for (i, symbol_entry) in symbols.iter().enumerate() {
        let f = graph.function_of(*symbol_entry);
        if f != kNoId
            && graph.observed[f as usize] == 0
            && graph.recursive[f as usize] == 0
            && graph.calls_in[f as usize] != 0
        {
            targets[f as usize] = i as u32;
        }
    }
    // A reader can also call another reader. Its new parameters may
    // expose control-flow simplifications, so keep the full cleanup.
    const CALLER: u8 = 1;
    const READER: u8 = 2;
    let mut changed = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut changed, graph.functions.len(), 0u8));
    for f in 0..graph.functions.len() {
        let function =
            &program.functions[program.symbols[graph.functions[f] as usize].detail as usize];
        let body = function.body.get().expect("call graph function has a body");
        let mut exposures = Vec::new();
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let call = &body.instructions[i as usize];
                let next = call.next;
                if call.op != Opcode::Call || !call.ops[0].is(ValueKind::Symbol) {
                    i = next;
                    continue;
                }
                let g = graph.function_of(call.ops[0].index);
                if g == kNoId || targets[g as usize] == kNoId {
                    i = next;
                    continue;
                }
                let plan = &mut plans[targets[g as usize] as usize];
                if plan.blocked {
                    i = next;
                    continue;
                }
                let callee = &program.functions
                    [program.symbols[graph.functions[g as usize] as usize].detail as usize];
                let signature = &program.signatures[callee.signature as usize];
                let stated_abi = body.argument_facts.iter().any(|facts| facts.call == i);
                if (call.flags & IF_SIGNATURE.0) != 0
                    || call.extra_count != signature.parameter_count
                    || stated_abi
                {
                    plan.blocked = true;
                    i = next;
                    continue;
                }
                let slot = body.operands[call.extra_first.wrapping_add(plan.parameter) as usize];
                let valid = if plan.copy == kNoId {
                    let at = locate(body, slot);
                    if at.root.is(ValueKind::Slot) && at.known && at.offset == 0 {
                        let size = storage_bytes(body.slots[at.root.index as usize].r#type);
                        // This is an address even for a register-sized
                        // record. The caller reads only the selected fields.
                        if size >= plan.extent {
                            if exposures.is_empty() {
                                slot_exposures(program, body, &mut exposures)?;
                            }
                            exposures[at.root.index as usize] == 1
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    slot.is(ValueKind::Slot)
                        && body.slots[slot.index as usize].r#type
                            == program.parameters
                                [signature.first_parameter as usize + plan.parameter as usize]
                                .r#type
                };
                if !valid {
                    plan.blocked = true;
                } else {
                    crate::compat::cpp_try!(vector::push(
                        &mut plan.sites,
                        SnapshotSite {
                            caller: f as u32,
                            block,
                            call: i
                        },
                    ));
                }
                i = next;
            }
        }
    }
    let mut any = false;
    for f in 0..graph.functions.len() {
        if targets[f] == kNoId {
            continue;
        }
        let plan = &plans[targets[f] as usize];
        if plan.blocked || plan.sites.is_empty() {
            continue;
        }
        let function = program.symbols[graph.functions[f] as usize].detail as usize;
        let fields = crate::compat::cpp_try!(rewrite_snapshot(program, function, plan));
        let body = program.functions[function]
            .body
            .get_mut()
            .expect("snapshot target has a body");
        for read in &plan.reads {
            let load = &mut body.instructions[read.inst as usize];
            load.op = Opcode::Copy;
            load.ops[0] = Value::temp(fields[read.word as usize]);
            load.flags = 0;
        }
        changed[f] |= READER;
        any = true;
        for site in &plan.sites {
            let caller = program.symbols[graph.functions[site.caller as usize] as usize].detail;
            crate::compat::cpp_try!(load_snapshot_arguments(
                program.functions[caller as usize]
                    .body
                    .get_mut()
                    .expect("snapshot caller has a body"),
                site,
                plan,
            ));
            changed[site.caller as usize] |= CALLER;
        }
    }
    for &f in &graph.bottom_up {
        let edits = changed[f as usize];
        if edits != 0 {
            simplify(program, graph.functions[f as usize], edits == CALLER)?;
        }
    }
    Ok(any)
}
