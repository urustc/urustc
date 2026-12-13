//! Translation of dev/src/opt/query_groups.cpp.
use super::function_ir_h::*;
use super::ir_symbol_model_h::{CAM_FIXED, SBM_INTERNAL, SF_COLD, SF_REPLACEABLE};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::{FunctionBody, Program, SymbolKind};
use super::lowir_types_h::*;
use super::scalar_fold_h::literal_constant;
use crate::compat::byte_string::StringError;
use crate::compat::{BadAlloc, vector};

const kMaxQueries: usize = 8;

struct QueryPrefix<'a> {
    body: &'a FunctionBody,
    test: InstId,
    key: TempId,
    observed: Value,
    r#type: Type,
}

fn false_result(body: &FunctionBody, block: BlockId) -> bool {
    let target = &body.blocks[block as usize];
    if target.first == kNoId || target.first != target.last {
        return false;
    }
    let ret = &body.instructions[target.first as usize];
    ret.op == Opcode::Return
        && ret.ops[0].is(ValueKind::Integer)
        && body.literals[ret.ops[0].index as usize].low == 0
        && body.literals[ret.ops[0].index as usize].high == 0
}

fn query_prefix(program: &Program, symbol: SymbolId) -> Option<QueryPrefix<'_>> {
    let name = &program.symbols[symbol as usize];
    if name.kind != SymbolKind::FunctionDefinition
        || name.metadata.facts.binding != SBM_INTERNAL
        || (name.metadata.facts.flags & SF_REPLACEABLE.0) != 0
    {
        return None;
    }
    let function = &program.functions[name.detail as usize];
    let body = function.body.get()?;
    let signature = &program.signatures[function.signature as usize];
    if !signature.result.is_integer()
        || signature.boundary.arity != CAM_FIXED
        || signature.parameter_count < 2
        || signature.parameter_count > 6
    {
        return None;
    }
    for n in 0..signature.parameter_count {
        let parameter = &program.parameters[signature.first_parameter as usize + n as usize];
        if !parameter.r#type.is_pointer()
            && (!parameter.r#type.is_integer() || storage_bytes(parameter.r#type) > 8)
        {
            return None;
        }
    }
    if body.layout.len() > 8 || body.layout.len() < 3 || !body.code_labels.is_empty() {
        return None;
    }
    let entry = &body.blocks[body.layout[0] as usize];
    let branch = &body.instructions[entry.last as usize];
    if branch.op != Opcode::Branch || !branch.ops[0].is(ValueKind::Temp) {
        return None;
    }
    let test = body.temps[branch.ops[0].index as usize].def;
    if test == kNoId {
        return None;
    }
    let compare = &body.instructions[test as usize];
    let predicate = ComparePredicate(compare.sub);
    if compare.op != Opcode::Compare
        || (predicate != ComparePredicate::Eq && predicate != ComparePredicate::Ne)
        || !compare.r#type.is_integer()
        || storage_bytes(compare.r#type) > 8
        || compare.next != entry.last
        || !false_result(
            body,
            branch.ops[if predicate == ComparePredicate::Eq {
                2
            } else {
                1
            }]
            .index,
        )
    {
        return None;
    }
    for at in 0..2 {
        let key = compare.ops[at];
        let observed = compare.ops[1 - at];
        if !key.is(ValueKind::Temp)
            || key.index >= signature.parameter_count
            || program.parameters[signature.first_parameter as usize + key.index as usize].r#type
                != compare.r#type
            || !observed.is(ValueKind::Temp)
            || observed.index < signature.parameter_count
        {
            continue;
        }
        let mut rows = 0;
        let mut definitions = [0; 16];
        let mut id = entry.first;
        while id != test {
            if id == kNoId || rows == definitions.len() {
                return None;
            }
            let inst = &body.instructions[id as usize];
            if inst.result == kNoId
                || inst.extra_count != 0
                || (inst.flags & IF_VOLATILE.0) != 0
                || inst.r#type.is_float()
                || (inst.op == Opcode::Convert && convert_source_type(inst).is_float())
                || (inst.op != Opcode::Load
                    && (!is_pure(inst)
                        || inst.op == Opcode::FrameAddress
                        || inst.op == Opcode::Phi
                        || inst.op == Opcode::Vector))
            {
                return None;
            }
            for operand in inst.ops {
                if operand == key || operand.is(ValueKind::Slot) || operand.is(ValueKind::Block) {
                    return None;
                }
                if operand.is(ValueKind::Temp)
                    && operand.index >= signature.parameter_count
                    && !definitions[..rows].contains(&operand.index)
                {
                    return None;
                }
            }
            definitions[rows] = inst.result;
            rows += 1;
            id = inst.next;
        }
        if !definitions[..rows].contains(&observed.index) {
            return None;
        }
        return Some(QueryPrefix {
            body,
            test,
            key: key.index,
            observed,
            r#type: compare.r#type,
        });
    }
    None
}

fn plain_successor(body: &FunctionBody, block: BlockId) -> bool {
    let first = body.blocks[block as usize].first;
    first != kNoId && body.instructions[first as usize].op != Opcode::Phi
}

fn branching_call(body: &FunctionBody, block: BlockId, entire: bool) -> InstId {
    let tail = body.blocks[block as usize].last;
    if tail == kNoId || body.instructions[tail as usize].op != Opcode::Branch {
        return kNoId;
    }
    let result = body.instructions[tail as usize].ops[0];
    if !result.is(ValueKind::Temp) {
        return kNoId;
    }
    let call = body.temps[result.index as usize].def;
    if call == kNoId || (entire && body.blocks[block as usize].first != call) {
        return kNoId;
    }
    let inst = &body.instructions[call as usize];
    if inst.op == Opcode::Call
        && inst.next == tail
        && (inst.flags & IF_SIGNATURE.0) == 0
        && inst.ops[0].is(ValueKind::Symbol)
    {
        call
    } else {
        kNoId
    }
}

fn matching_branching_call(body: &FunctionBody, block: BlockId, first: &Instruction) -> InstId {
    let call = branching_call(body, block, true);
    if call == kNoId {
        return kNoId;
    }
    let next = &body.instructions[call as usize];
    if next.ops[0] == first.ops[0] && next.extra_count == first.extra_count {
        call
    } else {
        kNoId
    }
}

fn matches_query(
    body: &FunctionBody,
    first: &Instruction,
    later: &Instruction,
    key: TempId,
) -> bool {
    for n in 0..first.extra_count {
        let argument = body.operands[later.extra_first.wrapping_add(n) as usize];
        if if n == key {
            !argument.is(ValueKind::Integer)
        } else {
            argument != body.operands[first.extra_first.wrapping_add(n) as usize]
        } {
            return false;
        }
    }
    true
}

fn emit_query_guard(
    body: &mut FunctionBody,
    block: BlockId,
    skip: BlockId,
    call_id: InstId,
    prefix: &QueryPrefix<'_>,
    keys: &[Value],
    count: usize,
) -> Result<(), BadAlloc> {
    let call = body.instructions[call_id as usize];
    let prior = previous_in_block(body, block, call_id);
    let replay = crate::compat::cpp_try!(append_block(body, BlockKind::Split));
    body.blocks[replay as usize].first = call_id;
    body.blocks[replay as usize].last = body.blocks[block as usize].last;
    let position = body.layout.iter().position(|&b| b == block).unwrap();
    crate::compat::cpp_try!(vector::insert_fill(
        &mut body.layout,
        position + 1,
        1,
        replay
    ));
    body.blocks[block as usize].last = prior;
    if prior == kNoId {
        body.blocks[block as usize].first = kNoId;
    } else {
        body.instructions[prior as usize].next = kNoId;
    }

    let callee = prefix.body;
    let mut values = Vec::new();
    crate::compat::cpp_try!(vector::assign(
        &mut values,
        callee.temps.len(),
        Value::none()
    ));
    for n in 0..callee.parameter_count {
        values[n as usize] = body.operands[call.extra_first.wrapping_add(n) as usize];
    }
    let mut tail = prior;
    let mut id = callee.blocks[callee.layout[0] as usize].first;
    while id != prefix.test {
        let mut inst = callee.instructions[id as usize];
        for v in &mut inst.ops {
            if v.is(ValueKind::Temp) {
                *v = values[v.index as usize];
            } else if v.is_literal() {
                let mut constant = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                literal_constant(callee, *v, &mut constant);
                *v = crate::compat::cpp_try!(literal_value(
                    body,
                    constant.kind,
                    constant.float_kind,
                    constant.bits,
                ));
            }
        }
        inst.location = call.location;
        let copy = append_instruction(body, inst)?;
        let temp = crate::compat::cpp_try!(append_temp(
            body,
            callee.temps[inst.result as usize].r#type,
            copy
        ));
        body.instructions[copy as usize].result = temp;
        values[inst.result as usize] = Value::temp(temp);
        insert_after(body, block, tail, copy);
        tail = copy;
        id = callee.instructions[id as usize].next;
    }
    let mut cases = [Value::none(); 2 * kMaxQueries];
    for n in 0..count {
        cases[2 * n] = keys[n];
        cases[2 * n + 1] = Value::block(replay);
    }
    let mut branch = make_instruction(Opcode::Switch, prefix.r#type);
    branch.ops[0] = values[prefix.observed.index as usize];
    branch.ops[1] = Value::block(skip);
    branch.extra_first = append_operands(body, &cases, (2 * count) as u32)?;
    branch.extra_count = (2 * count) as u32;
    branch.location = call.location;
    let inst = append_instruction(body, branch)?;
    insert_after(body, block, tail, inst);
    Ok(())
}

fn group_queries(
    program: &Program,
    body: &mut FunctionBody,
    owner: SymbolId,
) -> Result<bool, BadAlloc> {
    if body.layout.len() < 5 || !body.code_labels.is_empty() {
        return Ok(false);
    }
    for at in 0..body.layout.len() {
        let block = body.layout[at];
        let id = branching_call(body, block, false);
        if id == kNoId {
            continue;
        }
        let first = &body.instructions[id as usize];
        let symbol = first.ops[0].index;
        if symbol == owner {
            continue;
        }
        let branch = &body.instructions[first.next as usize];
        let mut next = branch.ops[2].index;
        if next == block || !plain_successor(body, branch.ops[1].index) {
            continue;
        }
        // Qualify the bounded caller chain before demanding the callee.
        let second = matching_branching_call(body, next, first);
        if second == kNoId
            || matching_branching_call(
                body,
                body.instructions[body.instructions[second as usize].next as usize].ops[2].index,
                first,
            ) == kNoId
        {
            continue;
        }
        let Some(prefix) = query_prefix(program, symbol) else {
            continue;
        };
        if first.extra_count != prefix.body.parameter_count {
            continue;
        }
        let key = body.operands[first.extra_first.wrapping_add(prefix.key) as usize];
        if !key.is(ValueKind::Integer) {
            continue;
        }
        let mut keys = [Value::none(); kMaxQueries];
        let mut visited = [0; kMaxQueries];
        let mut results = [0; kMaxQueries];
        keys[0] = key;
        visited[0] = block;
        results[0] = first.result;
        let mut count = 1;
        let mut later = second;
        while later != kNoId && !visited[..count].contains(&next) {
            let call = &body.instructions[later as usize];
            if !matches_query(body, first, call, prefix.key) {
                break;
            }
            keys[count] = body.operands[call.extra_first.wrapping_add(prefix.key) as usize];
            visited[count] = next;
            results[count] = call.result;
            count += 1;
            next = body.instructions[call.next as usize].ops[2].index;
            if count == keys.len() {
                break;
            }
            later = matching_branching_call(body, next, first);
        }
        if count < 3 || !plain_successor(body, next) || visited[..count].contains(&next) {
            continue;
        }
        let mut uses = Vec::new();
        crate::compat::cpp_try!(count_uses(body, &mut uses));
        if results[..count]
            .iter()
            .any(|&result| uses[result as usize] != 1)
        {
            continue;
        }
        // A miss skips the full chain. A hit replays the original calls.
        if body
            .instructions
            .iter()
            .any(|inst| is_eh_instruction(inst.op))
        {
            return Ok(false);
        }
        crate::compat::cpp_try!(emit_query_guard(
            body, block, next, id, &prefix, &keys, count
        ));
        return Ok(true);
    }
    Ok(false)
}

pub fn share_query_misses(
    program: &mut Program,
    mut compact: impl FnMut(&mut Program, SymbolId, &mut FunctionBody) -> Result<(), BadAlloc>,
    mut simplify: impl FnMut(&mut Program, SymbolId) -> Result<(), StringError>,
) -> Result<bool, StringError> {
    let mut changed = false;
    let mut symbol = 0u32;
    while (symbol as usize) < program.symbols.len() {
        let name = &program.symbols[symbol as usize];
        if name.kind != SymbolKind::FunctionDefinition
            || (name.metadata.facts.flags & SF_COLD.0) != 0
            || program.functions[name.detail as usize].body.is_null()
        {
            symbol = symbol.wrapping_add(1);
            continue;
        }
        let detail = name.detail as usize;
        // The query looks only at other callees. Detach this unique owner
        // without moving its allocation, and restore it before propagating an
        // error or invoking simplification, which can revisit the body.
        let mut owner = std::mem::take(&mut program.functions[detail].body);
        let grouped = (|| {
            let body = owner.get_mut().expect("definition body");
            if group_queries(program, body, symbol)? {
                compact(program, symbol, body)?;
                Ok(true)
            } else {
                Ok::<_, BadAlloc>(false)
            }
        })();
        program.functions[detail].body = owner;
        let grouped = grouped?;
        if grouped {
            crate::compat::cpp_try!(simplify(program, symbol));
            changed = true;
        }
        symbol = symbol.wrapping_add(1);
    }
    Ok(changed)
}
