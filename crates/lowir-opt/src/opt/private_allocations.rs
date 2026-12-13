//! Translation of dev/src/opt/private_allocations.cpp.
#![forbid(unsafe_code)]
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::integer_literal;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_h::OptimizerStats;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::ordered_map::OrderedMap;
use crate::compat::{BadAlloc, sequence, vector};

const kPrivateCopies: u32 = 32;
const kPrivateBody: u64 = 512;
const kPrivateCopyBudget: u64 = 8192;
fn library_call(program: &Program, inst: &Instruction, name: &[u8], arguments: u32) -> bool {
    if inst.op != Opcode::Call
        || inst.flags & IF_SIGNATURE.0 != 0
        || !inst.ops[0].is(ValueKind::Symbol)
        || inst.extra_count != arguments
    {
        return false;
    }
    let symbol = program.symbols[inst.ops[0].index as usize];
    if symbol.kind != SymbolKind::FunctionDeclaration
        || symbol.metadata.facts.no_builtin
        || program.spelling_cstr(symbol.name).to_bytes() != name
    {
        return false;
    }
    let Some(signature) = program.call_signature(inst) else {
        return false;
    };
    if signature.boundary.arity != CAM_FIXED || signature.parameter_count != arguments {
        return false;
    }
    if arguments == 0 {
        return true;
    }
    for parameter in program.parameter_list(signature) {
        if parameter.r#type.kind()
            != if name == b"free" {
                TypeKind::Ptr
            } else {
                TypeKind::I64
            }
        {
            return false;
        }
    }
    true
}
struct PointerRoots<'a> {
    body: &'a FunctionBody,
    // Rust releases fields in order, matching the source's path then roots.
    // Their drop glue needs no body borrow after the final root demand.
    path: Vec<TempId>,
    root: Vec<TempId>,
}
impl<'a> PointerRoots<'a> {
    fn new(body: &'a FunctionBody) -> Result<Self, BadAlloc> {
        let mut root = Vec::new();
        vector::resize(&mut root, body.temps.len(), kNoId - 1)?;
        Ok(Self {
            body,
            root,
            path: Vec::new(),
        })
    }
    fn seed(&mut self, temp: TempId) {
        self.root[temp as usize] = temp;
    }
    fn of(&mut self, mut value: Value) -> Result<TempId, BadAlloc> {
        self.path.clear();
        let mut root = kNoId;
        while value.is(ValueKind::Temp) && self.body.temps[value.index as usize].r#type.is_pointer()
        {
            if self.root[value.index as usize] != kNoId - 1 {
                root = self.root[value.index as usize];
                break;
            }
            vector::push(&mut self.path, value.index)?;
            let id = self.body.temps[value.index as usize].def;
            if id == kNoId {
                break;
            }
            let inst = self.body.instructions[id as usize];
            if inst.op != Opcode::Index && !(inst.op == Opcode::Copy && inst.r#type.is_pointer()) {
                break;
            }
            value = inst.ops[0];
        }
        for &temp in &self.path {
            self.root[temp as usize] = root;
        }
        Ok(root)
    }
}
fn address_step(inst: &Instruction) -> bool {
    inst.op == Opcode::Index || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
}
fn private_write(inst: &Instruction, operand: u32) -> bool {
    inst.flags & IF_VOLATILE.0 == 0
        && (((inst.op == Opcode::Store || inst.op == Opcode::CopyObject) && operand == 1)
            || (inst.op == Opcode::ZeroInit && operand == 0))
}
fn value_only(body: &FunctionBody) -> bool {
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            if !is_pure(&inst)
                && inst.op != Opcode::Return
                && inst.op != Opcode::Jump
                && inst.op != Opcode::Branch
                && inst.op != Opcode::Switch
            {
                return false;
            }
            i = inst.next;
        }
    }
    true
}
fn allocator_observed(program: &Program, body: &FunctionBody, discard: &[u8]) -> bool {
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            let id = i;
            i = inst.next;
            if discard[id as usize] != 0
                || library_call(program, &inst, b"malloc", 1)
                || library_call(program, &inst, b"calloc", 2)
                || library_call(program, &inst, b"free", 1)
            {
                continue;
            }
            if inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Symbol) {
                let callee = program.symbols[inst.ops[0].index as usize];
                if callee.kind == SymbolKind::FunctionDefinition
                    && callee.metadata.facts.binding == SBM_INTERNAL
                    && callee.metadata.facts.flags & SF_REPLACEABLE.0 == 0
                    && program.functions[callee.detail as usize]
                        .body
                        .get()
                        .is_some_and(value_only)
                {
                    continue;
                }
            }
            if !is_pure(&inst)
                && inst.op != Opcode::Return
                && inst.op != Opcode::Jump
                && inst.op != Opcode::Branch
                && inst.op != Opcode::Switch
            {
                return true;
            }
        }
    }
    false
}
#[repr(C)]
struct Slice {
    valid: bool,
    copy: SymbolId,
    writes: Vec<InstId>,
}
impl Default for Slice {
    fn default() -> Self {
        Self {
            valid: false,
            copy: kNoId,
            writes: Vec::new(),
        }
    }
}
fn write_only_parameter(
    program: &Program,
    symbol: SymbolId,
    parameter: u32,
) -> Result<Slice, BadAlloc> {
    let mut out = Slice::default();
    let declared = program.symbols[symbol as usize];
    if declared.kind != SymbolKind::FunctionDefinition
        || declared.metadata.facts.binding != SBM_INTERNAL
        || declared.metadata.facts.flags & SF_REPLACEABLE.0 != 0
    {
        return Ok(out);
    }
    let body = program.functions[declared.detail as usize]
        .body
        .get()
        .expect("internal definition has a body");
    let signature =
        &program.signatures[program.functions[declared.detail as usize].signature as usize];
    if !body.code_labels.is_empty()
        || instruction_count(body) > kPrivateBody
        || parameter >= body.parameter_count
        || !body.temps[parameter as usize].r#type.is_pointer()
        || signature.boundary.arity != CAM_FIXED
        || program.parameters[signature.first_parameter as usize + parameter as usize]
            .metadata
            .pass
            != PPM_DIRECT
    {
        return Ok(out);
    }
    let mut roots = PointerRoots::new(body)?;
    roots.seed(parameter);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            if inst.op == Opcode::Asm || is_eh_instruction(inst.op) {
                return Ok(out);
            }
            let mut bad = false;
            let mut write = false;
            let mut operand = 0u32;
            for_each_operand_const(body, &inst, |value| {
                let at = operand;
                operand = operand.wrapping_add(1);
                if roots.of(*value)? != parameter {
                    return Ok(());
                }
                if address_step(&inst) && at == 0 {
                    return Ok(());
                }
                if private_write(&inst, at) {
                    write = true;
                } else {
                    bad = true;
                }
                Ok::<_, BadAlloc>(())
            })?;
            if bad {
                return Ok(out);
            }
            if write {
                vector::push(&mut out.writes, i)?;
            }
            i = inst.next;
        }
    }
    out.valid = !out.writes.is_empty();
    Ok(out)
}
#[repr(C)]
#[derive(Clone, Copy)]
struct PrivateCall {
    instruction: InstId,
    callee: SymbolId,
    parameter: u32,
}
#[repr(C)]
struct Allocation {
    value: TempId,
    instruction: InstId,
    valid: bool,
    writes: Vec<InstId>,
    frees: Vec<InstId>,
    calls: Vec<PrivateCall>,
}
impl Drop for Allocation {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.calls));
        drop(std::mem::take(&mut self.frees));
        drop(std::mem::take(&mut self.writes));
    }
}
struct AllocationElision<'a, F> {
    program: &'a mut Program,
    stats: &'a mut OptimizerStats,
    simplify: F,
    slices: OrderedMap<(SymbolId, u32), Slice>,
    names: u32,
    copies: u32,
    copied: u64,
}
impl<'a, F: FnMut(&mut Program, &mut OptimizerStats, SymbolId) -> Result<(), BadAlloc>>
    AllocationElision<'a, F>
{
    fn new(program: &'a mut Program, stats: &'a mut OptimizerStats, simplify: F) -> Self {
        Self {
            program,
            stats,
            simplify,
            slices: OrderedMap::new(),
            names: 0,
            copies: 0,
            copied: 0,
        }
    }
    fn slice<'map>(
        program: &Program,
        slices: &'map mut OrderedMap<(SymbolId, u32), Slice>,
        symbol: SymbolId,
        parameter: u32,
    ) -> Result<&'map mut Slice, BadAlloc> {
        slices.try_get_or_emplace_mut((symbol, parameter), || {
            write_only_parameter(program, symbol, parameter)
        })
    }
    fn inspect(
        program: &Program,
        slices: &mut OrderedMap<(SymbolId, u32), Slice>,
        body: &FunctionBody,
        roots: &mut PointerRoots,
        allocations: &mut [Allocation],
        index: &[u32],
    ) -> Result<(), BadAlloc> {
        for at in 0..body.layout.len() {
            let b = body.layout[at];
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = body.instructions[i as usize];
                if inst.op == Opcode::Call {
                    let mut private_arguments = 0u32;
                    for p in 0..inst.extra_count {
                        private_arguments = private_arguments.wrapping_add(u32::from(
                            roots.of(body.operands[inst.extra_first.wrapping_add(p) as usize])?
                                != kNoId,
                        ));
                    }
                    for p in 0..inst.extra_count {
                        let root =
                            roots.of(body.operands[inst.extra_first.wrapping_add(p) as usize])?;
                        if root == kNoId {
                            continue;
                        }
                        let allocation = &mut allocations[index[root as usize] as usize];
                        if private_arguments != 1 {
                            allocation.valid = false;
                        } else if library_call(program, &inst, b"free", 1) && inst.r#type.is_void()
                        {
                            vector::push(&mut allocation.frees, i)?;
                        } else if inst.flags & IF_SIGNATURE.0 == 0
                            && inst.ops[0].is(ValueKind::Symbol)
                            && program.call_signature(&inst).is_some()
                            && program
                                .call_signature(&inst)
                                .expect("call_signature found above")
                                .parameter_count
                                == inst.extra_count
                            && Self::slice(program, slices, inst.ops[0].index, p)?.valid
                        {
                            vector::push(
                                &mut allocation.calls,
                                PrivateCall {
                                    instruction: i,
                                    callee: inst.ops[0].index,
                                    parameter: p,
                                },
                            )?;
                        } else {
                            allocation.valid = false;
                        }
                    }
                    let target = roots.of(inst.ops[0])?;
                    if target != kNoId {
                        allocations[index[target as usize] as usize].valid = false;
                    }
                    i = inst.next;
                    continue;
                }
                let mut operand = 0u32;
                for_each_operand_const(body, &inst, |value| {
                    let at = operand;
                    operand = operand.wrapping_add(1);
                    let root = roots.of(*value)?;
                    if root == kNoId {
                        return Ok(());
                    }
                    let allocation = &mut allocations[index[root as usize] as usize];
                    if address_step(&inst) && at == 0 {
                        return Ok(());
                    }
                    if private_write(&inst, at) {
                        vector::push(&mut allocation.writes, i)?;
                    } else {
                        allocation.valid = false;
                    }
                    Ok::<_, BadAlloc>(())
                })?;
                i = inst.next;
            }
        }
        Ok(())
    }
    fn caller(&mut self, symbol: SymbolId) -> Result<bool, StringError> {
        // Growth in the symbol and function vectors keeps the original
        // function's position. Borrow its body only for the current demand.
        let detail = self.program.symbols[symbol as usize].detail as usize;
        let shared = self.program.functions[detail]
            .body
            .get()
            .expect("a private allocation caller has a body");
        if !shared.code_labels.is_empty() {
            return Ok(false);
        }
        let mut allocations = Vec::new();
        for at in 0..shared.layout.len() {
            let b = shared.layout[at];
            let mut i = shared.blocks[b as usize].first;
            while i != kNoId {
                let inst = shared.instructions[i as usize];
                if inst.result != kNoId
                    && inst.r#type.is_pointer()
                    && (library_call(self.program, &inst, b"malloc", 1)
                        || library_call(self.program, &inst, b"calloc", 2))
                {
                    vector::push(
                        &mut allocations,
                        Allocation {
                            value: inst.result,
                            instruction: i,
                            valid: true,
                            writes: Vec::new(),
                            frees: Vec::new(),
                            calls: Vec::new(),
                        },
                    )?;
                }
                i = inst.next;
            }
        }
        if allocations.is_empty() {
            return Ok(false);
        }
        let mut roots = PointerRoots::new(shared)?;
        let mut index = Vec::new();
        vector::resize(&mut index, shared.temps.len(), kNoId)?;
        for k in 0..allocations.len() {
            roots.seed(allocations[k].value);
            index[allocations[k].value as usize] = k as u32;
        }
        Self::inspect(
            self.program,
            &mut self.slices,
            shared,
            &mut roots,
            &mut allocations,
            &index,
        )?;
        let mut discard = Vec::new();
        vector::resize(&mut discard, shared.instructions.len(), 0u8)?;
        let mut changed = false;
        for allocation in &mut allocations {
            if !allocation.valid || allocation.frees.is_empty() {
                continue;
            }
            for call in &allocation.calls {
                let slice =
                    Self::slice(self.program, &mut self.slices, call.callee, call.parameter)?;
                let mut demand = SliceDemand {
                    program: self.program,
                    stats: self.stats,
                    simplify: &mut self.simplify,
                    names: &mut self.names,
                    copies: &mut self.copies,
                    copied: &mut self.copied,
                };
                if demand.make_slice(call.callee, call.parameter, slice)? == kNoId {
                    allocation.valid = false;
                }
            }
            if !allocation.valid {
                continue;
            }
            for call in &allocation.calls {
                let copy =
                    Self::slice(self.program, &mut self.slices, call.callee, call.parameter)?.copy;
                let body = self.program.functions[detail]
                    .body
                    .get_mut()
                    .expect("the original caller body stays live");
                body.instructions[call.instruction as usize].ops[0] = Value::symbol(copy);
                let at = body.instructions[call.instruction as usize]
                    .extra_first
                    .wrapping_add(call.parameter);
                let zero = integer_value(body, integer_literal(0))?;
                body.operands[at as usize] = zero;
            }
            for &i in &allocation.writes {
                discard[i as usize] = 1;
            }
            changed = changed || !allocation.writes.is_empty() || !allocation.calls.is_empty();
        }
        let shared = self.program.functions[detail]
            .body
            .get()
            .expect("the original caller body stays live");
        if !allocator_observed(self.program, shared, &discard) {
            for allocation in &allocations {
                if !allocation.valid || allocation.frees.is_empty() {
                    continue;
                }
                discard[allocation.instruction as usize] = 1;
                for &i in &allocation.frees {
                    discard[i as usize] = 1;
                }
                changed = true;
            }
        }
        if !changed {
            return Ok(false);
        }
        {
            let body = self.program.functions[detail]
                .body
                .get_mut()
                .expect("the original caller body stays live");
            for at in 0..body.layout.len() {
                let b = body.layout[at];
                let mut prev = kNoId;
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let next = body.instructions[i as usize].next;
                    if discard[i as usize] != 0 {
                        unlink_after(body, b, prev, i);
                    } else {
                        prev = i;
                    }
                    i = next;
                }
            }
        }
        (self.simplify)(self.program, self.stats, symbol)?;
        self.slices.retain_prefix_from(&(symbol, 0), |key, slice| {
            if key.0 != symbol {
                None
            } else {
                Some(slice.copy != kNoId)
            }
        });
        Ok(true)
    }
    fn run(&mut self) -> Result<bool, StringError> {
        let mut changed = false;
        let count = self.program.symbols.len() as SymbolId;
        for s in 0..count {
            if self.program.symbols[s as usize].kind == SymbolKind::FunctionDefinition
                && !self.program.functions[self.program.symbols[s as usize].detail as usize]
                    .body
                    .is_null()
            {
                changed = self.caller(s)? || changed;
            }
        }
        Ok(changed)
    }
}
// A slice's map entry and the clone work are disjoint. This view never
// holds an original function body across simplification of the new one.
struct SliceDemand<'a, F> {
    program: &'a mut Program,
    stats: &'a mut OptimizerStats,
    simplify: &'a mut F,
    names: &'a mut u32,
    copies: &'a mut u32,
    copied: &'a mut u64,
}
impl<F: FnMut(&mut Program, &mut OptimizerStats, SymbolId) -> Result<(), BadAlloc>>
    SliceDemand<'_, F>
{
    fn make_slice(
        &mut self,
        source: SymbolId,
        parameter: u32,
        slice: &mut Slice,
    ) -> Result<SymbolId, StringError> {
        if slice.copy != kNoId {
            return Ok(slice.copy);
        }
        let detail = self.program.symbols[source as usize].detail;
        let original = &self.program.functions[detail as usize];
        let metadata = self.program.symbols[source as usize].metadata;
        let original_body = original.body.get().expect("slice source has a body");
        let size = instruction_count(original_body);
        if *self.copies >= kPrivateCopies || size > kPrivateCopyBudget.wrapping_sub(*self.copied) {
            return Ok(kNoId);
        }
        let mut name;
        loop {
            let mut digits = [0u8; 10];
            let mut end = 10;
            let mut n = *self.names;
            *self.names = self.names.wrapping_add(1);
            loop {
                end -= 1;
                digits[end] = b'0' + (n % 10) as u8;
                n /= 10;
                if n == 0 {
                    break;
                }
            }
            let mut temporary = ByteString::from_bytes(&digits[end..])?;
            temporary.insert_prefix(b"__private_output")?;
            name = temporary;
            let id = self.program.names().find_bytes(name.as_bytes());
            if !(id != 0 && self.program.find_symbol(id) != kNoId) {
                break;
            }
        }
        let mut function = Function {
            signature: original.signature,
            location: original.location,
            body: NullableOwned::default(),
        };
        function
            .body
            .reset(Some(super::interprocedural_cpp::copy_body(original_body)?));
        let mut signature = self.program.signatures[function.signature as usize];
        let mut parameters = sequence::copy(self.program.parameter_list(&signature))?;
        parameters[parameter as usize].metadata.object_bytes = 0;
        parameters[parameter as usize].metadata.alias = PALM_DEFAULT;
        signature.first_parameter = self.program.parameters.len() as u32;
        sequence::insert(&mut self.program.parameters, &parameters)?;
        function.signature = self.program.add_signature(&signature)?;
        let id = self.program.intern_name(name.as_bytes())?;
        let copy = self.program.symbol_for(id)?;
        let symbol = &mut self.program.symbols[copy as usize];
        symbol.kind = SymbolKind::FunctionDefinition;
        symbol.detail = self.program.functions.len() as u32;
        symbol.metadata = metadata;
        symbol.metadata.facts.binding = SBM_INTERNAL;
        symbol.metadata.object = 0;
        symbol.metadata.facts.flags &= !(SF_OBJECT_ROOT.0 | SF_KEEP_ALIAS.0);
        // Reserve before moving this owning local: C++ leaves function
        // intact on allocation failure, so parameters must unwind first.
        vector::reserve_one(&mut self.program.functions)?;
        vector::push(&mut self.program.functions, function)?;
        vector::push(&mut self.program.order, copy)?;
        let detail = self.program.symbols[copy as usize].detail;
        let body = self.program.functions[detail as usize]
            .body
            .get_mut()
            .expect("the copy has a body");
        let mut discard = Vec::new();
        vector::resize(&mut discard, body.instructions.len(), 0u8)?;
        for &i in &slice.writes {
            discard[i as usize] = 1;
        }
        for at in 0..body.layout.len() {
            let b = body.layout[at];
            let mut prev = kNoId;
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let next = body.instructions[i as usize].next;
                if discard[i as usize] != 0 {
                    unlink_after(body, b, prev, i);
                } else {
                    prev = i;
                }
                i = next;
            }
        }
        slice.copy = copy;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats.stores_removed = self
                .stats
                .stores_removed
                .wrapping_add(slice.writes.len() as u64);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats
                .stores_removed
                .add_value(slice.writes.len() as u64);
        }
        *self.copies = self.copies.wrapping_add(1);
        *self.copied = self.copied.wrapping_add(size);
        (self.simplify)(self.program, self.stats, copy)?;
        Ok(copy)
    }
}

pub fn elide_private_allocations(
    program: &mut Program,
    stats: &mut OptimizerStats,
    simplify: impl FnMut(&mut Program, &mut OptimizerStats, SymbolId) -> Result<(), BadAlloc>,
) -> Result<bool, StringError> {
    let mut pass = AllocationElision::new(program, stats, simplify);
    pass.run()
}
