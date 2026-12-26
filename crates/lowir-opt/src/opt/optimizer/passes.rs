use super::address_sinking_cpp::SINK_ADDRESSES;
use super::bit_recurrences_cpp::FOLD_BIT_RECURRENCES;
use super::bit_recurrences_h::BitTablePool;
use super::call_graph_h::{
    CallGraph, build_call_graph, prune_private_constant_data, prune_unreachable,
};
use super::code_sinking_cpp::PLACE_STEPS;
use super::field_access_cpp::{
    JOIN_FIELD_MOVES, JOIN_FIELD_TESTS, JOIN_VECTOR_FIELD_MOVES, NARROW_FIELD_LOADS,
    NARROW_FIELD_STORES, READ_PACKED_FIELDS,
};
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::loop_unrolling_cpp::UNROLL_SHORT_LOOPS;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_finishing::{Findings, Finisher, finish_functions};
use super::passes_h::DetachedContext;
use super::return_tables_cpp::{
    FORM_BYTE_RESULT_TABLES, FORM_PHI_RESULT_TABLES, FORM_RETURN_TABLES, GUARD_SPARSE_SWITCHES,
};
use super::target_model_h::Target;
use super::test_merging_cpp::{
    JOIN_BRANCH_TESTS, JOIN_BRANCH_TESTS_O3, MERGE_VALUE_TESTS, MERGE_VALUE_TESTS_O3,
};
use super::vector_literals_cpp::LOAD_VECTOR_LITERALS;
use crate::compat::threads::Threads;
use crate::compat::{BadAlloc, vector};

pub fn materialize_call_arguments(
    program: &Program,
    body: &mut FunctionBody,
    b: BlockId,
    prev: &mut InstId,
    call_id: InstId,
) -> Result<(), BadAlloc> {
    // call_boundary(...) == nullptr, through its reference form.
    let Some(sig) = program.call_signature(&body.instructions[call_id as usize]) else {
        return Ok(());
    };
    // params[k], read where k < sig.parameter_count: the source's
    // parameters_of(*sig) + k.
    let first_parameter = sig.first_parameter as usize;
    for k in 0u32.. {
        let call_inst = &body.instructions[call_id as usize];
        if k >= call_inst.extra_count {
            break;
        }
        let v = body.operands[call_inst.extra_first.wrapping_add(k) as usize];
        if v.is(ValueKind::Slot)
            && !body.slots[v.index as usize].r#type.is_object()
            && (k >= sig.parameter_count
                || program.parameters[first_parameter + k as usize]
                    .metadata
                    .pass
                    == PPM_DIRECT)
        {
            let r#type = body.slots[v.index as usize].r#type;
            let location = body.instructions[call_id as usize].location;
            let loaded =
                super::value_reads_cpp::materialize_slot_read(body, b, prev, v, r#type, location)?;
            let operand = body.instructions[call_id as usize]
                .extra_first
                .wrapping_add(k) as usize;
            body.operands[operand] = loaded;
            continue;
        }
        if k >= sig.parameter_count
            || program.parameters[first_parameter + k as usize]
                .metadata
                .pass
                == PPM_DIRECT
            || !v.is(ValueKind::Temp)
        {
            continue;
        }
        let r#type = body.temps[v.index as usize].r#type;
        if r#type.is_pointer() || r#type.is_object() {
            continue;
        }
        let location = body.instructions[call_id as usize].location;
        let slot = body.slots.len() as SlotId;
        crate::compat::cpp_try!(vector::push(
            &mut body.slots,
            Slot {
                name: 0,
                kind: SlotKind::Refarg,
                index: 0,
                reserved: 0,
                r#type,
            },
        ));
        let mut addr = make_instruction(Opcode::Addr, body.pointer_type());
        addr.ops[0] = Value::slot(slot);
        addr.location = location;
        let a = crate::compat::cpp_try!(append_instruction(body, addr));
        body.instructions[a as usize].result =
            crate::compat::cpp_try!(append_temp(body, body.pointer_type(), a));
        insert_after(body, b, *prev, a);
        let mut store = make_instruction(Opcode::Store, r#type);
        store.ops[0] = v;
        store.ops[1] = Value::temp(body.instructions[a as usize].result);
        store.location = location;
        let st = crate::compat::cpp_try!(append_instruction(body, store));
        insert_after(body, b, a, st);
        *prev = st;
        let operand = body.instructions[call_id as usize]
            .extra_first
            .wrapping_add(k) as usize;
        body.operands[operand] = Value::temp(body.instructions[a as usize].result);
    }
    Ok(())
}

// C++ function-local context_pool: shared capacities persist across callbacks
// and entry-point invocations. Only initialized at its original first demand.
#[derive(Default)]
struct ContextPool {
    cfg: Cfg,
    passed: Vec<u32>,
    uses: Vec<u32>,
    passed_stamp: u32,
    block_of: Vec<BlockId>,
}
impl Drop for ContextPool {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.block_of));
        drop(std::mem::take(&mut self.uses));
        drop(std::mem::take(&mut self.passed));
        drop(std::mem::take(&mut self.cfg));
    }
}

struct PooledContext<'a, 'ctx> {
    context: &'a mut super::passes_h::FunctionContext<'ctx>,
    pool: &'a mut ContextPool,
}
impl<'a, 'ctx> PooledContext<'a, 'ctx> {
    fn new(
        context: &'a mut super::passes_h::FunctionContext<'ctx>,
        pool: &'a mut ContextPool,
    ) -> Self {
        let mut pooled = Self { context, pool };
        pooled.exchange();
        pooled
    }
    fn exchange(&mut self) {
        std::mem::swap(&mut self.context.cfg, &mut self.pool.cfg);
        vector::swap(&mut self.context.passed, &mut self.pool.passed);
        std::mem::swap(&mut self.context.passed_stamp, &mut self.pool.passed_stamp);
        vector::swap(&mut self.context.uses, &mut self.pool.uses);
        vector::swap(&mut self.context.block_of, &mut self.pool.block_of);
    }
}
impl Drop for PooledContext<'_, '_> {
    fn drop(&mut self) {
        self.exchange();
    }
}

thread_local! {
    static CONTEXT_POOL: std::cell::RefCell<std::mem::ManuallyDrop<Option<ContextPool>>> =
        const { std::cell::RefCell::new(std::mem::ManuallyDrop::new(None)) };
}
// Registered once at first context_pool demand. A verifier can call
// exit(3) while its context has the scratch checked out. The process
// is ending in that case. The active pool cannot be borrowed or dropped.
extern "C" fn drop_context_pool(_: *mut std::ffi::c_void) {
    CONTEXT_POOL.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            drop(guard.take());
        }
    });
}

#[cfg(test)]
#[test]
fn teardown_during_verifier_exit_leaves_checked_out_context_alone() {
    with_context_pool(|_| drop_context_pool(std::ptr::null_mut()));
    CONTEXT_POOL.with(|cell| assert!(cell.borrow().is_some()));
    drop_context_pool(std::ptr::null_mut());
    CONTEXT_POOL.with(|cell| assert!(cell.borrow().is_none()));
}

#[cold]
#[inline(never)]
fn init_context_pool(slot: &mut Option<ContextPool>) -> &mut ContextPool {
    *slot = Some(ContextPool::default());
    crate::compat::static_destructors::register(drop_context_pool, 0);
    slot.as_mut().unwrap()
}
#[inline(always)]
fn with_context_pool<R>(f: impl FnOnce(&mut ContextPool) -> R) -> R {
    CONTEXT_POOL.with(|cell| {
        let mut guard = cell.borrow_mut();
        let pool = if guard.is_some() {
            guard.as_mut().unwrap()
        } else {
            init_context_pool(&mut guard)
        };
        f(pool)
    })
}

pub fn materialize_storage_arguments(
    program: &Program,
    body: &mut FunctionBody,
) -> Result<(), BadAlloc> {
    // layout is not mutated by the materializations, which only append
    // instructions and relink them. An instruction that needs no
    // materialization is read in place, and the in-place view is renewed
    // after every step that may append or relink.
    for k in 0..body.layout.len() {
        let b = body.layout[k];
        let mut i = body.blocks[b as usize].first;
        let mut prev = kNoId;
        let mut instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
        loop {
            // One test both ends the chain and bounds the record.
            let Some(inst) = instructions.get(i as usize) else {
                assert!(i == kNoId, "invalid instruction link");
                break;
            };
            if inst.op == Opcode::Asm {
                let count = body.instructions[i as usize].extra_count;
                let first = body.instructions[i as usize].extra_first;
                for k in 0..count {
                    let value = body.operands[first.wrapping_add(k) as usize];
                    if value.is(ValueKind::Slot) {
                        let r#type = body.slots[value.index as usize].r#type;
                        let location = body.instructions[i as usize].location;
                        let loaded = super::value_reads_cpp::materialize_slot_read(
                            body, b, &mut prev, value, r#type, location,
                        )?;
                        body.operands[first.wrapping_add(k) as usize] = loaded;
                    }
                }
            } else if inst.op == Opcode::Call {
                crate::compat::cpp_try!(
                    materialize_call_arguments(program, body, b, &mut prev, i,)
                );
            } else if inst.ops[0].is(ValueKind::Slot)
                || inst.ops[1].is(ValueKind::Slot)
                || inst.ops[2].is(ValueKind::Slot)
            {
                super::value_reads_cpp::materialize_slot_values(body, b, &mut prev, i)?;
            } else {
                prev = i;
                i = inst.next;
                continue;
            }
            instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
            prev = i;
            i = body.instructions[i as usize].next;
        }
    }
    Ok(())
}

pub fn inline_source_required(program: &mut Program) -> Result<(), BadAlloc> {
    let mut stats = super::optimizer_h::OptimizerStats::default();
    for at in 0..program.order.len() {
        let symbol = program.order[at];
        let declared = program.symbols[symbol as usize];
        if declared.kind == SymbolKind::FunctionDefinition
            && declared.metadata.facts.flags & SF_FORCE_INLINE.0 != 0
            && let Some(body) = program.functions[declared.detail as usize].body.get()
        {
            let mut allocates = false;
            for &block in &body.layout {
                let mut i = body.blocks[block as usize].first;
                while i != kNoId {
                    allocates = allocates || body.instructions[i as usize].op == Opcode::StackAlloc;
                    i = body.instructions[i as usize].next;
                }
            }
            if allocates && body.code_labels.is_empty() {
                with_function_context(
                    program,
                    symbol,
                    &mut stats,
                    0,
                    |context| -> Result<(), BadAlloc> {
                        with_context_pool(|pool| {
                            let pooled = PooledContext::new(context, pool);
                            super::constant_propagation_cpp::propagate_constants(pooled.context)?;
                            let (program, body) = pooled.context.program_and_body_mut();
                            super::fixed_allocations_cpp::materialize_fixed_allocations(
                                program, body,
                            )?;
                            super::fixed_allocations_cpp::scope_dynamic_allocations(body)?;
                            Ok(())
                        })
                    },
                )?;
            }
        }
    }
    let mut simplify = |program: &mut Program,
                        _: &mut OptimizerStats,
                        _: &mut Vec<u32>,
                        _: &mut Vec<u8>,
                        symbol: SymbolId|
     -> Result<(), BadAlloc> {
        if !program.functions[program.symbols[symbol as usize].detail as usize]
            .body
            .get()
            .expect("inline_source_required: a definition's body")
            .code_labels
            .is_empty()
        {
            return Ok(());
        }
        with_function_context(
            program,
            symbol,
            &mut stats,
            0,
            |context| -> Result<(), BadAlloc> {
                with_context_pool(|pool| {
                    let pooled = PooledContext::new(context, pool);
                    if pooled.context.program().debug.is_null()
                        && pooled.context.program().symbols[symbol as usize]
                            .metadata
                            .facts
                            .flags
                            & SF_FORCE_INLINE.0
                            != 0
                    {
                        let (program, body) = pooled.context.program_and_body_mut();
                        crate::compat::cpp_try!(materialize_storage_arguments(program, body));
                        crate::compat::cpp_try!(super::slot_promotion_cpp::promote_slots(
                            pooled.context
                        ));
                        {
                            let hoisted = super::dead_code_cpp::remove_dead_code(pooled.context);
                            crate::compat::cpp_try!(hoisted)
                        };
                        crate::compat::cpp_try!(super::eh_regions_cpp::strip_dead_regions(
                            pooled.context
                        ));
                    }
                    if pooled.context.program().symbols[symbol as usize]
                        .metadata
                        .facts
                        .flags
                        & SF_FORCE_INLINE.0
                        != 0
                    {
                        super::constant_propagation_cpp::propagate_constants(pooled.context)?;
                    }
                    crate::compat::cpp_try!(super::cfg_cleanup_cpp::cleanup_cfg(pooled.context));
                    Ok(())
                })
            },
        )
    };
    super::inliner_cpp::run_source_inline_wave(program, &mut simplify)
}

