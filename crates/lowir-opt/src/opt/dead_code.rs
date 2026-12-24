use super::function_ir_h::*;
use super::lowir_instruction_h::*;
use super::lowir_model_h::{CFXM_READNONE, CFXM_READONLY, CRM_NORETURN, CUM_NO};
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{
    BadAlloc,
    indexed::{IndexSpace, OptIdx},
    static_destructors, vector,
};
use std::cell::RefCell;
use std::mem::{self, ManuallyDrop};

fn removable(program: &Program, inst: &Instruction) -> bool {
    if inst.result == kNoId {
        return false;
    }
    if is_pure(inst) {
        return true;
    }
    match inst.op {
        Opcode::Load => inst.flags & IF_VOLATILE.0 == 0,
        Opcode::StackAlloc => true,
        Opcode::Call => {
            let boundary = program.call_signature(inst);
            boundary.is_some_and(|boundary| {
                (boundary.boundary.effects == CFXM_READNONE
                    || boundary.boundary.effects == CFXM_READONLY)
                    && boundary.boundary.unwind == CUM_NO
                    && boundary.boundary.returns != CRM_NORETURN
            })
        }
        _ => false,
    }
}

// Whether memory forwarding would have seen the dead instruction. It reads
// loads and calls, where a pointer goes other than into a step to a field, and
// how often the result of a load is used, which `loaded` tells.
fn seen_by_memory_passes(
    body: &FunctionBody,
    inst: &Instruction,
    loaded: impl Fn(InstId) -> bool,
) -> bool {
    let pointers = match inst.op {
        Opcode::Addr => true,
        Opcode::Copy => inst.r#type.is_pointer(),
        Opcode::Index => inst.ops[1].is(ValueKind::Integer),
        _ if !is_pure(inst) => return true,
        _ => false,
    };
    let mut seen = false;
    let Ok(()) = for_each_operand_const(body, inst, |v| {
        seen |= match v.kind {
            ValueKind::Temp => {
                let temp = &body.temps[v.index as usize];
                (temp.r#type.is_pointer() && !pointers)
                    || (temp.def != kNoId && v.index >= body.parameter_count && loaded(temp.def))
            }
            ValueKind::Slot | ValueKind::Symbol => !pointers,
            _ => false,
        };
        Ok::<(), std::convert::Infallible>(())
    });
    seen
}

// Two independent function-local C++ static owners stored in a single
// non-dropping thread-local cell to avoid atomic mutex barriers and TLS
// destructor allocations while preserving exact __cxa_atexit teardown order.
struct DeadCodeScratch {
    initialized: u8,
    live: Vec<u8>,
    work: Vec<InstId>,
}

thread_local! {
    static SCRATCH: RefCell<ManuallyDrop<DeadCodeScratch>> = const {
        RefCell::new(ManuallyDrop::new(DeadCodeScratch {
            initialized: 0,
            live: Vec::new(),
            work: Vec::new(),
        }))
    };
}

// Called at host teardown after all compiler users have ended.
extern "C" fn drop_scratch(tag: *mut std::ffi::c_void) {
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        match tag as usize {
            0 => drop(mem::take(&mut s.live)),
            1 => drop(mem::take(&mut s.work)),
            _ => unreachable!(),
        }
    });
}

#[cold]
#[inline(never)]
fn init_scratch_cold(scratch: &mut DeadCodeScratch) {
    if scratch.initialized & 1 == 0 {
        scratch.initialized |= 1;
        static_destructors::register(drop_scratch, 0);
    }
    if scratch.initialized & 2 == 0 {
        scratch.initialized |= 2;
        // Work is registered second so it is destroyed before live.
        static_destructors::register(drop_scratch, 1);
    }
}

pub static REMOVE_DEAD_CODE: PassFunction = PassFunction {
    run: remove_dead_code,
};