use super::optimizer_h::{InlineLimits, OptimizerOptions, OptimizerStats};
use super::passes_h::{FunctionContext, Pass, PassFunction, Settled, with_function_context};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use std::ffi::CStr;

pub fn legalize_i386_word_pairs(program: &mut Program, symbol: SymbolId) -> Result<(), BadAlloc> {
    let mut stats = OptimizerStats::default();
    with_function_context(program, symbol, &mut stats, 0, |context| {
        super::wide_integers_cpp::legalize_i386_in_context(context)
    })
}

/// Hand the fixed copies of `least..below` bytes in one body to the library.
pub fn call_library_for_long_copies(
    program: &mut Program,
    symbol: SymbolId,
    least: u64,
    below: u64,
) -> Result<bool, BadAlloc> {
    super::passes_h::with_function_body(program, symbol, |program, body| {
        let no_builtin = program.symbols[symbol as usize].metadata.facts.no_builtin;
        super::library_copies_cpp::call_library_for_long_copies(
            program, body, least, below, no_builtin,
        )
    })
}

/// Expand the word carriers of an already selected aggregate body.
pub(super) fn expand_aggregate_wide_result(
    program: &mut Program,
    symbol: SymbolId,
) -> Result<bool, BadAlloc> {
    let mut stats = OptimizerStats::default();
    with_function_context(program, symbol, &mut stats, 2, |context| {
        super::wide_integers_cpp::expand_wide_integers(context)
    })
}

const kScalarRounds: u32 = 4;
// Rounds of jump threading over a body whose loops have just been finished.
const kLateThreadRounds: u32 = 2;
const kHoistRounds: u32 = 4;
const kSelectRounds: u32 = 3;

// cleanup_cfg does not retain/compare its own pass identity in its source file.
static CLEANUP_CFG: PassFunction = PassFunction {
    run: super::cfg_cleanup_cpp::cleanup_cfg,
};
use super::aggregate_slots_cpp::SPLIT_AGGREGATE_SLOTS;
use super::block_lanes_cpp::PACK_BLOCK_LANES;
use super::code_sinking_cpp::SCHEDULE_INTEGER_VALUES;
use super::code_sinking_cpp::SINK_VALUES;
use super::constant_propagation_cpp::PROPAGATE_CONSTANTS;
use super::copy_coalescing_cpp::COALESCE_COPIES;
use super::counter_ranges_cpp::MARK_NO_WRAP_COUNTERS;
use super::counter_widening_cpp::{WIDEN_ACCUMULATORS, WIDEN_COUNTERS};
use super::dead_code_cpp::REMOVE_DEAD_CODE;
use super::eh_regions_cpp::{STRIP_DEAD_REGIONS, proves_nounwind, record_nounwind_calls};
use super::guarded_records_cpp::SPLIT_GUARDED_RECORD;
use super::jump_threading_cpp::FOLD_NONZERO_TESTS;
use super::jump_threading_cpp::SPECIALIZE_PHI_COMPARES;
use super::jump_threading_cpp::SPLIT_BRANCH_COMPARES;
use super::jump_threading_cpp::SPLIT_OR_BRANCHES;
use super::jump_threading_cpp::THREAD_JUMPS;
use super::long_latency_cpp::ISSUE_LONG_LATENCY;
use super::loop_interchange_cpp::INTERCHANGE_LOOPS;
use super::loop_literals_cpp::HOLD_LOOP_LITERALS;
use super::loop_load_cache_cpp::{CACHE_LOOP_LOADS, FORWARD_ADJACENT_LOOP_LOADS};
use super::loop_motion_cpp::HOIST_LOOP_INVARIANTS;
use super::loop_passes_cpp::HOIST_LOOP_LOADS;
use super::loop_passes_cpp::REMOVE_LOOPS;
use super::loop_passes_cpp::{COLLAPSE_FILL_LOOPS, VERSION_FILL_LOOPS};
use super::loop_passes_cpp::{UNROLL_LOOPS, UNROLL_VECTOR_LOOPS};
use super::loop_rotation_cpp::MERGE_LOOP_ENTRIES;
use super::loop_rotation_cpp::MERGE_LOOP_LATCHES;
use super::loop_rotation_cpp::SEPARATE_LOOP_NESTS;
use super::loop_rotation_cpp::{ROTATE_LOOPS, ROTATE_LOOPS_O3};
use super::loop_unswitch_cpp::UNSWITCH_LOOPS;
use super::loop_vectorizer_cpp::VECTORIZE_LOOPS;
use super::math_calls_cpp::COMBINE_SIN_COS;
use super::math_calls_cpp::GUARD_LIBRARY_MATH_CALLS;
use super::memory_forwarding_cpp::FORWARD_MEMORY;
use super::select_formation_cpp::FORM_SELECTS;
use super::slot_promotion_cpp::{PROMOTE_LATE_FLOAT_FIELDS, PROMOTE_SLOTS, SPLIT_FINAL_ADDRESSES};
use super::store_motion_cpp::PROMOTE_LOOP_MEMORY;
use super::strength_reduction_cpp::REDUCE_STRENGTH;
use super::strength_reduction_cpp::SINK_COUNTER_STEPS;
use super::switch_formation_cpp::FORM_SWITCHES;
use super::tail_recursion_cpp::ELIMINATE_TAIL_RECURSION;
use super::unsigned_ranges_cpp::MARK_UNSIGNED_RANGES;
use super::value_simplify_cpp::SIMPLIFY_VALUES;
use super::wide_integers_cpp::{EXPAND_WIDE_INTEGERS, EXPAND_WIDE_INTEGERS_O3};
use super::word_offsets;

fn count_program(program: &Program, instructions: &mut u64, blocks: &mut u64) {
    *blocks = 0;
    *instructions = 0;
    for function in &program.functions {
        let Some(body) = function.body.get() else {
            continue;
        };
        *instructions = instructions.wrapping_add(instruction_count(body));
        *blocks = blocks.wrapping_add(body.layout.len() as u64);
    }
}

fn materialize_storage_arguments_program(program: &mut Program) -> Result<(), BadAlloc> {
    for k in 0..program.functions.len() {
        if program.functions[k].body.is_null() {
            continue;
        }
        struct RestoreBody<'p> {
            program: &'p mut Program,
            detail: usize,
            owner: NullableOwned<FunctionBody>,
        }
        impl Drop for RestoreBody<'_> {
            fn drop(&mut self) {
                self.program.functions[self.detail].body = std::mem::take(&mut self.owner);
            }
        }
        let owner = std::mem::take(&mut program.functions[k].body);
        let mut guard = RestoreBody {
            program,
            detail: k,
            owner,
        };
        let body = guard.owner.get_mut().expect("live function body");
        crate::compat::cpp_try!(materialize_storage_arguments(guard.program, body));
    }
    Ok(())
}

fn record_switch_types(body: &mut FunctionBody) {
    let blocks = &body.blocks;
    let instructions = &mut body.instructions;
    let temps = &body.temps;
    for &b in &body.layout {
        let Some(blk) = blocks.get(b as usize) else {
            continue;
        };
        let Some(term) = instructions.get_mut(blk.last as usize) else {
            continue;
        };
        if term.op == Opcode::Switch && term.r#type.is_void() && term.ops[0].is(ValueKind::Temp) {
            term.r#type = temps[term.ops[0].index as usize].r#type;
        }
    }
}

fn unlinked_definition_used(context: &FunctionContext) -> Result<bool, BadAlloc> {
    {
        let body = &*context.body;
        let mut block_of = Vec::new();
        crate::compat::cpp_try!(map_instruction_blocks(body, &mut block_of));
        let mut found = false;
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId && !found {
                crate::compat::cpp_try!(for_each_operand_const(
                    body,
                    &body.instructions[i as usize],
                    |v| {
                        if v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                            let def = body.temps[v.index as usize].def;
                            found = found
                                || def == kNoId
                                || def as usize >= block_of.len()
                                || block_of[def as usize] == kNoId;
                        }
                        Ok::<_, BadAlloc>(())
                    },
                ));
                i = body.instructions[i as usize].next;
            }
        }
        Ok(found)
    }
}

fn write_verify_stderr(parts: &[&[u8]]) {
    for part in parts {
        crate::compat::borrowed_stdio::write_stderr(part);
    }
}

#[inline(always)]
fn verify(context: &mut FunctionContext, pass: &CStr) -> Result<(), StringError> {
    if !context.verify {
        return Ok(());
    }
    verify_active(context, pass)
}

#[cold]
#[inline(never)]
fn verify_program_pass(
    program: &Program,
    pass: &CStr,
    symbol: Option<SymbolId>,
    dump: &[u8],
) -> Result<bool, StringError> {
    let mut diagnostic = super::lowir_validator_h::Diagnostic::default();
    if super::lowir_validator_cpp::validate_constructed_program(program, &mut diagnostic, false)? {
        return Ok(true);
    }
    let description = super::lowir_validator_cpp::describe(program, &diagnostic)?;
    let name = symbol.map_or(b"".as_slice(), |id| {
        program.spelling_bytes(program.symbols[id as usize].name)
    });
    write_verify_stderr(&[
        b"lowiropt verify: invalid after ",
        pass.to_bytes(),
        if symbol.is_some() { b" in @" } else { b"" },
        name,
        b": ",
        description.as_bytes(),
        b"\n",
    ]);
    drop(description);
    if !dump.is_empty() {
        let path = ByteString::from_bytes(dump)?;
        super::lowir_text_writer_cpp::write_program_file(program, &path)?;
        return Ok(false);
    }
    crate::compat::process::exit(3);
}

#[cold]
#[inline(never)]
fn verify_active(context: &mut FunctionContext, pass: &CStr) -> Result<(), StringError> {
    let symbol = context.symbol;
    let dump = context.verify_dump().map(|d| d.to_vec());
    // Temporarily place the active body back into `program.functions[detail].body`
    // so full-program validation and optional dumps inspect the live IR.
    let detail = context.program().symbols[symbol as usize].detail as usize;
    struct RestoreActive<'a> {
        program: &'a mut Program,
        body: &'a mut FunctionBody,
        detail: usize,
        installed: bool,
    }
    impl Drop for RestoreActive<'_> {
        fn drop(&mut self) {
            if self.installed {
                if let Some(slot) = self.program.functions[self.detail].body.get_mut() {
                    std::mem::swap(slot, self.body);
                }
                self.program.functions[self.detail].body = NullableOwned::default();
            }
        }
    }
    let valid = {
        let (program, body) = context.program_and_body_mut();
        let installed = program.functions[detail].body.is_null();
        if installed {
            let owned = crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                std::mem::take(body)
            )));
            program.functions[detail].body.reset(Some(owned));
        }
        let guard = RestoreActive {
            program,
            body,
            detail,
            installed,
        };
        verify_program_pass(
            guard.program,
            pass,
            Some(symbol),
            dump.as_deref().unwrap_or_default(),
        )?
    };
    if valid {
        let Some(ref dump_bytes) = dump else {
            return Ok(());
        };
        if !crate::compat::cpp_try!(unlinked_definition_used(context)) {
            return Ok(());
        }
        let sym_name = context
            .program()
            .spelling_bytes(context.program().symbols[symbol as usize].name);
        write_verify_stderr(&[
            b"lowiropt verify: unlinked definition used after ",
            pass.to_bytes(),
            b" in @",
            sym_name,
            b"\n",
        ]);
        let (program, body) = context.program_and_body_mut();
        let installed = program.functions[detail].body.is_null();
        if installed {
            let owned = crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                std::mem::take(body)
            )));
            program.functions[detail].body.reset(Some(owned));
        }
        let guard = RestoreActive {
            program,
            body,
            detail,
            installed,
        };
        let path = crate::compat::cpp_try!(ByteString::from_bytes(dump_bytes));
        crate::compat::cpp_try!(super::lowir_text_writer_cpp::write_program_file(
            guard.program,
            &path,
        ));
    }
    Ok(())
}

fn verify_kept_analyses(context: &FunctionContext, pass: &CStr) -> Result<(), BadAlloc> {
    let body = &*context.body;
    let mut stale = false;
    if context.block_of_version == context.version
        && context.block_of_size == body.instructions.len()
    {
        let mut fresh = Vec::new();
        crate::compat::cpp_try!(map_instruction_blocks(body, &mut fresh));
        stale = fresh != context.block_of;
    }
    if context.uses_version == context.version && context.uses_size == body.temps.len() {
        let mut fresh = Vec::new();
        crate::compat::cpp_try!(count_uses(body, &mut fresh));
        stale = stale || fresh != context.uses;
    }
    let mut missed = false;
    if !context.eh_found.get() {
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId && !missed {
                missed = i < context.eh_read.get()
                    && is_eh_instruction(body.instructions[i as usize].op);
                i = body.instructions[i as usize].next;
            }
        }
    }
    if !stale && !missed {
        return Ok(());
    }
    let program = context.program();
    write_verify_stderr(&[
        b"lowiropt verify: stale ",
        if missed {
            b"EH reading" as &[u8]
        } else {
            b"block map or use counts" as &[u8]
        },
        b" after ",
        pass.to_bytes(),
        b" in @",
        program.spelling_bytes(program.symbols[context.symbol as usize].name),
        b"\n",
    ]);
    crate::compat::process::exit(3)
}

fn enable_verify<'a>(context: &mut FunctionContext<'a>, options: &'a OptimizerOptions) {
    context.verify = options.verify_passes;
    let dump = if options.verify_dump.is_empty() {
        None
    } else {
        Some(options.verify_dump.as_bytes())
    };
    context.set_verify_dump(dump);
}

fn run_pass(context: &mut FunctionContext, pass: Pass, name: &CStr) -> Result<bool, StringError> {
    for s in &context.settled {
        if s.pass.is_some_and(|p| std::ptr::eq(p, pass)) && s.version == context.version {
            return Ok(s.reported);
        }
    }
    context.kept_body = None;
    context.running = Some(pass);
    context.left_ordered = false;
    let was_ordered = context.ordered_version == context.version;
    let changed = crate::compat::cpp_try!((pass.run)(context));
    context.running = None;
    if changed {
        word_offsets::sign_offsets(&mut context.body)?;
    }
    crate::compat::cpp_try!(verify(context, name));
    if changed && !context.kept_body.is_some_and(|p| std::ptr::eq(p, pass)) {
        if (std::ptr::eq(pass, &PROPAGATE_CONSTANTS) || std::ptr::eq(pass, &REMOVE_DEAD_CODE))
            && context.block_of_version == context.version
        {
            context.block_of_version = context.block_of_version.wrapping_add(1);
        }
        context.version = context.version.wrapping_add(1);
        if context.left_ordered
            || (was_ordered
                && (std::ptr::eq(pass, &REMOVE_DEAD_CODE)
                    || std::ptr::eq(pass, &PROPAGATE_CONSTANTS)))
        {
            context.ordered_version = context.version;
        }
        if context.verify {
            crate::compat::cpp_try!(verify_kept_analyses(context, name));
        }
        if std::ptr::eq(pass, &REMOVE_DEAD_CODE) {
            // One run removes all that nothing needs.
            settle(context, pass, false)?;
            if context.dead_values_only {
                let version = context.version;
                for s in &mut context.settled {
                    if s.pass.is_some_and(|p| std::ptr::eq(p, &FORWARD_MEMORY))
                        && s.version.wrapping_add(1) == version
                        && !s.reported
                    {
                        s.version = version;
                    }
                }
            }
        }
        return Ok(true);
    }
    if context.verify {
        crate::compat::cpp_try!(verify_kept_analyses(context, name));
    }
    settle(context, pass, changed)?;
    Ok(changed)
}

// Another run of `pass` on the body as it is now would only report `reported`.
fn settle(context: &mut FunctionContext, pass: Pass, reported: bool) -> Result<(), StringError> {
    let version = context.version;
    let mut settled = context.settled.iter_mut();
    if let Some(s) = settled.find(|s| s.pass.is_some_and(|p| std::ptr::eq(p, pass))) {
        (s.version, s.reported) = (version, reported);
        return Ok(());
    }
    crate::compat::cpp_try!(vector::push(
        &mut context.settled,
        Settled {
            pass: Some(pass),
            version,
            reported,
        },
    ));
    Ok(())
}