pub fn remove_dead_code(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    SCRATCH.with(|cell| {
        let mut guard = cell.borrow_mut();
        let scratch = &mut **guard;
        if scratch.initialized != 3 {
            init_scratch_cold(scratch);
        }
        let DeadCodeScratch { live, work, .. } = scratch;
        // The marking reads the program and the body only; the sweep below
        // edits the body after both shared borrows have ended.
        let program = context.program();
        let body = &*context.body;
        crate::compat::cpp_try!(vector::assign(live, body.instructions.len(), 0));
        work.clear();
        let mut unknown = 0u32;
        let count = body.instructions.len();
        crate::compat::cpp_try!(IndexSpace::with3(
            body.blocks.len(),
            count,
            body.temps.len(),
            |blks, insts, tmps| -> Result<(), BadAlloc> {
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let temps = tmps.slice(&body.temps);
                let mut marks = insts.slice_mut(&mut live[..count]);
                let mut work_b = insts.bounded_vec(work);
                for &b_raw in &body.layout {
                    let b = blks.expect(b_raw);
                    let mut i = blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &instructions[id];
                        if !removable(program, inst) {
                            marks[id] = 1;
                            crate::compat::cpp_try!(work_b.push(id));
                        } else {
                            marks[id] = 2;
                            unknown = unknown.wrapping_add(1);
                        }
                        i = inst.next;
                    }
                }
                let parameter_count = body.parameter_count;
                while unknown != 0 {
                    let Some(id) = work_b.pop() else {
                        break;
                    };
                    let inst = &instructions[id];
                    let tried = for_each_operand_const(
                        body,
                        inst,
                        #[inline(always)]
                        |v| {
                            if !v.is(ValueKind::Temp) || v.index < parameter_count {
                                return Ok(());
                            }
                            let def = temps[tmps.expect(v.index)].def;
                            if let Some(def_id) = insts.next_link(def) {
                                let mark = &mut marks[def_id];
                                if *mark != 1 {
                                    unknown = unknown.wrapping_sub(u32::from(*mark == 2));
                                    *mark = 1;
                                    crate::compat::cpp_try!(work_b.push(def_id));
                                }
                            }
                            Ok(())
                        },
                    );
                    crate::compat::cpp_try!(tried);
                }
                Ok(())
            },
        ));
        if unknown == 0 {
            return Ok(false);
        }
        context.dead_values_only = {
            let body = &*context.body;
            let loaded = |id: InstId| {
                live[id as usize] == 1 && body.instructions[id as usize].op == Opcode::Load
            };
            live.iter()
                .zip(&body.instructions)
                .all(|(&mark, inst)| mark != 2 || !seen_by_memory_passes(body, inst, loaded))
        };
        let body = &mut *context.body;
        let mapped = context.block_of_version == context.version
            && context.block_of_size == body.instructions.len();
        let mut changed = false;
        IndexSpace::with2(body.blocks.len(), count, |blks, insts| {
            let marks = insts.slice(&live[..count]);
            let mut block_of = if mapped {
                Some(insts.slice_mut(&mut context.block_of[..count]))
            } else {
                None
            };
            let layout_d = blks.validate_slice(&body.layout);
            let mut blocks_d = blks.slice_mut(&mut body.blocks);
            let mut insts_d = insts.slice_mut(&mut body.instructions);
            for &b in layout_d {
                let mut prev = OptIdx::NONE;
                let mut i = blocks_d[b].first;
                while let Some(id) = insts.next_link(i) {
                    let mark = marks[id];
                    let next = insts_d[id].next;
                    if mark != 1 {
                        unlink_after_dense(&mut blocks_d, &mut insts_d, b, prev, id);
                        if let Some(ref mut block_of) = block_of {
                            block_of[id] = kNoId;
                        }
                        #[cfg(not(feature = "telemetry-off"))]
                        {
                            context.stats.dead = context.stats.dead.wrapping_add(1);
                        }
                        #[cfg(feature = "telemetry-off")]
                        {
                            context.stats.dead.pre_increment();
                        }
                        changed = true;
                    } else {
                        prev = id.opt();
                    }
                    i = next;
                }
            }
        });
        Ok(changed)
    })
}