// Fields through their own bytes, and what the narrower values simplify to.
fn narrow_fields(context: &mut FunctionContext, branches: bool) -> Result<bool, StringError> {
    let mut changed = false;
    if run_pass(context, &NARROW_FIELD_STORES, c"narrow_field_stores")? {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    let loads = if branches
        && !context.body.slots.is_empty()
        && context.program().target == Target::Linux
    {
        &super::field_access_cpp::NARROW_BRANCH_LOADS
    } else {
        &NARROW_FIELD_LOADS
    };
    if run_pass(context, loads, c"narrow_field_loads")? {
        changed = true;
    }
    if changed {
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        if context.body.layout.len() > 1 && run_pass(context, &FORM_SELECTS, c"form_selects")? {
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        }
    }
    Ok(changed)
}

const kUnrollNest: u32 = 4;
// Each run unrolls a bounded batch of loops, so a body with many sibling
// loops (a string match is one bounded byte compare per candidate) needs
// more runs than a loop nest has levels.
const kUnrollSiblingRuns: u32 = 8;

// Only the arguments of existing calls changed. Promote the fields
// that no longer escape and fold the new reads back to their stores.
fn simplify_snapshot_caller(
    program: &mut Program,
    symbol: SymbolId,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
) -> Result<(), StringError> {
    let mut owned = DetachedContext::new(program, symbol, stats, options.level);
    with_context_pool(|pool| {
        let pooled = PooledContext::new(&mut owned, pool);
        let context = &mut *pooled.context;
        enable_verify(context, options);
        verify(context, c"snapshot arguments")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        run_pass(context, &SPLIT_AGGREGATE_SLOTS, c"split_aggregate_slots")?;
        run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
        run_pass(context, &FORWARD_MEMORY, c"forward_memory")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        context.compact_body()?;
        Ok(())
    })
}

fn simplify_function(
    program: &mut Program,
    symbol: SymbolId,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
    (nounwind, unwritten, sealed): (&mut Vec<u8>, &mut Vec<u8>, &Vec<u8>),
    return_table_names: &mut u32,
    unrolled: &mut Vec<u32>,
) -> Result<(), StringError> {
    let level = options.level;
    let mut owned_context = DetachedContext::new(program, symbol, stats, level);
    let addressed = !owned_context.body.code_labels.is_empty();
    with_context_pool(|pool| {
        let pooled = PooledContext::new(&mut owned_context, pool);
        let context = &mut *pooled.context;
        context.set_nounwind(Some(nounwind));
        context.set_unwritten(Some(unwritten));
        context.set_sealed(Some(sealed));
        context.set_return_table_names(Some(return_table_names));
        enable_verify(context, options);
        crate::compat::cpp_try!(verify(context, c"inlining"));
        record_switch_types(&mut context.body);
        if addressed {
            context.level = 1;
            for _round in 0..kScalarRounds {
                context.level = level;
                let mut changed =
                    run_pass(context, &SPLIT_AGGREGATE_SLOTS, c"split_aggregate_slots")?;
                context.level = if level >= 2 { 2 } else { 1 };
                changed = run_pass(context, &PROMOTE_SLOTS, c"promote_slots")? || changed;
                changed =
                    run_pass(context, &PROPAGATE_CONSTANTS, c"propagate_constants")? || changed;
                changed = run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")? || changed;
                changed = run_pass(context, &FORWARD_MEMORY, c"forward_memory")? || changed;
                changed = run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")? || changed;
                changed = run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")? || changed;
                if !changed {
                    break;
                }
            }
            context.compact_body()?;
            return Ok(());
        }
        // Scalar slots first: the lowering keeps locals in slots, so scalar
        // rounds see their values once promoted. An object slot splits best
        // after a round has simplified the copies that fill it, so a body with
        // one has its round first. A split exposes fields whose copies may
        // split another slot, and a promotion addresses that only flowed
        // through a slot (once a round has propagated them or removed the uses
        // that kept it): another attempt follows each round while slots remain.
        // At least one round of scalar passes runs; a later one only after
        // another change.
        let mut object_slots = false;
        for slot in &context.body.slots {
            object_slots = object_slots || slot.r#type.is_object();
        }
        if object_slots {
            // Before a word over two fields is forwarded from their stores.
            if level >= 3 {
                run_pass(context, &READ_PACKED_FIELDS, c"read_packed_fields")?;
            }
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        for round in (if object_slots { 1 } else { 0 })..4 {
            let mut changed = level >= 3
                && object_slots
                && run_pass(context, &READ_PACKED_FIELDS, c"read_packed_fields")?;
            changed = crate::compat::cpp_try!(run_pass(
                context,
                &SPLIT_AGGREGATE_SLOTS,
                c"split_aggregate_slots",
            )) || changed;
            if changed {
                crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            }
            changed = crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots",))
                || changed;
            if !changed && round != 0 {
                break;
            }
            crate::compat::cpp_try!(scalar_rounds(context));
            if context.body.slots.is_empty() {
                break;
            }
        }
        let mut again = crate::compat::cpp_try!(run_pass(
            context,
            &STRIP_DEAD_REGIONS,
            c"strip_dead_regions",
        ));
        again = crate::compat::cpp_try!(run_pass(context, &COALESCE_COPIES, c"coalesce_copies",))
            || again;
        if again {
            // A slot a forwarded copy left with field accesses only splits now.
            if !context.body.slots.is_empty()
                && crate::compat::cpp_try!(run_pass(
                    context,
                    &SPLIT_AGGREGATE_SLOTS,
                    c"split_aggregate_slots",
                ))
            {
                crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            }
            if !context.body.slots.is_empty() {
                crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots",));
            }
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        if level >= 2
            && crate::compat::cpp_try!(run_pass(
                context,
                &ELIMINATE_TAIL_RECURSION,
                c"eliminate_tail_recursion",
            ))
        {
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        again = crate::compat::cpp_try!(run_pass(context, &REMOVE_LOOPS, c"remove_loops"));
        let rolled = super::function_ir_cpp::instruction_count(&context.body);
        let mut unrolling = false;
        let runs = if level >= 3 {
            kUnrollSiblingRuns
        } else {
            kUnrollNest
        };
        for nest in 0..runs {
            if options.minimize_size
                || !crate::compat::cpp_try!(run_pass(context, &UNROLL_LOOPS, c"unroll_loops"))
            {
                break;
            }
            again = true;
            unrolling = true;
            if nest + 1 == runs {
                break;
            }
            crate::compat::cpp_try!(scalar_rounds(context));
            again = false;
        }
        if crate::compat::cpp_try!(run_pass(context, &FORM_SWITCHES, c"form_switches")) {
            again = true;
        }
        if again {
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        if unrolling {
            // Unrolling a byte copy can expose a word load in an outer
            // loop. Make it visible to loop memory promotion and widening.
            if level >= 3
                && context.body.slots.iter().any(|slot| {
                    slot.r#type.is_integer() && matches!(storage_bytes(slot.r#type), 2 | 4 | 8)
                })
                && run_pass(context, &NARROW_FIELD_STORES, c"narrow_field_stores")?
            {
                run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
            }
            let now = super::function_ir_cpp::instruction_count(&context.body);
            if unrolled.len() <= symbol as usize {
                crate::compat::cpp_try!(vector::resize(
                    unrolled,
                    context.program().symbols.len(),
                    0u32
                ));
            }
            if now > rolled {
                unrolled[symbol as usize] =
                    unrolled[symbol as usize].wrapping_add((now - rolled) as u32);
            }
        }
        let sym_len = context.program().symbols.len();
        if let Some(nw) = context.nounwind_mut()
            && nw.len() <= symbol as usize
        {
            crate::compat::cpp_try!(vector::resize(nw, sym_len, 0u8)); // a folded copy made after the start
        }
        let proven = proves_nounwind(context, false);
        if let Some(nw) = context.nounwind_mut() {
            nw[symbol as usize] = proven as u8;
        }
        let name_returned = if level >= 3 {
            &NAME_RETURNED_SLOT_O3
        } else {
            &NAME_RETURNED_SLOT
        };
        if level >= 2
            && crate::compat::cpp_try!(run_pass(context, name_returned, c"name_returned_slot",))
        {
            crate::compat::cpp_try!(scalar_rounds(context));
        }
        if level >= 1 {
            crate::compat::cpp_try!(run_pass(context, &SPLIT_OR_BRANCHES, c"split_or_branches",));
            crate::compat::cpp_try!(run_pass(
                context,
                &SPECIALIZE_PHI_COMPARES,
                c"specialize_phi_compares",
            ));
            crate::compat::cpp_try!(run_pass(
                context,
                &SPLIT_BRANCH_COMPARES,
                c"split_branch_compares",
            ));
        }
        if run_pass(context, &FORM_PHI_RESULT_TABLES, c"form_phi_result_tables")? {
            scalar_rounds(context)?;
        }
        if run_pass(context, &FORM_RETURN_TABLES, c"form_return_tables")? {
            scalar_rounds(context)?;
        }
        crate::compat::cpp_try!(context.compact_body());
        Ok(())
    })
}

fn has_loop(context: &mut FunctionContext) -> Result<bool, StringError> {
    {
        let cfg = crate::compat::cpp_try!(context.ensure_cfg_light());
        if let &[b] = cfg.rpo.as_slice() {
            // A sole reachable block can only have a back edge to itself.
            return Ok(cfg.succ.offsets()[b as usize] != cfg.succ.offsets()[b as usize + 1]);
        }
        let mut order = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut order, cfg.block_count as usize, 0u32,));
        for r in 0..cfg.rpo.len() {
            order[cfg.rpo[r] as usize] = r as u32;
        }
        for &b in &cfg.rpo {
            for k in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b as usize + 1] {
                if order[cfg.succ.targets()[k as usize] as usize] <= order[b as usize] {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

fn copies_code(context: &FunctionContext) -> bool {
    ((&context.program().symbols)[context.symbol as usize]
        .metadata
        .facts
        .flags
        & SF_COLD.0)
        == 0
}

// Trace the same four source pointer/copy steps, without following a new graph.
fn addressed_slot(body: &FunctionBody, mut v: Value) -> u32 {
    for _depth in 0..4 {
        if !v.is(ValueKind::Temp) || v.index as usize >= body.temps.len() {
            break;
        }
        let def = body.temps[v.index as usize].def;
        if def == kNoId {
            return kNoId;
        }
        let inst = &body.instructions[def as usize];
        if inst.op == Opcode::Addr {
            return if inst.ops[0].is(ValueKind::Slot) {
                inst.ops[0].index
            } else {
                kNoId
            };
        }
        if inst.op != Opcode::Index && !(inst.op == Opcode::Copy && inst.r#type.is_pointer()) {
            return kNoId;
        }
        v = inst.ops[0];
    }
    if v.is(ValueKind::Slot) {
        v.index
    } else {
        kNoId
    }
}

fn has_local_vector_self_pointer(body: &FunctionBody) -> Result<bool, BadAlloc> {
    const kVectorAggregateBytes: u64 = 256;
    const VECTOR_STORE: u8 = 1;
    const SELF_POINTER_STORE: u8 = 2;
    let mut stores = Vec::new();
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            i = inst.next;
            if inst.op != Opcode::Store
                || inst.flags & IF_VOLATILE.0 != 0
                || (!inst.r#type.is_vector() && !inst.r#type.is_pointer())
            {
                continue;
            }
            let slot = addressed_slot(body, inst.ops[1]);
            if slot == kNoId
                || !body.slots[slot as usize].r#type.is_object()
                || storage_bytes(body.slots[slot as usize].r#type) > kVectorAggregateBytes
            {
                continue;
            }
            if stores.is_empty() {
                vector::resize(&mut stores, body.slots.len(), 0)?;
            }
            if inst.r#type.is_vector() {
                stores[slot as usize] |= VECTOR_STORE;
            } else if addressed_slot(body, inst.ops[0]) == slot {
                stores[slot as usize] |= SELF_POINTER_STORE;
            }
            if stores[slot as usize] == VECTOR_STORE | SELF_POINTER_STORE {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn promote_loop_fields(
    context: &mut FunctionContext,
    loops_changed: bool,
) -> Result<bool, StringError> {
    {
        let body = &*context.body;
        let slots = &body.slots;
        if slots.is_empty() {
            return Ok(false);
        }
        let revisit = has_local_vector_self_pointer(body)?;
        let scalar = loops_changed
            && slots
                .iter()
                .any(|slot| slot.r#type.is_object() && storage_bytes(slot.r#type) <= 128);
        if !revisit && !scalar {
            return Ok(false);
        }
        let forwarded = revisit && run_pass(context, &FORWARD_MEMORY, c"forward_memory")?;
        if forwarded {
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
        let first_new_field = context.body.slots.len() as SlotId;
        if !run_pass(context, &SPLIT_AGGREGATE_SLOTS, c"split_aggregate_slots")? {
            return Ok(forwarded);
        }
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        context.conditional_float_fields_from = first_new_field;
        run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
        context.conditional_float_fields_from = kNoId;
        scalar_rounds(context)?;
        Ok(true)
    }
}

fn calls_known_memory(context: &FunctionContext) -> Result<bool, BadAlloc> {
    let program = context.program();
    let body = &*context.body;
    let mut uses = Vec::<u8>::new();
    let mut note = |slot: u32, usage: u8| -> Result<bool, BadAlloc> {
        if slot == kNoId || slot as usize >= body.slots.len() {
            return Ok(false);
        }
        vector::resize(&mut uses, body.slots.len(), 0)?;
        uses[slot as usize] |= usage;
        Ok(uses[slot as usize] == 3)
    };
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            if (inst.op == Opcode::Load || inst.op == Opcode::CopyObject)
                && note(addressed_slot(body, inst.ops[0]), 2)?
            {
                return Ok(true);
            }
            if inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Symbol) {
                let s = inst.ops[0].index as usize;
                if program.is_read_only(s as SymbolId)
                    || (s < program.function_writes.len() && program.function_writes[s].bytes != 0)
                {
                    return Ok(true);
                }
                if s < program.unkept_parameters.len() && program.unkept_parameters[s] != 0 {
                    for k in 0..inst.extra_count {
                        if unkept_argument(program, inst, k)
                            && note(
                                addressed_slot(
                                    body,
                                    body.operands[inst.extra_first.wrapping_add(k) as usize],
                                ),
                                1,
                            )?
                        {
                            return Ok(true);
                        }
                    }
                }
            }
            // (The body is borrowed shared: inst is still instruction i.)
            i = inst.next;
        }
    }
    Ok(false)
}

fn hoist_loops(context: &mut FunctionContext) -> Result<bool, StringError> {
    {
        let mut changed =
            crate::compat::cpp_try!(run_pass(context, &HOIST_LOOP_LOADS, c"hoist_loop_loads",));
        for _round in 0..kHoistRounds {
            if !(crate::compat::cpp_try!(run_pass(
                context,
                &HOIST_LOOP_INVARIANTS,
                c"hoist_loop_invariants",
            ))) {
                break;
            }
            changed = true;
            if !crate::compat::cpp_try!(run_pass(context, &HOIST_LOOP_LOADS, c"hoist_loop_loads",))
            {
                break;
            }
        }
        Ok(changed)
    }
}

fn finish_loops(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    {
        let mut changed = false;
        let level = options.level;
        if level >= 3
            && !options.minimize_size
            && super::slot_promotion_cpp::has_final_address_candidate(context)
            && run_pass(context, &SPLIT_FINAL_ADDRESSES, c"split_final_addresses")?
        {
            run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
            changed = true;
        }
        if level >= 3 && run_pass(context, &SEPARATE_LOOP_NESTS, c"separate_loop_nests")? {
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            changed = true;
        }
        changed =
            crate::compat::cpp_try!(run_pass(context, &HOIST_LOOP_LOADS, c"hoist_loop_loads",))
                || changed;
        changed = crate::compat::cpp_try!(hoist_loops(context)) || changed;
        let copies = !options.minimize_size && copies_code(context);
        let fill_pass = if copies {
            &VERSION_FILL_LOOPS
        } else {
            &COLLAPSE_FILL_LOOPS
        };
        if crate::compat::cpp_try!(run_pass(context, fill_pass, c"version_fill_loops",)) {
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        if level >= 3
            && crate::compat::cpp_try!(run_pass(
                context,
                &MERGE_LOOP_LATCHES,
                c"merge_loop_latches",
            ))
        {
            crate::compat::cpp_try!(run_pass(context, &REMOVE_LOOPS, c"remove_loops"));
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        // (Last: the counters' facts hold for the instructions as they stand.)
        changed = crate::compat::cpp_try!(run_pass(
            context,
            &MARK_NO_WRAP_COUNTERS,
            c"mark_no_wrap_counters",
        )) || changed;
        // O3: rotated loops, what each pass loads anew and what the latch just
        // read meeting at the new header, where the preheader may load it once.
        if level >= 3
            && crate::compat::cpp_try!(run_pass(
                context,
                &MERGE_LOOP_ENTRIES,
                c"merge_loop_entries",
            ))
        {
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
        }
        // A cold function's loops still run when it does: they take the plain
        // rotation, a copy of a short test, and none of the larger copies.
        let rotate = if copies {
            &ROTATE_LOOPS_O3
        } else {
            &ROTATE_LOOPS
        };
        if level >= 3
            && !options.minimize_size
            && crate::compat::cpp_try!(run_pass(context, rotate, c"rotate_loops"))
        {
            crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
            // (Latches now test what their headers read. A guard of literals goes.)
            crate::compat::cpp_try!(run_pass(
                context,
                &FOLD_NONZERO_TESTS,
                c"fold_nonzero_tests",
            ));
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            if run_pass(context, &FORWARD_MEMORY, c"forward_memory")? {
                run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            if run_pass(context, &SEPARATE_LOOP_NESTS, c"separate_loop_nests")? {
                run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            }
            crate::compat::cpp_try!(hoist_loops(context));
            changed = true;
        }
        // O3: a loop per value of a test it need not repeat, then what each copy's
        // straight code leaves.
        if level >= 3
            && copies
            && crate::compat::cpp_try!(run_pass(context, &UNSWITCH_LOOPS, c"unswitch_loops",))
        {
            crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            if run_pass(context, &FORWARD_MEMORY, c"forward_memory")? {
                run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(
                context,
                &HOIST_LOOP_INVARIANTS,
                c"hoist_loop_invariants",
            ));
            crate::compat::cpp_try!(hoist_loops(context));
            changed = true;
        }
        // O3: what each pass of a loop stores stays in a register; the exit's
        // store then reaches the loop around it.
        if level >= 3
            && crate::compat::cpp_try!(run_pass(
                context,
                &PROMOTE_LOOP_MEMORY,
                c"promote_loop_memory",
            ))
        {
            crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
            crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory"));
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            changed = true;
        }
        // O3: swapped nests, then what their new inner loops leave behind.
        if level >= 3
            && crate::compat::cpp_try!(run_pass(context, &INTERCHANGE_LOOPS, c"interchange_loops",))
        {
            // (A load's address may be arithmetic the swap made invariant.)
            crate::compat::cpp_try!(run_pass(
                context,
                &HOIST_LOOP_INVARIANTS,
                c"hoist_loop_invariants",
            ));
            crate::compat::cpp_try!(hoist_loops(context));
            changed = true;
        }
        if level >= 3
            && crate::compat::cpp_try!(run_pass(context, &CACHE_LOOP_LOADS, c"cache_loop_loads",))
        {
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            changed = true;
        }
        // O3: loops in lanes, then what their guards and exits leave.
        if level >= 3 {
            changed = crate::compat::cpp_try!(run_pass(
                context,
                &MARK_UNSIGNED_RANGES,
                c"mark_unsigned_ranges"
            )) || changed;
        }
        context.split_integer_reductions =
            options.split_integer_reductions && !options.minimize_size;
        let mut reshaped = false;
        if level >= 3
            && copies
            && options.vectorize
            && crate::compat::cpp_try!(run_pass(context, &VECTORIZE_LOOPS, c"vectorize_loops",))
        {
            crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
            crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            if super::passes_h::unrolls_vector_loops(context.program()) {
                for _round in 0..2 {
                    if !crate::compat::cpp_try!(run_pass(
                        context,
                        &UNROLL_VECTOR_LOOPS,
                        c"unroll_vector_loops"
                    )) {
                        break;
                    }
                    crate::compat::cpp_try!(run_pass(
                        context,
                        &SIMPLIFY_VALUES,
                        c"simplify_values"
                    ));
                    crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
                    crate::compat::cpp_try!(run_pass(
                        context,
                        &REMOVE_DEAD_CODE,
                        c"remove_dead_code"
                    ));
                }
            }
            run_pass(context, &HOIST_LOOP_INVARIANTS, c"hoist_loop_invariants")?;
            reshaped = true;
            changed = true;
        }
        // O2: products of a counter, after everything that reads a loop's shape.
        if crate::compat::cpp_try!(run_pass(context, &REDUCE_STRENGTH, c"reduce_strength")) {
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        if copies
            && crate::compat::cpp_try!(run_pass(
                context,
                &UNROLL_SHORT_LOOPS,
                c"unroll_short_loops"
            ))
        {
            if crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")) {
                crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
            reshaped = level >= 3;
            changed = true;
        }
        // O3: an inner loop over a small array is now straight code, and what a
        // round of the outer loop stores there the next one loads.
        if reshaped && run_pass(context, &PROMOTE_LOOP_MEMORY, c"promote_loop_memory")? {
            run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
            run_pass(context, &FORWARD_MEMORY, c"forward_memory")?;
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        }
        if crate::compat::cpp_try!(run_pass(context, &WIDEN_COUNTERS, c"widen_counters")) {
            if level >= 3 {
                crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values"));
            }
            crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            changed = true;
        }
        if crate::compat::cpp_try!(run_pass(
            context,
            &SINK_COUNTER_STEPS,
            c"sink_counter_steps",
        )) {
            changed = true;
        }
        Ok(changed)
    }
}

fn names_symbol(body: &FunctionBody, marked: &[u8]) -> bool {
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let mut found = false;
            for_each_operand_const(body, &body.instructions[i as usize], |v| {
                found = found
                    || (v.is(ValueKind::Symbol)
                        && (v.index as usize) < marked.len()
                        && marked[v.index as usize] != 0);
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            if found {
                return true;
            }
            i = body.instructions[i as usize].next;
        }
    }
    false
}

fn form_late_selects(context: &mut FunctionContext) -> Result<bool, StringError> {
    {
        // A single block cannot have distinct arms to merge.
        if context.body.layout.len() == 1 {
            return Ok(false);
        }
        let first_new = context.body.instructions.len();
        let mut changed = false;
        for _round in 0..kSelectRounds {
            if !run_pass(context, &FORM_SELECTS, c"form_selects")? {
                break;
            }
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            changed = true;
        }
        if changed
            && (&context.body.instructions)[first_new..]
                .iter()
                .any(|inst| {
                    inst.op == Opcode::Select
                        && inst.r#type.is_integer()
                        && ((inst.ops[1].is(ValueKind::Integer)
                            && (inst.ops[2].is(ValueKind::Integer) || inst.ops[2] == inst.ops[0]))
                            || super::value_simplify_cpp::tagged_payload(&context.body, inst)
                                .is_some())
                })
            && run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?
        {
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
        Ok(changed)
    }
}

pub(super) fn finish_function(
    program: &mut Program,
    symbol: SymbolId,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
    (nounwind, unwritten, sealed): (&mut Vec<u8>, &mut Vec<u8>, &Vec<u8>),
    moved: Option<&Vec<u8>>,
    (bit_tables, return_table_names): (&mut BitTablePool, &mut u32),
) -> Result<(), StringError> {
    {
        let detail = program.symbols[symbol as usize].detail;
        let addressed = !program.functions[detail as usize]
            .body
            .get()
            .expect("finish_function: a definition's body")
            .code_labels
            .is_empty();
        if addressed && (options.level < 3 || options.minimize_size) {
            return Ok(());
        }
        let mut owned_context = DetachedContext::new(program, symbol, stats, 2);
        with_context_pool(|pool| {
            let pooled = PooledContext::new(&mut owned_context, pool);
            let context = &mut *pooled.context;
            context.set_nounwind(Some(nounwind));
            context.set_unwritten(Some(unwritten));
            context.set_sealed(Some(sealed));
            context.set_bit_tables(if options.level >= 3 {
                Some(bit_tables)
            } else {
                None
            });
            context.set_return_table_names(Some(return_table_names));
            context.float_selects = options.level >= 3;
            enable_verify(context, options);
            // Rotation itself excludes loops containing an indirect entry.
            if addressed {
                let rotate = if options.level >= 3 && !options.minimize_size {
                    &ROTATE_LOOPS_O3
                } else {
                    &ROTATE_LOOPS
                };
                if copies_code(context) && run_pass(context, rotate, c"rotate_loops")? {
                    run_pass(context, &PROMOTE_SLOTS, c"promote_slots")?;
                }
                return Ok(());
            }
            // What a call's newly proved memory footprint no longer hides, and the
            // loads of globals the late static initialization gave data (and the
            // addresses of the stores it removed).
            let known = calls_known_memory(context)?;
            let mut changed = known
                && crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory",));
            if known
                && options.level >= 3
                && !context.body.slots.is_empty()
                && context.program().target == Target::Linux
            {
                changed = run_pass(
                    context,
                    &super::copy_coalescing_cpp::FORWARD_RESULTS,
                    c"forward_results",
                )? || changed;
            }
            if let Some(moved) = moved
                && names_symbol(&context.body, moved)
            {
                crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
                changed = true;
            }
            finish_optimization_passes(context, options, changed)
        })
    }
}

fn finish_loop_optimizations(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
    mut changed: bool,
) -> Result<(bool, bool), StringError> {
    let had_loops = crate::compat::cpp_try!(has_loop(context));
    let loops_changed = had_loops && finish_loops(context, options)?;
    if had_loops && options.level >= 3 {
        changed = promote_loop_fields(context, loops_changed)? || changed;
    }
    if loops_changed {
        form_late_selects(context)?;
        changed = true;
    }
    if loops_changed && options.level >= 3 && !options.minimize_size {
        // Rotation copies a loop's first test in front of the loop, where
        // the values entering it are often known, and the exits of a
        // rotated or unrolled loop meet tests of what they carry out. The
        // loops have their final shape now, so those edges thread.
        for _round in 0..kLateThreadRounds {
            if !run_pass(context, &THREAD_JUMPS, c"thread_jumps")? {
                break;
            }
            run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        }
    }
    if had_loops
        && options.level >= 3
        && run_pass(
            context,
            &PROMOTE_LATE_FLOAT_FIELDS,
            c"promote_late_float_fields",
        )?
    {
        scalar_rounds(context)?;
        changed = true;
    }
    if options.level >= 3 && run_pass(context, &FOLD_BIT_RECURRENCES, c"fold_bit_recurrences")? {
        let sym_len = context.program().symbols.len();
        if let Some(nw) = context.nounwind_mut() {
            vector::resize(nw, sym_len, 0)?;
        }
        if let Some(uw) = context.unwritten_mut() {
            vector::resize(uw, sym_len, 0)?;
        }
        scalar_rounds(context)?;
        run_pass(context, &HOIST_LOOP_INVARIANTS, c"hoist_loop_invariants")?;
        changed = true;
    }
    if options.level >= 3
        && had_loops
        && !options.minimize_size
        && run_pass(
            context,
            &FORM_BYTE_RESULT_TABLES,
            c"form_byte_result_tables",
        )?
    {
        let sym_len = context.program().symbols.len();
        if let Some(nw) = context.nounwind_mut() {
            vector::resize(nw, sym_len, 0)?;
        }
        if let Some(uw) = context.unwritten_mut() {
            vector::resize(uw, sym_len, 0)?;
        }
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &HOIST_LOOP_INVARIANTS, c"hoist_loop_invariants")?;
        changed = true;
    }
    if options.level >= 3
        && options.vectorize
        && crate::compat::cpp_try!(run_pass(context, &PACK_BLOCK_LANES, c"pack_block_lanes",))
    {
        crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",));
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
        if had_loops {
            crate::compat::cpp_try!(run_pass(
                context,
                &HOIST_LOOP_INVARIANTS,
                c"hoist_loop_invariants"
            ));
        }
        changed = true;
    }

    Ok((had_loops, changed))
}
fn resize_symbol_facts(context: &mut FunctionContext) -> Result<(), StringError> {
    let sym_len = context.program().symbols.len();
    if let Some(nw) = context.nounwind_mut() {
        vector::resize(nw, sym_len, 0)?;
    }
    if let Some(uw) = context.unwritten_mut() {
        vector::resize(uw, sym_len, 0)?;
    }

    Ok(())
}
fn finish_late_slot_cleanup(context: &mut FunctionContext<'_>) -> Result<bool, StringError> {
    let mut changed = false;
    if context.body.slots.len() >= 2
        && run_pass(
            context,
            &super::slot_promotion_cpp::SHARE_NONESCAPING_SLOTS,
            c"share_nonescaping_slots",
        )?
    {
        changed = true;
    }
    // Sharing can expose a second move into the caller's result.
    if !context.body.slots.is_empty()
        && exclusive_result_bytes(context.program(), context.symbol) != 0
    {
        for _ in 0..2 {
            if !run_pass(context, &NAME_RETURNED_SLOT_O3, c"name_returned_slot")? {
                break;
            }
            run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
            run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
            changed = true;
        }
    }
    Ok(changed)
}

fn join_checked_moves(
    context: &mut FunctionContext,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    if options.minimize_size || !super::library_copies_cpp::has_snapshot_slot(&context.body) {
        return Ok(false);
    }
    let changed = run_pass(
        context,
        &super::library_copies_cpp::JOIN_CHECKED_MOVES,
        c"join_checked_moves",
    )?;
    if changed {
        // The address of the slot has no use left.
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
    }
    Ok(changed)
}

fn finish_optimization_passes(
    context: &mut FunctionContext<'_>,
    options: &OptimizerOptions,
    mut changed: bool,
) -> Result<(), StringError> {
    if changed {
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
    }
    changed = (options.has_gnu_sincos
        && crate::compat::cpp_try!(run_pass(context, &COMBINE_SIN_COS, c"combine_sin_cos",)))
        || changed;
    changed = (options.level >= 2
        && !options.minimize_size
        && crate::compat::cpp_try!(run_pass(
            context,
            &GUARD_LIBRARY_MATH_CALLS,
            c"guard_library_math_calls",
        )))
        || changed;
    // i128 values as halves once the inliner has sized its callees whole
    // (a variable shift is a dozen i64 instructions): the halves' slots
    // promoted and a round over what that exposes.
    let expand = if options.level >= 3 && context.program().target == Target::Linux {
        &EXPAND_WIDE_INTEGERS_O3
    } else {
        &EXPAND_WIDE_INTEGERS
    };
    if crate::compat::cpp_try!(run_pass(context, expand, c"expand_wide_integers",)) {
        crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
        crate::compat::cpp_try!(scalar_rounds(context));
        changed = true;
    }
    // Combine tests before forming selects or splitting the shared
    // word loads into separate field loads.
    if options.level >= 3
        && context.body.layout.len() > 1
        && run_pass(context, &JOIN_FIELD_TESTS, c"join_field_tests")?
    {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    if options.level >= 3
        && run_pass(
            context,
            &super::strength_reduction_cpp::LOWER_WIDE_INDEXES,
            c"lower_wide_indexes",
        )?
    {
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        changed = true;
    }
    changed = form_late_selects(context)? || changed;
    if context.selects_fold {
        context.selects_fold = false;
        crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values"));
        crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
    }
    let merge_tests = if options.level >= 3 && !options.minimize_size {
        &MERGE_VALUE_TESTS_O3
    } else {
        &MERGE_VALUE_TESTS
    };
    for _round in 0..kSelectRounds {
        if options.level < 2 || !run_pass(context, merge_tests, c"merge_value_tests")? {
            break;
        }
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &SIMPLIFY_VALUES, c"simplify_values")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    let (had_loops, loops_updated) = finish_loop_optimizations(context, options, changed)?;
    changed = loops_updated;
    changed = crate::compat::cpp_try!(narrow_fields(
        context,
        options.level >= 3 && !options.minimize_size
    )) || changed;
    if options.level >= 3
        && !options.minimize_size
        && crate::compat::cpp_try!(run_pass(
            context,
            &SPLIT_GUARDED_RECORD,
            c"split_guarded_record"
        ))
    {
        crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory"));
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
        changed = true;
    }
    let join_moves = if options.level >= 3 && options.vectorize {
        &JOIN_VECTOR_FIELD_MOVES
    } else {
        &JOIN_FIELD_MOVES
    };
    if options.level >= 2
        && crate::compat::cpp_try!(run_pass(context, join_moves, c"join_field_moves"))
    {
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
        changed = true;
    }
    if options.level >= 3
        && !context.body.slots.is_empty()
        && context.program().target == Target::Linux
        && run_pass(
            context,
            &super::copy_coalescing_cpp::FORWARD_ENTRY_COPY,
            c"forward_entry_copy",
        )?
    {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    let sink = if options.level >= 3 && context.program().target == Target::Linux {
        &super::code_sinking_cpp::SINK_BRANCH_VALUES
    } else {
        &SINK_VALUES
    };
    changed = run_pass(context, sink, c"sink_values")? || changed;
    changed = crate::compat::cpp_try!(run_pass(
        context,
        &SCHEDULE_INTEGER_VALUES,
        c"schedule_integer_values",
    )) || changed;
    changed = crate::compat::cpp_try!(run_pass(context, &PLACE_STEPS, c"place_steps")) || changed;
    if had_loops
        && crate::compat::cpp_try!(run_pass(
            context,
            &WIDEN_ACCUMULATORS,
            c"widen_accumulators"
        ))
    {
        crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code"));
        changed = true;
    }
    let hold_literals = if options.level >= 3 {
        &super::loop_literals_cpp::HOLD_LOOP_LITERALS_O3
    } else {
        &HOLD_LOOP_LITERALS
    };
    changed = crate::compat::cpp_try!(run_pass(context, hold_literals, c"hold_loop_literals",))
        || changed;
    changed = crate::compat::cpp_try!(run_pass(
        context,
        &ISSUE_LONG_LATENCY,
        c"issue_long_latency",
    )) || changed;
    changed = run_pass(context, &SINK_ADDRESSES, c"sink_addresses")? || changed;
    if had_loops
        && options.level >= 3
        && run_pass(
            context,
            &FORWARD_ADJACENT_LOOP_LOADS,
            c"forward_adjacent_loop_loads",
        )?
    {
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    if run_pass(context, &LOAD_VECTOR_LITERALS, c"load_vector_literals")? {
        resize_symbol_facts(context)?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    let join_tests = if options.level >= 3 && !options.minimize_size {
        &JOIN_BRANCH_TESTS_O3
    } else {
        &JOIN_BRANCH_TESTS
    };
    if options.level >= 2 && run_pass(context, join_tests, c"join_branch_tests")? {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
        changed = true;
    }
    if options.level >= 3
        && !options.minimize_size
        && copies_code(context)
        && context.program().target == Target::Linux
        && run_pass(
            context,
            &super::copy_coalescing_cpp::SPLIT_RESULT_STORES,
            c"split_result_stores",
        )?
    {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        changed = true;
    }
    if options.level >= 3
        && !options.minimize_size
        && copies_code(context)
        && context.program().target == Target::Linux
        && run_pass(context, &GUARD_SPARSE_SWITCHES, c"guard_sparse_switches")?
    {
        resize_symbol_facts(context)?;
        changed = true;
    }
    if options.level >= 3
        && run_pass(
            context,
            &super::cfg_cleanup_cpp::MERGE_COLD_TRAPS,
            c"merge_cold_traps",
        )?
    {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        changed = true;
    }
    changed = join_checked_moves(context, options)? || changed;
    if options.level >= 3 && finish_late_slot_cleanup(context)? {
        // Two slots in a row can have become one.
        join_checked_moves(context, options)?;
        changed = true;
    }
    if options.level >= 3 && run_pass(context, &super::cfg_cleanup_cpp::TAIL_MERGE, c"tail_merge")?
    {
        run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
        changed = true;
    }
    if had_loops
        && options.level >= 3
        && run_pass(
            context,
            &super::strength_reduction_cpp::SINK_HEADER_STEPS,
            c"sink_header_steps",
        )?
    {
        changed = true;
    }
    if !changed {
        return Ok(());
    }
    crate::compat::cpp_try!(run_pass(
        context,
        &SPLIT_BRANCH_COMPARES,
        c"split_branch_compares",
    ));
    crate::compat::cpp_try!(context.compact_body());
    Ok(())
}

fn scalar_rounds(context: &mut FunctionContext) -> Result<(), StringError> {
    {
        // A one-block body has no control flow to propagate along or clean.
        if context.body.layout.len() == 1 {
            for _round in 0..kScalarRounds {
                let mut changed = crate::compat::cpp_try!(run_pass(
                    context,
                    &SIMPLIFY_VALUES,
                    c"simplify_values",
                ));
                changed =
                    crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory",))
                        || changed;
                changed = crate::compat::cpp_try!(run_pass(
                    context,
                    &REMOVE_DEAD_CODE,
                    c"remove_dead_code",
                )) || changed;
                if !changed {
                    break;
                }
            }
            // Code after a noreturn call still goes.
            if crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"))
                && context.body.layout.len() == 1
            {
                crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",));
            }
            if context.body.layout.len() == 1 {
                return Ok(());
            }
        }
        crate::compat::cpp_try!(run_pass(
            context,
            &super::null_edges_cpp::PREDICT_CONSTANT_EDGES,
            c"predict_constant_edges"
        ));
        // Each slot split or loop rewrite starts another set of rounds.
        // On large graphs keep a first pass and a follow-up for the
        // opportunities it exposes before moving on to the next stage.
        for round in 0..kScalarRounds {
            if round >= 2 && context.level >= 3 && context.large_scalar_graph() {
                break;
            }
            let mut changed = crate::compat::cpp_try!(run_pass(
                context,
                &PROPAGATE_CONSTANTS,
                c"propagate_constants",
            ));
            changed =
                crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")) || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &SIMPLIFY_VALUES, c"simplify_values",))
                    || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &FORWARD_MEMORY, c"forward_memory",))
                    || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code",))
                    || changed;
            changed = crate::compat::cpp_try!(run_pass(context, &THREAD_JUMPS, c"thread_jumps"))
                || changed;
            changed = crate::compat::cpp_try!(run_pass(
                context,
                &super::null_edges_cpp::DROP_NULL_EDGES,
                c"drop_null_edges"
            )) || changed;
            changed =
                crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")) || changed;
            if !changed {
                break;
            }
        }
        if context.ordered_version != context.version {
            if crate::compat::cpp_try!(super::cfg_cleanup_cpp::restore_definition_order(context,)) {
                context.version = context.version.wrapping_add(1);
            } else {
                context.ordered_version = context.version;
            }
        }
        crate::compat::cpp_try!(verify(context, c"restore_definition_order"));
        Ok(())
    }
}

fn finish_constant_probes(
    program: &mut Program,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
) -> Result<bool, StringError> {
    let mut changed = false;
    // Copy order entries and instruction links so that no table entry or
    // instruction borrow spans literal insertion, a pass or compaction.
    for index in 0..program.order.len() {
        let symbol = program.order[index];
        let record = program.symbols[symbol as usize];
        if record.kind != SymbolKind::FunctionDefinition {
            continue;
        }
        let Some(body) = program.functions[record.detail as usize].body.get_mut() else {
            continue;
        };
        let mut found = false;
        for block_index in 0..body.layout.len() {
            let block = body.layout[block_index];
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                if inst.op == Opcode::Unary && inst.sub == UnaryOp::IsConstant.0 {
                    inst.op = Opcode::Const;
                    inst.sub = 0;
                    let bits = Literal {
                        low: u64::from(inst.ops[0].is(ValueKind::Integer)),
                        high: 0,
                    };
                    let value = literal_value(body, ValueKind::Integer, TypeKind::Void, bits)?;
                    body.instructions[i as usize].ops[0] = value;
                    found = true;
                }
                i = body.instructions[i as usize].next;
            }
        }
        if !found {
            continue;
        }
        {
            let mut owned_context = DetachedContext::new(program, symbol, stats, options.level);
            with_context_pool(|pool| -> Result<(), StringError> {
                let pooled = PooledContext::new(&mut owned_context, pool);
                let context = &mut *pooled.context;
                enable_verify(context, options);
                if context.body.code_labels.is_empty() {
                    scalar_rounds(context)?;
                } else {
                    run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
                }
                context.compact_body()?;
                Ok(())
            })?;
        }
        changed = true;
    }
    Ok(changed)
}

static NAME_RETURNED_SLOT: PassFunction = PassFunction {
    run: super::copy_coalescing_cpp::name_returned_slot,
};
static NAME_RETURNED_SLOT_O3: PassFunction = PassFunction {
    run: super::copy_coalescing_cpp::name_returned_slot_o3,
};

pub fn parse_inline_limit(
    text: &ByteString,
    limits: &mut InlineLimits,
) -> Result<bool, StringError> {
    let Some(equals) = text.as_bytes().iter().position(|&c| c == b'=') else {
        return Ok(false);
    };
    if equals + 1 >= text.len() {
        return Ok(false);
    }
    let name = crate::compat::cpp_try!(ByteString::from_bytes(&text.as_bytes()[..equals]));
    let value = crate::compat::cpp_try!(ByteString::from_bytes(&text.as_bytes()[equals + 1..]));
    for &c in value.as_bytes() {
        if !c.is_ascii_digit() {
            return Ok(false);
        }
    }
    let parsed = crate::number_conversion::unsigned_long(&value);
    if parsed == 0 || parsed > 0xffffffff {
        return Ok(false);
    }
    let n = parsed as u32;
    if name.as_bytes() == b"caller-budget" {
        limits.caller_budget = n;
    } else if name.as_bytes() == b"once-cap" {
        limits.once_cap = n;
    } else if name.as_bytes() == b"once-caller-budget" {
        limits.once_caller_budget = n;
    } else if name.as_bytes() == b"hint-late-cap" {
        limits.hint_late_cap = n;
    } else {
        return Ok(false);
    }
    Ok(true)
}

// std::function stores this reference-capturing lambda on the heap.
// Rust closures are stack values, so retain its original fallible owner,
// with the identities it captures, and its lifetime explicitly. The callbacks
// borrow the same owners directly (or take them from the wave's arguments).
#[repr(C)]
struct SimplifyCaptures([usize; 8]);

fn finish_exception_effects(
    program: &mut Program,
    stats: &mut OptimizerStats,
    options: &OptimizerOptions,
) -> Result<(), StringError> {
    let mut graph = CallGraph::default();
    build_call_graph(program, &mut graph, false)?;
    let mut nounwind = Vec::new();
    vector::assign(&mut nounwind, program.symbols.len(), 0u8)?;
    for &f in &graph.bottom_up {
        let id = graph.functions[f as usize];
        let symbol = &program.symbols[id as usize];
        if symbol.metadata.facts.binding == SBM_WEAK
            || !program.functions[symbol.detail as usize]
                .body
                .get()
                .expect("finish_exception_effects: a graph definition's body")
                .code_labels
                .is_empty()
        {
            continue;
        }
        {
            let mut owned_context = DetachedContext::new(program, id, stats, options.level);
            with_context_pool(|pool| -> Result<(), StringError> {
                let pooled = PooledContext::new(&mut owned_context, pool);
                let context = &mut *pooled.context;
                context.set_nounwind(Some(&mut nounwind));
                enable_verify(context, options);
                if run_pass(context, &STRIP_DEAD_REGIONS, c"strip_dead_regions")? {
                    run_pass(context, &CLEANUP_CFG, c"cleanup_cfg")?;
                    run_pass(context, &REMOVE_DEAD_CODE, c"remove_dead_code")?;
                    context.compact_body()?;
                }
                let proven = proves_nounwind(context, true);
                if let Some(nw) = context.nounwind_mut() {
                    nw[id as usize] = u8::from(proven);
                }
                Ok(())
            })?;
        }
    }
    record_nounwind_calls(program, &graph.functions, &nounwind)?;
    Ok(())
}

fn inline_program(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    budgets: &mut super::inliner_h::InlineBudgets,
    (original, unrolled): (&mut Vec<u32>, &mut Vec<u32>),
    facts: InlineFacts<'_>,
) -> Result<(), StringError> {
    let level = options.level;
    let InlineFacts {
        nounwind,
        unwritten,
        sealed,
        return_table_names,
        threads,
    } = facts;
    if level >= 3 {
        crate::compat::cpp_try!(super::interprocedural_cpp::propagate_cold_functions(
            program
        ));
        // Collapse duplicate early-exit drop ladders (e.g. repeated `?` /
        // destructor chains) before the first inline wave expands leaf
        // destructors (`Vec::drop` / `free`) into every exit path.
        for index in 0..program.order.len() {
            let symbol = program.order[index];
            let record = program.symbols[symbol as usize];
            if record.kind != SymbolKind::FunctionDefinition {
                continue;
            }
            let eligible = program.functions[record.detail as usize]
                .body
                .get()
                .is_some_and(|b| b.layout.len() >= 4 && b.code_labels.is_empty());
            if !eligible {
                continue;
            }
            let mut owned_context = DetachedContext::new(program, symbol, stats, level);
            with_context_pool(|pool| -> Result<(), StringError> {
                let pooled = PooledContext::new(&mut owned_context, pool);
                let context = &mut *pooled.context;
                enable_verify(context, options);
                let (merged, created_slot) =
                    crate::compat::cpp_try!(super::cfg_cleanup_cpp::tail_merge_pre_inline(context));
                if merged {
                    crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
                }
                if created_slot {
                    crate::compat::cpp_try!(run_pass(context, &PROMOTE_SLOTS, c"promote_slots"));
                    crate::compat::cpp_try!(run_pass(
                        context,
                        &REMOVE_DEAD_CODE,
                        c"remove_dead_code"
                    ));
                }
                Ok(())
            })?;
        }
    }
    simplify_inline_wave(
        program,
        options,
        stats,
        super::inliner_h::InlineWave::Ordinary,
        budgets,
        (original, unrolled),
        InlineFacts {
            nounwind,
            unwritten,
            sealed,
            return_table_names,
            threads,
        },
    )?;
    prune_unreachable(program, stats, false, true)?;
    if level >= 2 && !options.minimize_size {
        crate::compat::cpp_try!(super::virtual_calls_cpp::speculate_virtual_calls(
            program, stats
        ));
    }
    if level >= 2
        && !options.minimize_size
        && crate::compat::cpp_try!(super::interprocedural_cpp::copy_for_callees(program, stats))
    {
        crate::compat::cpp_try!(vector::resize(original, program.symbols.len(), 0u32,));
        crate::compat::cpp_try!(vector::resize(nounwind, program.symbols.len(), 0u8,));
    }
    simplify_inline_wave(
        program,
        options,
        stats,
        super::inliner_h::InlineWave::Once,
        budgets,
        (original, unrolled),
        InlineFacts {
            nounwind,
            unwritten,
            sealed,
            return_table_names,
            threads,
        },
    )?;
    prune_unreachable(program, stats, false, true)?;
    if level >= 3 && !options.minimize_size && program.target == Target::Linux {
        super::interprocedural_h::share_query_misses(
            program,
            |p, s, body| compact_body(p.debug.get_mut(), s, body),
            |p, s| {
                simplify_function(
                    p,
                    s,
                    stats,
                    options,
                    (nounwind, unwritten, sealed),
                    return_table_names,
                    unrolled,
                )
            },
        )?;
    }
    simplify_inline_wave(
        program,
        options,
        stats,
        super::inliner_h::InlineWave::Late,
        budgets,
        (original, unrolled),
        InlineFacts {
            nounwind,
            unwritten,
            sealed,
            return_table_names,
            threads,
        },
    )?;
    if level >= 3 && !options.minimize_size && !super::target_model_h::is_wasm(program.target) {
        // Every size and profitability decision is made. A private
        // function that still has one call can move into it: the
        // merged caller is not copied again and the original goes
        // away, whatever the two sizes are.
        prune_unreachable(program, stats, false, true)?;
        budgets.absorb_single = true;
        simplify_inline_wave(
            program,
            options,
            stats,
            super::inliner_h::InlineWave::Once,
            budgets,
            (original, unrolled),
            InlineFacts {
                nounwind,
                unwritten,
                sealed,
                return_table_names,
                threads,
            },
        )?;
    }

    Ok(())
}
pub fn optimize_program(
    program: &mut Program,
    options: &OptimizerOptions,
    stats_out: Option<&mut OptimizerStats>,
) -> Result<(), StringError> {
    mark_object_roots(program);
    let mut local = OptimizerStats::default();
    // The statistics count one thread's work, and a verified pass finds the
    // whole program.
    let threads = if stats_out.is_some() || options.verify_passes {
        Threads::ONE
    } else {
        options.threads
    };
    let stats = stats_out.unwrap_or(&mut local);
    let start = crate::compat::host_metrics::steady_now();
    count_program(program, &mut stats.instructions_in, &mut stats.blocks_in);
    if options.level > 0 {
        let (mut original, input_size) = prepare_program_optimization(program, options, stats)?;
        let level = options.level;
        let mut nounwind = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut nounwind, program.symbols.len(), 0u8));
        let mut unwritten = Vec::new();
        let mut moved = Vec::new();
        let mut sealed = Vec::new();
        // (The block keeps the source's destruction order of the locals below.)
        {
            crate::compat::cpp_try!(super::static_init_cpp::initialize_statically(
                program,
                &mut unwritten,
                None
            ));
            crate::compat::cpp_try!(super::function_ir_cpp::find_sealed_globals(
                program,
                &mut sealed
            ));
            let mut return_table_names = 0u32;
            let mut unrolled = Vec::<u32>::new();
            let _simplify = crate::compat::cpp_try!(Owned::try_new_with(|| {
                Ok::<_, BadAlloc>(SimplifyCaptures([0; 8]))
            }));
            let mut budgets = initial_inline_budgets(input_size);
            inline_program(
                program,
                options,
                stats,
                &mut budgets,
                (&mut original, &mut unrolled),
                InlineFacts {
                    nounwind: &mut nounwind,
                    unwritten: &mut unwritten,
                    sealed: &sealed,
                    return_table_names: &mut return_table_names,
                    threads,
                },
            )?;
            // The callbacks carry BadAlloc. Another error is kept beside it.
            let mut callback_error = None;
            if level >= 2 {
                let elide = |p: &mut Program,
                             st: &mut OptimizerStats,
                             s: SymbolId|
                 -> Result<(), BadAlloc> {
                    simplify_function(
                        p,
                        s,
                        st,
                        options,
                        (&mut nounwind, &mut unwritten, &sealed),
                        &mut return_table_names,
                        &mut unrolled,
                    )
                    .map_err(|e| {
                        callback_error = Some(e);
                        BadAlloc
                    })
                };
                let changed = super::private_allocations_cpp::elide_private_allocations(
                    program, stats, elide,
                );
                let changed = match changed {
                    Ok(v) => v,
                    Err(e) => return Err(callback_error.unwrap_or(e)),
                };
                if changed {
                    vector::resize(&mut original, program.symbols.len(), 0u32)?;
                    vector::resize(&mut nounwind, program.symbols.len(), 0u8)?;
                    prune_unreachable(program, stats, false, true)?;
                }
            }
            if level >= 2 {
                super::interprocedural_cpp::forward_calls(program, stats)?;
            }
            prune_unreachable(program, stats, false, true)?;
            if level >= 3 && !options.minimize_size && program.target == Target::Linux {
                super::interprocedural_h::scalarize_private_snapshots(
                    program,
                    |p, s, caller_only| {
                        if caller_only
                            && p.functions[p.symbols[s as usize].detail as usize]
                                .body
                                .get()
                                .expect("snapshot caller has a body")
                                .code_labels
                                .is_empty()
                        {
                            return simplify_snapshot_caller(p, s, stats, options);
                        }
                        simplify_function(
                            p,
                            s,
                            stats,
                            options,
                            (&mut nounwind, &mut unwritten, &sealed),
                            &mut return_table_names,
                            &mut unrolled,
                        )
                    },
                )?;
            }
            if level >= 2 {
                let specialize = |p: &mut Program,
                                  st: &mut OptimizerStats,
                                  s: SymbolId|
                 -> Result<(), BadAlloc> {
                    simplify_function(
                        p,
                        s,
                        st,
                        options,
                        (&mut nounwind, &mut unwritten, &sealed),
                        &mut return_table_names,
                        &mut unrolled,
                    )
                    .map_err(|e| {
                        callback_error = Some(e);
                        BadAlloc
                    })
                };
                let result = super::interprocedural_cpp::specialize_arguments(
                    level >= 3 && !options.minimize_size,
                    program,
                    stats,
                    specialize,
                );
                let changed = match result {
                    Ok(v) => v,
                    Err(e) => return Err(callback_error.unwrap_or_else(|| e.into())),
                };
                if changed {
                    prune_unreachable(program, stats, false, true)?;
                }
            }
            if level >= 3 {
                crate::compat::cpp_try!(super::interprocedural_cpp::propagate_cold_functions(
                    program
                ));
            }
            if level >= 2 {
                crate::compat::cpp_try!(super::interprocedural_cpp::infer_function_memory_with(
                    program,
                    level >= 3,
                ));
            }
            let moved_late = level >= 2
                && crate::compat::cpp_try!(super::static_init_cpp::initialize_statically(
                    program,
                    &mut unwritten,
                    Some(&mut moved),
                ));
            if level >= 2 {
                crate::compat::cpp_try!(super::function_ir_cpp::find_sealed_globals(
                    program,
                    &mut sealed
                ));
            }
            if level >= 2 {
                let finisher = Finisher {
                    program,
                    stats,
                    nounwind: &mut nounwind,
                    unwritten: &mut unwritten,
                    return_table_names: &mut return_table_names,
                    bit_tables: BitTablePool::default(),
                };
                let findings = Findings {
                    options,
                    sealed: &sealed,
                    moved: moved_late.then_some(&moved),
                };
                finish_functions(finisher, &findings, threads)?;
            }
            if options.minimize_size && super::target_model_h::is_wasm(program.target) {
                finish_exception_effects(program, stats, options)?;
            }
        }
    }
    finish_program_optimization(program, options, stats, start)
}

fn initial_inline_budgets(input_size: u64) -> super::inliner_h::InlineBudgets {
    let mut budgets = super::inliner_h::InlineBudgets::default();
    budgets.force_unit = input_size.max(10240);
    budgets.growth_unit = 2u64.wrapping_mul(budgets.force_unit);
    budgets.once_unit = 2u64.wrapping_mul(budgets.force_unit);
    budgets.nest_unit = 2u64.wrapping_mul(budgets.force_unit);

    budgets
}

fn mark_object_roots(program: &mut Program) {
    for binding in &program.function_bindings {
        if !binding.imported && (binding.symbol as usize) < program.symbols.len() {
            program.symbols[binding.symbol as usize]
                .metadata
                .facts
                .flags |= SF_OBJECT_ROOT.0;
        }
    }
}

struct InlineFacts<'a> {
    nounwind: &'a mut Vec<u8>,
    unwritten: &'a mut Vec<u8>,
    sealed: &'a Vec<u8>,
    return_table_names: &'a mut u32,
    threads: Threads,
}
fn simplify_inline_wave(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    stage: super::inliner_h::InlineWave,
    budgets: &mut super::inliner_h::InlineBudgets,
    (original, unrolled): (&[u32], &mut Vec<u32>),
    facts: InlineFacts<'_>,
) -> Result<(), StringError> {
    let sealed = facts.sealed;
    // A thread's own copies: what a function would add to them waits for
    // its turn.
    let unwritten = if facts.threads == Threads::ONE {
        Vec::new()
    } else {
        facts.unwritten.clone()
    };
    let simplify = || -> Box<super::inliner_h::Simplify<'_>> {
        let mut unwritten = unwritten.clone();
        Box::new(move |p, st, ur, nw, s| {
            let facts = (nw, &mut unwritten, sealed);
            simplify_function(p, s, st, options, facts, &mut 0, ur).map_err(|_| BadAlloc)
        })
    };
    let team = super::inliner_h::Team {
        threads: facts.threads,
        simplify: &simplify,
    };
    // An error's message, which can go from thread to thread.
    let mut message = None;
    let mut wave = |p: &mut Program,
                    st: &mut OptimizerStats,
                    ur: &mut Vec<u32>,
                    nw: &mut Vec<u8>,
                    s: SymbolId|
     -> Result<(), BadAlloc> {
        simplify_function(
            p,
            s,
            st,
            options,
            (nw, facts.unwritten, sealed),
            facts.return_table_names,
            ur,
        )
        .map_err(|e| {
            if let StringError::Length(e) = e {
                message = Some(e.what().to_bytes().to_vec());
            }
            BadAlloc
        })
    };
    let result = super::inliner_cpp::run_inline_wave(
        program,
        options,
        stats,
        stage,
        budgets,
        (original, unrolled),
        (facts.nounwind, &mut wave),
        Some(&team),
    );
    match (result, message) {
        (Ok(()), _) => Ok(()),
        (Err(_), Some(message)) => Err(StringError::Length(crate::compat::RuntimeError::new(
            &message,
        )?)),
        (Err(e), None) => Err(e.into()),
    }
}

fn prepare_program_optimization(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
) -> Result<(Vec<u32>, u64), StringError> {
    super::object_aliases_cpp::canonicalize_object_aliases(program)?;
    for function in program.functions.iter_mut() {
        if let Some(body) = function.body.get_mut() {
            word_offsets::sign_offsets(body)?;
        }
    }
    if options.merge_functions {
        super::function_merging::merge_identical_functions(program, stats)?;
        if options.verify_passes {
            verify_program_pass(
                program,
                c"merge-functions",
                None,
                options.verify_dump.as_bytes(),
            )?;
        }
    }
    // Reuse the per-function census for the post-merge inline budget.
    let mut input_size = 0u64;
    program.read_only_functions.clear();
    program.function_writes.clear();
    program.unkept_parameters.clear();
    crate::compat::cpp_try!(find_allocation_functions(program));
    let mut original = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut original, program.symbols.len(), 0u32,));
    let mut s = 0u32;
    while (s as usize) < program.symbols.len() {
        let symbol = &program.symbols[s as usize];
        if symbol.kind == SymbolKind::FunctionDefinition
            && let Some(body) = program.functions[symbol.detail as usize].body.get()
        {
            let size = instruction_count(body);
            input_size = input_size.wrapping_add(size);
            original[s as usize] = size as u32;
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.functions = stats.functions.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.functions.pre_increment();
            }
        }
        s = s.wrapping_add(1);
    }
    crate::compat::cpp_try!(
        super::aggregate_boundaries_cpp::scalarize_aggregate_boundaries(program)
    );
    crate::compat::cpp_try!(materialize_storage_arguments_program(program));

    Ok((original, input_size))
}

fn finish_program_optimization(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    start: i64,
) -> Result<(), StringError> {
    if options.level == 1 {
        // Copy each order entry: no table borrow spans a pass demand. The
        // context pool's guard restores scratch on every success/error exit.
        for index in 0..program.order.len() {
            let symbol = program.order[index];
            let record = program.symbols[symbol as usize];
            if record.kind != SymbolKind::FunctionDefinition {
                continue;
            }
            let Some(body) = program.functions[record.detail as usize].body.get() else {
                continue;
            };
            if !body.code_labels.is_empty() {
                continue;
            }
            {
                let mut owned_context = DetachedContext::new(program, symbol, stats, options.level);
                with_context_pool(|pool| -> Result<(), StringError> {
                    let pooled = PooledContext::new(&mut owned_context, pool);
                    let context = &mut *pooled.context;
                    enable_verify(context, options);
                    let mut changed = false;
                    for _round in 0..kSelectRounds {
                        if !crate::compat::cpp_try!(run_pass(
                            context,
                            &FORM_SELECTS,
                            c"form_selects"
                        )) {
                            break;
                        }
                        crate::compat::cpp_try!(run_pass(context, &CLEANUP_CFG, c"cleanup_cfg"));
                        changed = true;
                    }
                    if changed {
                        crate::compat::cpp_try!(scalar_rounds(context));
                    }
                    changed = (crate::compat::cpp_try!(has_loop(context))
                        && crate::compat::cpp_try!(run_pass(
                            context,
                            &SINK_COUNTER_STEPS,
                            c"sink_counter_steps"
                        )))
                        || changed;
                    changed = crate::compat::cpp_try!(narrow_fields(context, false)) || changed;
                    // Level one finishes here. Only higher levels reach finish_function.
                    changed = join_checked_moves(context, options)? || changed;
                    if changed {
                        crate::compat::cpp_try!(context.compact_body());
                    }
                    Ok(())
                })?;
            }
        }
    }
    let probes_resolved = program.deferred_constant_probes
        && options.level >= 1
        && finish_constant_probes(program, stats, options)?;
    let c_reachability = options.prune_private_c_data
        && options.level >= 1
        && program.target == super::target_model_h::Target::AArch64Linux;
    let globals_pruned = !c_reachability
        && options.prune_private_c_data
        && options.level >= 1
        && prune_private_constant_data(program)?;
    if probes_resolved || globals_pruned || c_reachability {
        prune_unreachable(program, stats, c_reachability, true)?;
    }
    // The first fold compared the functions as they were written. Copies of
    // one generic function for types of one layout differ there in the
    // callees they name, and are the same code once those are inlined and
    // the bodies simplified: fold what optimization left identical.
    if options.merge_functions && options.level >= 2 {
        super::function_merging::merge_identical_functions(program, stats)?;
        if options.verify_passes {
            verify_program_pass(
                program,
                c"merge-optimized-functions",
                None,
                options.verify_dump.as_bytes(),
            )?;
        }
    }
    count_program(program, &mut stats.instructions_out, &mut stats.blocks_out);
    let elapsed =
        crate::compat::host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0;
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.optimize_ms = elapsed;
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.optimize_ms.assign(elapsed);
    }
    Ok(())
}

pub fn describe_stats(s: &OptimizerStats) -> Result<ByteString, StringError> {
    let out = crate::compat::stream::DiagnosticStream::new();
    #[cfg(not(feature = "telemetry-off"))]
    let mut out = out;
    #[cfg(not(feature = "telemetry-off"))]
    {
        out.insert(b"pa33_opt_stats functions=");
        out.insert_size(s.functions as usize);
        out.insert(b" instructions_in=");
        out.insert_size(s.instructions_in as usize);
        out.insert(b" instructions_out=");
        out.insert_size(s.instructions_out as usize);
        out.insert(b" blocks_in=");
        out.insert_size(s.blocks_in as usize);
        out.insert(b" blocks_out=");
        out.insert_size(s.blocks_out as usize);
        out.insert(b" folded=");
        out.insert_size(s.folded as usize);
        out.insert(b" propagated=");
        out.insert_size(s.propagated as usize);
        out.insert(b" reused=");
        out.insert_size(s.reused as usize);
        out.insert(b" dead=");
        out.insert_size(s.dead as usize);
        out.insert(b" branches_folded=");
        out.insert_size(s.branches_folded as usize);
        out.insert(b" blocks_removed=");
        out.insert_size(s.blocks_removed as usize);
        out.insert(b" blocks_merged=");
        out.insert_size(s.blocks_merged as usize);
        out.insert(b" slots_promoted=");
        out.insert_size(s.slots_promoted as usize);
        out.insert(b" phis_inserted=");
        out.insert_size(s.phis_inserted as usize);
        out.insert(b" calls_inlined=");
        out.insert_size(s.calls_inlined as usize);
        out.insert(b" calls_forwarded=");
        out.insert_size(s.calls_forwarded as usize);
        out.insert(b" inlined_instructions=");
        out.insert_size(s.inlined_instructions as usize);
        out.insert(b" functions_pruned=");
        out.insert_size(s.functions_pruned as usize);
        out.insert(b" functions_merged=");
        out.insert_size(s.functions_merged as usize);
        out.insert(b" instructions_merged=");
        out.insert_size(s.instructions_merged as usize);
        out.insert(b" duplicates_observed=");
        out.insert_size(s.duplicates_observed as usize);
        out.insert(b" duplicates_retained_binding=");
        out.insert_size(s.duplicates_retained_binding as usize);
        out.insert(b" loads_reused=");
        out.insert_size(s.loads_reused as usize);
        out.insert(b" stores_removed=");
        out.insert_size(s.stores_removed as usize);
        out.insert(b" loops_removed=");
        out.insert_size(s.loops_removed as usize);
        out.insert(b" loops_unrolled=");
        out.insert_size(s.loops_unrolled as usize);
        out.insert(b" bit_recurrences_folded=");
        out.insert_size(s.bit_recurrences_folded as usize);
        out.insert(b" bit_table_bytes=");
        out.insert_size(s.bit_table_bytes as usize);
        out.insert(b" invariants_hoisted=");
        out.insert_size(s.invariants_hoisted as usize);
        out.insert(b" stores_sunk=");
        out.insert_size(s.stores_sunk as usize);
        out.insert(b" loops_vectorized=");
        out.insert_size(s.loops_vectorized as usize);
        out.insert(b" loops_interchanged=");
        out.insert_size(s.loops_interchanged as usize);
        out.insert(b" loops_unswitched=");
        out.insert_size(s.loops_unswitched as usize);
        out.insert(b" counters_shifted=");
        out.insert_size(s.counters_shifted as usize);
        out.insert(b" counters_widened=");
        out.insert_size(s.counters_widened as usize);
        out.insert(b" multiplies_reduced=");
        out.insert_size(s.multiplies_reduced as usize);
        out.insert(b" tail_calls_removed=");
        out.insert_size(s.tail_calls_removed as usize);
        out.insert(b" math_calls_shared=");
        out.insert_size(s.math_calls_shared as usize);
        out.insert(b" specialized=");
        out.insert_size(s.specialized as usize);
        out.insert(b" calls_speculated=");
        out.insert_size(s.calls_speculated as usize);
        out.insert(b" optimize_ms=");
        let mut buffer = [0u8; 64];
        out.insert(crate::compat::host_metrics::default_float(
            s.optimize_ms,
            &mut buffer,
        ));
    }
    #[cfg(feature = "telemetry-off")]
    let _ = s;
    out.str()
}
