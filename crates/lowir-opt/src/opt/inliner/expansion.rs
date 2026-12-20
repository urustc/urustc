use super::call_graph_h::*;
use super::function_ir_h::*;
use super::inliner_h::{InlineBudgets, InlineWave};
use super::interprocedural_cpp::infer_optimized_readonly;
use super::ir_symbol_model_h::*;
use super::loops_cpp::find_loops;
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind, TempKind};
use super::lowir_model_h::{VectorOp, VectorShape};
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_h::{OptimizerOptions, OptimizerStats};
use super::scalar_fold_h::{fold_compare, fold_join_compare, integer_constant, literal_constant};
use super::target_cost_h::{switch_runs, wasm_inline_instruction_cost};
use super::target_model_h::{is_aarch64, is_wasm};
use crate::compat::indexed::{BoundCsr, DenseSlice, DenseSliceMut, IndexSpace, OptIdx, ValidIdx};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, vector};
use std::cell::RefCell;
use std::mem::{self, ManuallyDrop};

// Ordinary wave: the per-caller growth budget and the trivial leaf every
// budget admits (a callee's own charge is priced in admit).
const kCallerBudget: u32 = 1536;
// What a callee may add to a caller whose budget is spent, from O2 (pa33's O1
// fixtures pin the O1 budgets), and the largest such caller: a larger one
// costs more to compile with each instruction it gains.
const kSpentBudgetCharge: u32 = 8;
const kSpentBudgetCaller: u32 = 2048;
// Additional call-containing copies in an already large caller, outside
// its loops. Small helpers retain ordinary admission: losing a setter or
// accessor there can cost every activation of a hot wrapper. At O3 a caller
// takes four times that: the straight-line code of a large function that is
// entered again and again (a recursive walk, a dispatcher over a match) runs
// as often as a loop body, and nothing here tells the two apart.
const kOutsideLoopBudget: u32 = 40;
const kOutsideLoopO3Scale: u32 = 4;
// Loop sites get a fourfold allowance for small full callees and
// bounded partial copies.
const kLoopSiteScale: u32 = 4;
const kTrivialLeaf: u32 = 4;
// A leaf this small goes inline at a cold site too when the call passes the
// address of a caller's slot (InlineWaveRunner::pins_slot).
const kSlotLeaf: u32 = 8;
// Single-call (definition-removing) inlining; from O2 a callee twice that
// size and its caller twice the budget (a lambda's instantiation of a
// large dispatcher called once: pa33's O1 fixtures pin the O1 caps).
const kOnceCap: u32 = 512;
const kOnceCallerBudget: u32 = 1024;
const kOnceO2Scale: u32 = 2;
// At O1, the cap of a weak callee: its other units keep their copies.
const kWeakOnceO1Cap: u32 = 128;
// The closing wave moves a private body with one call left into its caller
// whatever the two sizes are, while the two together stay under this many
// instructions. Past it a function costs more to compile with each
// instruction it gains, and its code and its frame no longer stay in the
// caches between two visits of the same part: a dispatcher that absorbed
// every arm it calls has one frame and one body as large as all of them.
const kAbsorbedCaller: u32 = 20000;
// Folded copies of callees given constant arguments: the callee's largest
// size, the copy's caps (hinted larger), the per-caller budget of copied
// instructions and the failures one callee may cost a wave. Below O2 only a
// callee with an EH region gets one, in the ordinary wave. From O2 any
// callee does, in every wave: constants often meet a call only once its
// caller has gone inline somewhere (an allocation helper that a wrapper
// hands its element layout), and the ordinary wave never sees that call.
const kFoldedCalleeCap: u32 = 256;
const kFoldedCap: u32 = 40;
const kFoldedHintCap: u32 = 80;
const kFoldedCallerBudget: u32 = 2048;
const kFoldedFailures: u32 = 16;
// A small original wrapper: one this size with a constant result folds its
// caller's guard, and a larger callee full of calls stays out of a large
// caller's code outside loops (kOutsideLoopBudget).
const kWrapperCap: u32 = 32;
// What a callee may cost its site beyond the call it replaces (a hinted
// callee's larger).
const kAllowance: u32 = 45;
const kHintAllowance: u32 = 65;
// Late copies of short reference-forwarding helpers can expose slots to
// scalar promotion when their callers in turn go inline.
const kReferenceHintAllowance: u32 = 76;
// Inlining a callee whose indirect call target flows from a parameter (directly
// or through a readonly vtable) devirtualizes the call and unlocks scalarizing
// any captured closure state at the caller.
const kDevirtBonus: u32 = 96;
const kDevirtLoopBonus: u32 = 180;
// At O3 revisit calls of copies in a loop of a loop through this many levels.
const kNestLevels: u32 = 8;
// On Wasm a callee without the hint may cost more: a call there costs more
// than its instructions (the engine keeps no value in a register across a
// call, so the caller saves each live value before it and reads it back
// after, and a callee with a frame tests the stack). A hinted callee keeps
// its allowance: a larger copy at each of its many sites made a module
// larger and no faster.
const kWasmAllowance: u32 = 115;
// Partial inlining (O2+, late wave): the copy's caps (a hinted callee's
// larger), doubled at a loop site.
const kPartialCap: u32 = 24;
const kPartialHintCap: u32 = 40;
// A partial copy of a callee with at most two callers.
const kPartialFewCap: u32 = 48;
// A callee whose hot code allocates (a growth path) gets a partial copy of at
// most this size, at a loop site too: the copy is the path that does not
// allocate, a test of the capacity and the store in front of the growth.
const kPartialAllocatingCap: u32 = 40;
// So does a callee on a call cycle (not the caller itself): its early
// return (`if (p == nullptr) return nullptr;` in front of a tree walk)
// goes inline at each site of the cycle at the cost of a few instructions.
const kPartialRecursiveCap: u32 = 8;
// Recursive inlining (O2+, late wave): a caller's call to itself takes a
// copy of the caller's body as the wave found it, to kRecursiveDepth
// levels (fewer when the copies would pass kRecursiveTotal instructions),
// while that body has at most kRecursiveCap instructions, no EH region and,
// without a loop, at least kRecursiveTreeCalls calls to itself (a tree walk
// recurses from about every other activation; a lone self call usually
// sits behind an early return, and a copy would only lengthen the common
// path's prologue); the deepest copies' calls get the partial copies. A
// body with a loop and one call to itself, as tail recursion often leaves,
// takes kRecursiveChainDepth levels: the copies are nested loops.
const kRecursiveCap: u32 = 64;
const kRecursiveTotal: u32 = 320;
const kRecursiveDepth: u32 = 2;
const kRecursiveChainDepth: u32 = 8;
const kAArch64RecursiveChainDepth: u32 = 2;
const kRecursiveTreeCalls: u32 = 2;
// A caller from this size is large: no site copies it into another caller
// except as a single-call candidate.
const kSettledSize: u32 = 320;
#[repr(C)]
#[derive(Clone, Copy)]
struct EntryCost {
    parameter: u32,
    r#type: Type,
    predicate: ComparePredicate,
    literal: Constant,
    parameter_left: bool,
    hot: [u32; 2],
    unpriced: [u32; 2],
}
impl Default for EntryCost {
    fn default() -> Self {
        Self {
            parameter: kNoId,
            r#type: Type::scalar(TypeKind::Void),
            predicate: ComparePredicate::Ne,
            literal: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            parameter_left: true,
            hot: [0; 2],
            unpriced: [0; 2],
        }
    }
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Shape {
    entry_cost: EntryCost,
    constant_body: bool,
    constant_parameters: u64,
    devirt_params: u64,
    cost: u32,
    hot_cost: u32,
    unpriced: u32,
    hot_unpriced: u32,
    atomics: u32,
    size: u32,
    hot: u32,
    hot_call: bool,
    blocks: u32,
    returns: u32,
    eh: bool,
    catches: bool,
    guarded: bool,
    call: bool,
    calls: u32,
    self_calls: u32,
    component_calls: u32,
    r#loop: bool,
    loop_dispatch: bool,
    r#unsafe: bool,
    unwinds: bool,
    fast_return: bool,
    allocates: bool,
    constant_result: bool,
}

// Three distinct function-local C++ static CFGs and seven clone scratch vectors
// held in non-dropping thread-local cells to eliminate atomic mutex/LazyLock
// barriers and TLS destructor allocations while keeping exact __cxa_atexit order.
struct CloneScratch {
    initialized: u8,
    temps: Vec<Value>,
    slots: Vec<u32>,
    named: Vec<u8>,
    blocks: Vec<BlockId>,
    locations: Vec<u32>,
    returns: Vec<(BlockId, Value)>,
    extra: Vec<Value>,
}

impl CloneScratch {
    const fn new() -> Self {
        Self {
            initialized: 0,
            temps: Vec::new(),
            slots: Vec::new(),
            named: Vec::new(),
            blocks: Vec::new(),
            locations: Vec::new(),
            returns: Vec::new(),
            extra: Vec::new(),
        }
    }

    #[inline(always)]
    fn init(&mut self, bit: u8, tag: usize) {
        if self.initialized & bit == 0 {
            self.init_cold(bit, tag);
        }
    }

    #[cold]
    #[inline(never)]
    fn init_cold(&mut self, bit: u8, tag: usize) {
        self.initialized |= bit;
        crate::compat::static_destructors::register(drop_cfg, tag);
    }
}

thread_local! {
    static SHAPE_CFG: RefCell<ManuallyDrop<Option<Cfg>>> =
        const { RefCell::new(ManuallyDrop::new(None)) };
    static PARTIAL_CFG: RefCell<ManuallyDrop<Option<Cfg>>> =
        const { RefCell::new(ManuallyDrop::new(None)) };
    static PROCESS_CFG: RefCell<ManuallyDrop<Option<Cfg>>> =
        const { RefCell::new(ManuallyDrop::new(None)) };
    static CLONE_SCRATCH: RefCell<ManuallyDrop<CloneScratch>> =
        const { RefCell::new(ManuallyDrop::new(CloneScratch::new())) };
}

#[cold]
#[inline(never)]
fn init_cfg_slot(tag: usize) -> Cfg {
    let cfg = Cfg::default();
    crate::compat::static_destructors::register(drop_cfg, tag);
    cfg
}

#[inline(always)]
fn get_cfg_slot(slot: &mut Option<Cfg>, tag: usize) -> &mut Cfg {
    slot.get_or_insert_with(|| init_cfg_slot(tag))
}

/// Registered once per tag at first source demand. Host teardown has no live
/// wave/guard and invokes this process-lifetime callback without unwinding.
extern "C" fn drop_cfg(argument: *mut std::ffi::c_void) {
    match argument as usize {
        0 => SHAPE_CFG.with(|c| drop(c.borrow_mut().take())),
        1 => PARTIAL_CFG.with(|c| drop(c.borrow_mut().take())),
        2 => PROCESS_CFG.with(|c| drop(c.borrow_mut().take())),
        3 => CLONE_SCRATCH.with(|c| drop(mem::take(&mut c.borrow_mut().temps))),
        4 => CLONE_SCRATCH.with(|c| drop(mem::take(&mut c.borrow_mut().slots))),
        5 => CLONE_SCRATCH.with(|c| drop(mem::take(&mut c.borrow_mut().named))),
        6 => CLONE_SCRATCH.with(|c| drop(mem::take(&mut c.borrow_mut().blocks))),
        7 => CLONE_SCRATCH.with(|c| drop(mem::take(&mut c.borrow_mut().locations))),
        8 => CLONE_SCRATCH.with(|c| drop(mem::take(&mut c.borrow_mut().returns))),
        9 => CLONE_SCRATCH.with(|c| drop(mem::take(&mut c.borrow_mut().extra))),
        _ => unreachable!(),
    }
}

// C++ implicitly copies FunctionBody's vector members in declaration order.
// Locals unwind in reverse order if a later member fails; no partially built
// whole object is dropped. Allocation of the owning object precedes the copy.
fn copy_body(source: &FunctionBody) -> Result<Owned<FunctionBody>, BadAlloc> {
    Owned::try_new_with(|| {
        let mut temps = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut temps, &source.temps));
        let mut slots = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut slots, &source.slots));
        let mut blocks = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut blocks, &source.blocks));
        let mut layout = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut layout, &source.layout));
        let mut instructions = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut instructions, &source.instructions,));
        let mut operands = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut operands, &source.operands));
        let mut literals = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut literals, &source.literals));
        let mut locations = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut locations, &source.locations));
        let mut argument_facts = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(
            &mut argument_facts,
            &source.argument_facts,
        ));
        let mut code_labels = Vec::new();
        vector::assign_copy(&mut code_labels, &source.code_labels)?;
        Ok(FunctionBody {
            construction_state: source.construction_state,
            pointer_bytes: source.pointer_bytes,
            code_labels,
            parameter_count: source.parameter_count,
            temps,
            slots,
            blocks,
            layout,
            instructions,
            operands,
            literals,
            locations,
            argument_facts,
        })
    })
}

fn call_site_cost(call: &Instruction) -> u32 {
    6u32.wrapping_add(call.extra_count)
}
// Instruction-list walks test each link once, as the source's `i != kNoId`
// does: an index outside the extent ends the walk and must then be kNoId.
// The extent is capped below kNoId so the terminator is never an element.
#[inline(always)]
fn walk_extent(body: &FunctionBody) -> &[Instruction] {
    &body.instructions[..body.instructions.len().min(kNoId as usize)]
}
#[inline(always)]
fn linked(instructions: &[Instruction], i: InstId) -> Option<&Instruction> {
    let inst = instructions.get(i as usize);
    debug_assert!(inst.is_some() || i == kNoId, "invalid instruction link");
    inst
}
const kBulkCost: u32 = 6;
const kEhRegionCost: u32 = 6;
const kAtomicCost: u32 = 4;
fn atomic_step(op: Opcode) -> bool {
    op == Opcode::AtomicAddFetch
        || op == Opcode::AtomicExchange
        || op == Opcode::AtomicCompareExchange
}
const kHighProductCost: u32 = 2;
fn native_inline_instruction_cost(
    body: &FunctionBody,
    inst: &Instruction,
) -> Result<u32, BadAlloc> {
    match inst.op {
        Opcode::Return | Opcode::Unreachable | Opcode::Copy => return Ok(0),
        Opcode::Jump | Opcode::Branch | Opcode::Phi => return Ok(1),
        Opcode::Call => return Ok(call_site_cost(inst)),
        Opcode::Index => {
            let n = storage_bytes(inst.r#type);
            return Ok(
                if inst.ops[1].is(ValueKind::Integer) || matches!(n, 1 | 2 | 4 | 8) {
                    1
                } else {
                    3
                },
            );
        }
        Opcode::Switch => {
            return Ok(2u32.wrapping_add(
                2u32.wrapping_mul(crate::compat::cpp_try!(switch_runs(body, inst))),
            ));
        }
        Opcode::Vector => {
            return Ok(match super::lowir_model_h::shape_of(VectorOp(inst.sub)) {
                VectorShape::Binary
                | VectorShape::BinaryImmediate
                | VectorShape::UnaryImmediate => 2,
                VectorShape::Blend | VectorShape::Test => 3,
                VectorShape::FromScalar => {
                    if VectorOp(inst.sub) == VectorOp::Fromf32 {
                        3
                    } else {
                        1
                    }
                }
                VectorShape::ToScalar
                | VectorShape::Zero
                | VectorShape::Unary
                | VectorShape::Mask => 1,
                _ => u32::MAX,
            });
        }
        Opcode::CopyObject | Opcode::ZeroInit => {
            if inst.immediate < 0 {
                return Ok(u32::MAX);
            }
            if inst.immediate > 64 {
                return Ok(kBulkCost);
            }
            return Ok(((inst.immediate + 7) / 8) as u32
                * (if inst.op == Opcode::CopyObject { 2 } else { 1 })
                + u32::from(inst.immediate != 0));
        }
        Opcode::EhTry => return Ok(kEhRegionCost),
        Opcode::EhCleanup
        | Opcode::EhCatch
        | Opcode::EhFilter
        | Opcode::EhCatchAll
        | Opcode::EhEnd
        | Opcode::Exception
        | Opcode::ExceptionSelector
        | Opcode::Resume => return Ok(1),
        Opcode::Throw => return Ok(3),
        Opcode::AtomicLoad | Opcode::AtomicThreadFence | Opcode::AtomicSignalFence => return Ok(1),
        Opcode::AtomicStore => return Ok(2),
        _ => {}
    }
    if inst.r#type.is_object() && matches!(inst.op, Opcode::Load | Opcode::Store) {
        let bytes = storage_bytes(inst.r#type);
        return Ok(if bytes > 64 {
            kBulkCost
        } else {
            bytes.div_ceil(8) as u32 * 2
        });
    }
    if inst.r#type.kind() == TypeKind::V128 {
        if matches!(inst.op, Opcode::Load | Opcode::Store | Opcode::Const) {
            return Ok(1);
        }
        return Ok(if inst.op == Opcode::Select {
            3
        } else {
            u32::MAX
        });
    }
    if inst.r#type.kind() == TypeKind::F80 {
        return Ok(match inst.op {
            Opcode::Const | Opcode::Load | Opcode::Store => 1,
            Opcode::Unary => 2,
            Opcode::Compare | Opcode::Convert => 3,
            Opcode::Select => 4,
            Opcode::Binary => {
                if inst.sub == BinaryOp::Div.0 {
                    8
                } else if inst.sub <= BinaryOp::Mul.0 {
                    2
                } else {
                    u32::MAX
                }
            }
            _ => u32::MAX,
        });
    }
    if matches!(inst.r#type.kind(), TypeKind::F32 | TypeKind::F64) {
        return Ok(match inst.op {
            Opcode::Const | Opcode::Load | Opcode::Store => 1,
            Opcode::Compare | Opcode::Unary => 2,
            Opcode::Binary => match BinaryOp(inst.sub) {
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul => 1,
                BinaryOp::Div => 8,
                _ => u32::MAX,
            },
            Opcode::Convert => {
                let from = convert_source_type(inst);
                if matches!(from.kind(), TypeKind::F32 | TypeKind::F64) {
                    1
                } else if from.is_integer() {
                    6
                } else {
                    u32::MAX
                }
            }
            Opcode::Select => 3,
            _ => u32::MAX,
        });
    }
    if inst.r#type.kind() == TypeKind::I128 {
        let is_shift64 = |v: Value| -> bool {
            v.is(ValueKind::Integer)
                && body.literals[v.index as usize].low == 64
                && body.literals[v.index as usize].high == 0
        };
        let is_low64 = |v: Value| -> bool {
            if v.is(ValueKind::Integer) {
                return body.literals[v.index as usize].high == 0;
            }
            if v.is(ValueKind::Temp)
                && v.index >= body.parameter_count
                && let Some(def) = linked(walk_extent(body), body.temps[v.index as usize].def)
            {
                return def.op == Opcode::Convert
                    && ConvertOp(def.sub) == ConvertOp::ZExt
                    && convert_source_type(def).is_integer()
                    && storage_bytes(convert_source_type(def)) <= 8;
            }
            false
        };
        let is_high64 = |v: Value| -> bool {
            if v.is(ValueKind::Integer) {
                return body.literals[v.index as usize].low == 0;
            }
            if v.is(ValueKind::Temp)
                && v.index >= body.parameter_count
                && let Some(def) = linked(walk_extent(body), body.temps[v.index as usize].def)
            {
                return def.op == Opcode::Binary
                    && BinaryOp(def.sub) == BinaryOp::Shl
                    && is_shift64(def.ops[1]);
            }
            false
        };
        return Ok(match inst.op {
            Opcode::Const | Opcode::Load | Opcode::Store => 2,
            Opcode::Compare => 4,
            Opcode::Select => 4,
            Opcode::Convert => {
                let from = convert_source_type(inst);
                if from.is_integer() && ConvertOp(inst.sub) == ConvertOp::ZExt {
                    if storage_bytes(from) == 8 { 0 } else { 1 }
                } else if from.is_integer() && ConvertOp(inst.sub) == ConvertOp::SExt {
                    2
                } else {
                    u32::MAX
                }
            }
            Opcode::Unary => 3,
            Opcode::Binary => match BinaryOp(inst.sub) {
                BinaryOp::Or
                    if (is_low64(inst.ops[0]) && is_high64(inst.ops[1]))
                        || (is_low64(inst.ops[1]) && is_high64(inst.ops[0])) =>
                {
                    0
                }
                BinaryOp::And | BinaryOp::Or | BinaryOp::Xor => 2,
                BinaryOp::Add | BinaryOp::Sub => 3,
                BinaryOp::Shl | BinaryOp::UShr if is_shift64(inst.ops[1]) => 0,
                BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr => 4,
                BinaryOp::Mul => 8,
                _ => 24,
            },
            _ => u32::MAX,
        });
    }
    if !(inst.r#type.is_pointer()
        || (inst.r#type.is_integer() && inst.r#type.kind() != TypeKind::I128))
    {
        return Ok(u32::MAX);
    }
    Ok(match inst.op {
        Opcode::Const | Opcode::Addr | Opcode::Load | Opcode::Store | Opcode::Compare => 1,
        Opcode::Unary => {
            if inst.sub <= UnaryOp::BitNot.0 {
                1
            } else {
                3
            }
        }
        Opcode::Binary => {
            if matches!(
                BinaryOp(inst.sub),
                BinaryOp::Div | BinaryOp::Mod | BinaryOp::UDiv | BinaryOp::UMod
            ) {
                8
            } else {
                1
            }
        }
        Opcode::Convert => {
            let from = convert_source_type(inst);
            if ConvertOp(inst.sub) == ConvertOp::Trunc && (inst.flags & IF_EXACT.0) != 0 {
                return Ok(0);
            }
            if from.is_pointer()
                && (inst.r#type.is_pointer() || inst.r#type.kind() == TypeKind::I64)
            {
                return Ok(0);
            }
            if inst.r#type.is_pointer() && from.kind() == TypeKind::I64 {
                return Ok(0);
            }
            if ConvertOp(inst.sub) == ConvertOp::Trunc
                && from.kind() == TypeKind::I128
                && inst.r#type.kind() == TypeKind::I64
            {
                return Ok(0);
            }
            if from.is_integer() {
                1
            } else if matches!(from.kind(), TypeKind::F32 | TypeKind::F64) {
                4
            } else {
                u32::MAX
            }
        }
        Opcode::Select => 3,
        _ => u32::MAX,
    })
}
fn cheap_shape_instruction(inst: &Instruction) -> bool {
    inst.op == Opcode::Copy
        || inst.op == Opcode::Addr
        || (inst.op == Opcode::Index && inst.ops[1].is(ValueKind::Integer))
}
fn phi_type(r#type: Type) -> bool {
    r#type.is_pointer()
        || r#type.kind() == TypeKind::F32
        || r#type.kind() == TypeKind::F64
        || (r#type.is_integer() && r#type.kind() != TypeKind::I128)
}
fn inline_return_type(r#type: Type) -> bool {
    phi_type(r#type) || r#type.kind() == TypeKind::I128
}
fn guard_landing(program: &Program, body: &FunctionBody, b: BlockId) -> bool {
    let instrs = walk_extent(body);
    let Some(i0) = linked(instrs, body.blocks[b as usize].first) else {
        return false;
    };
    let Some(i1) = linked(instrs, i0.next) else {
        return false;
    };
    let Some(i2) = linked(instrs, i1.next) else {
        return false;
    };
    let Some(i3) = linked(instrs, i2.next) else {
        return false;
    };
    i3.next == kNoId
        && i0.op == Opcode::EhCatchAll
        && i1.op == Opcode::Exception
        && i2.op == Opcode::Call
        && i3.op == Opcode::Unreachable
        && program.may_end_block(i2)
        && !may_unwind(program, i2)
}
#[allow(clippy::too_many_arguments)]
fn summarize_entry_cost<'b, 'i, 't>(
    blks: IndexSpace<'b>,
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    body: &FunctionBody,
    entry: ValidIdx<'b>,
    blocks: DenseSlice<'b, '_, Block>,
    instrs: DenseSlice<'i, '_, Instruction>,
    temps_s: DenseSlice<'t, '_, Temp>,
    succs: BoundCsr<'b, 'b, '_>,
    preds: BoundCsr<'b, 'b, '_>,
    rpo: &[ValidIdx<'b>],
    cold_d: DenseSlice<'b, '_, u8>,
    rare_d: Option<DenseSlice<'b, '_, u8>>,
    price: impl Fn(&Instruction) -> Result<u32, BadAlloc>,
    result: &mut EntryCost,
) -> Result<(), BadAlloc> {
    if preds.row_len(entry) != 0 {
        return Ok(());
    }
    let Some(last_id) = insts.next_link(blocks[entry].last) else {
        return Ok(());
    };
    let branch = &instrs[last_id];
    if branch.op != Opcode::Branch
        || !branch.ops[0].is(ValueKind::Temp)
        || branch.ops[1] == branch.ops[2]
    {
        return Ok(());
    }
    let condition = branch.ops[0].index;
    let cond_t = &temps_s[tmps.expect(condition)];
    let mut candidate = EntryCost::default();
    if condition < body.parameter_count && cond_t.r#type.is_integer() {
        candidate.parameter = condition;
        candidate.r#type = cond_t.r#type;
        candidate.literal = integer_constant(candidate.r#type, Literal { low: 0, high: 0 });
    } else {
        let Some(def_id) = insts.next_link(cond_t.def) else {
            return Ok(());
        };
        let compare = &instrs[def_id];
        if compare.op != Opcode::Compare || !compare.r#type.is_integer() {
            return Ok(());
        }
        for side in 0..2 {
            if compare.ops[side].is(ValueKind::Temp)
                && compare.ops[side].index < body.parameter_count
                && literal_constant(body, compare.ops[1 - side], &mut candidate.literal)
            {
                candidate.parameter = compare.ops[side].index;
                candidate.r#type = compare.r#type;
                candidate.predicate = ComparePredicate(compare.sub);
                candidate.parameter_left = side == 0;
                break;
            }
        }
        if candidate.parameter == kNoId {
            return Ok(());
        }
    }
    let mut reachable_vec = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut reachable_vec, blks.len(), 0u8));
    let mut work_vec = Vec::new();
    let mut reachable = blks.slice_mut(&mut reachable_vec);
    let mut work = blks.bounded_vec(&mut work_vec);
    reachable[entry] = 3;
    for side in 0..2 {
        let target = blks.expect(branch.ops[if side == 0 { 2 } else { 1 }].index);
        reachable[target] |= 1u8 << side;
        crate::compat::cpp_try!(work.push(target));
    }
    while let Some(block) = work.pop() {
        let rb = reachable[block];
        for &next in succs.row(block) {
            let bits = reachable[next] | rb;
            if bits != reachable[next] {
                reachable[next] = bits;
                crate::compat::cpp_try!(work.push(next));
            }
        }
    }
    let mut returns = [0u32; 2];
    for &block in rpo {
        let rb = reachable[block];
        if rb == 0 || cold_d[block] != 0 {
            continue;
        }
        let (mut cost, mut unknown, mut exits) = (0u32, 0u32, 0u32);
        let mut i = blocks[block].first;
        while let Some(id) = insts.next_link(i) {
            let inst = &instrs[id];
            let part = crate::compat::cpp_try!(price(inst));
            if part == u32::MAX {
                unknown = unknown.wrapping_add(1);
            } else {
                cost = cost.wrapping_add(part);
            }
            exits = exits.wrapping_add(u32::from(inst.op == Opcode::Return));
            i = inst.next;
        }
        if rare_d.is_some_and(|r| r[block] != 0) {
            cost = cost / 4 + u32::from(cost % 4 != 0);
        }
        for (side, return_entry) in returns.iter_mut().enumerate() {
            if (rb & (1u8 << side)) != 0 {
                candidate.hot[side] = candidate.hot[side].wrapping_add(cost);
                candidate.unpriced[side] = candidate.unpriced[side].wrapping_add(unknown);
                *return_entry = return_entry.wrapping_add(exits);
            }
        }
    }
    for (side, return_entry) in returns.iter().enumerate() {
        if *return_entry > 1 {
            candidate.hot[side] =
                candidate.hot[side].wrapping_add(2u32.wrapping_mul(*return_entry - 1));
        }
    }
    *result = candidate;
    Ok(())
}
fn call_cost_after_constants(
    shape: &Shape,
    caller: &FunctionBody,
    call: &Instruction,
    consider_join: bool,
    hot: &mut u32,
    unpriced: &mut u32,
) -> Result<(), BadAlloc> {
    *hot = shape.hot_cost;
    *unpriced = shape.hot_unpriced;
    let entry = &shape.entry_cost;
    if entry.parameter == kNoId || entry.parameter >= call.extra_count {
        return Ok(());
    }
    // Valid zero-initialization replaces unread C++ automatic Constant storage.
    let mut argument = EntryCost::default().literal;
    let mut condition = argument;
    let actual = caller.operands[call.extra_first.wrapping_add(entry.parameter) as usize];
    if literal_constant(caller, actual, &mut argument) {
        let (lhs, rhs) = if entry.parameter_left {
            (&argument, &entry.literal)
        } else {
            (&entry.literal, &argument)
        };
        if !fold_compare(entry.predicate, entry.r#type, lhs, rhs, &mut condition)? {
            return Ok(());
        }
    } else if consider_join && actual.is(ValueKind::Temp) {
        // The tag may vary while every incoming value takes the same
        // edge. Use exactly the test that scalar simplification will fold.
        let Some(def) = caller
            .instructions
            .get(caller.temps[actual.index as usize].def as usize)
        else {
            return Ok(());
        };
        let pred = if entry.parameter_left {
            entry.predicate
        } else {
            swapped(entry.predicate)
        };
        let Some(result) = fold_join_compare(caller, def, entry.r#type, pred, &entry.literal)?
        else {
            return Ok(());
        };
        condition = result;
    } else {
        return Ok(());
    }
    let side = usize::from(condition.bits.low != 0);
    *hot = entry.hot[side];
    *unpriced = entry.unpriced[side];
    Ok(())
}
#[inline(never)]
fn high_product(body: &FunctionBody, inst_id: InstId) -> InstId {
    IndexSpace::with3(
        body.instructions.len(),
        body.temps.len(),
        body.literals.len(),
        |insts, tmps, lits| {
            let instrs = insts.slice(&body.instructions);
            let temps_s = tmps.slice(&body.temps);
            let lits_s = lits.slice(&body.literals);
            let inst_id = insts.expect(inst_id);
            let inst = &instrs[inst_id];
            if inst.op != Opcode::Convert
                || ConvertOp(inst.sub) != ConvertOp::Trunc
                || inst.r#type.kind() != TypeKind::I64
                || convert_source_type(inst).kind() != TypeKind::I128
            {
                return kNoId;
            }
            let definition = |v: Value| -> Option<ValidIdx<'_>> {
                if v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                    insts.next_link(temps_s[tmps.expect(v.index)].def)
                } else {
                    None
                }
            };
            let Some(s) = definition(inst.ops[0]) else {
                return kNoId;
            };
            let shift = &instrs[s];
            let op = BinaryOp(shift.sub);
            if shift.op != Opcode::Binary
                || (op != BinaryOp::UShr && op != BinaryOp::Shr)
                || !shift.ops[1].is(ValueKind::Integer)
            {
                return kNoId;
            }
            let lit = &lits_s[lits.expect(shift.ops[1].index)];
            if lit.low != 64 || lit.high != 0 {
                return kNoId;
            }
            let Some(m) = definition(shift.ops[0]) else {
                return kNoId;
            };
            let mul = &instrs[m];
            if mul.op != Opcode::Binary || BinaryOp(mul.sub) != BinaryOp::Mul {
                return kNoId;
            }
            let kinds = |v: Value| -> u32 {
                if v.is(ValueKind::Integer) {
                    let bits = &lits_s[lits.expect(v.index)];
                    let sign = if bits.low >> 63 != 0 { u64::MAX } else { 0 };
                    return u32::from(bits.high == 0) | (u32::from(bits.high == sign) << 1);
                }
                let Some(e) = definition(v) else {
                    return 0;
                };
                let ext = &instrs[e];
                if ext.op != Opcode::Convert
                    || !convert_source_type(ext).is_integer()
                    || convert_source_type(ext).kind() == TypeKind::I128
                {
                    return 0;
                }
                let extension = ConvertOp(ext.sub);
                if extension == ConvertOp::ZExt {
                    1
                } else if extension == ConvertOp::SExt {
                    2
                } else {
                    0
                }
            };
            let mut together = false;
            let mut i = m.raw();
            while !together {
                let Some(cur) = insts.next_link(i) else {
                    break;
                };
                together = cur == s;
                i = instrs[cur].next;
            }
            if together {
                let mut i = s.raw();
                while let Some(cur) = insts.next_link(i) {
                    if cur == inst_id {
                        return if (kinds(mul.ops[0]) & kinds(mul.ops[1])) != 0 {
                            m.raw()
                        } else {
                            kNoId
                        };
                    }
                    i = instrs[cur].next;
                }
            }
            kNoId
        },
    )
}

#[derive(Default)]
struct PartialCut {
    copy: Vec<u8>,
    cut: Vec<u8>,
    size: u32,
    cuts: u32,
}
impl Drop for PartialCut {
    fn drop(&mut self) {
        drop(mem::take(&mut self.cut));
        drop(mem::take(&mut self.copy));
    }
}

struct InlineWaveRunner<'a, F> {
    program_: &'a mut Program,
    options_: &'a OptimizerOptions,
    stats_: &'a mut OptimizerStats,
    wave_: InlineWave,
    budgets_: &'a mut InlineBudgets,
    original_size_: &'a [u32],
    unrolled_size_: &'a mut Vec<u32>,
    nounwind_: &'a mut Vec<u8>,
    simplify_: F,
    source_required_: bool,
    caller_cfg_changed_: bool,
    graph_: CallGraph,
    shapes_: Vec<Shape>,
    caller_: u32,
    caller_loop_: bool,
    budget_: u64,
    outside_loop_budget_: u64,
    once_budget_: u64,
    folded_budget_: u64,
    folded_failures_: Vec<u32>,
    folded_first_: Vec<u32>,
    folded_entries_: Vec<FoldedEntry>,
    folded_constants_: Vec<FoldedConstant>,
    folded_names_: u32,
    original_: NullableOwned<FunctionBody>,
    original_count_: u32,
    recursive_budget_: u32,
    recursive_depth_: u32,
}
// One constant a folded copy was made with: the parameter, and the literal's
// bits or the read-only global whose address it is.
#[derive(Clone, Copy, PartialEq, Eq)]
struct FoldedConstant {
    parameter: u32,
    global: SymbolId,
    low: u64,
    high: u64,
}
// A folded copy the wave has made of one callee. The copy is kNoId when it
// came out too large to go inline anywhere. Calls that hand a callee the same
// constants are common (every caller of a wrapper that fixes an element
// size), so the wave keeps each copy until it ends and a later call takes it
// instead of copying and simplifying the callee again.
#[derive(Clone, Copy)]
struct FoldedEntry {
    next: u32,
    first: u32,
    count: u32,
    copy: SymbolId,
    size: u32,
    unwinds: bool,
}
impl<F> Drop for InlineWaveRunner<'_, F> {
    fn drop(&mut self) {
        self.original_.reset(None);
        drop(mem::take(&mut self.folded_constants_));
        drop(mem::take(&mut self.folded_entries_));
        drop(mem::take(&mut self.folded_first_));
        drop(mem::take(&mut self.folded_failures_));
        drop(mem::take(&mut self.shapes_));
        drop(mem::take(&mut self.graph_));
    }
}
struct RestoreRunnerBody<'r, 'a, F> {
    runner: &'r mut InlineWaveRunner<'a, F>,
    detail: usize,
    owner: NullableOwned<FunctionBody>,
}
impl<F> Drop for RestoreRunnerBody<'_, '_, F> {
    fn drop(&mut self) {
        if !self.owner.is_null() {
            self.runner.program_.functions[self.detail].body = mem::take(&mut self.owner);
        }
    }
}

struct InlineExpansion {
    before: usize,
    held: usize,
    body_blocks_len: usize,
    body_insts_len: usize,
    again: bool,
    tail: InstId,
    size: u64,
    r#loop: bool,
}

struct InlinePlan {
    before_call: InstId,
    callee_flags: u8,
    g: u32,
    charge: u32,
    once: bool,
    nest_site: bool,
    level: u8,
    copied_site: bool,
    copy: SymbolId,
    partial: PartialCut,
    partly: bool,
    fully: bool,
}

struct InlineWork<'w> {
    work: &'w mut Vec<BlockId>,
    handler: &'w mut Vec<u8>,
    cold: &'w mut Vec<u8>,
    in_loop: &'w mut Vec<u8>,
    depth: &'w mut Vec<u8>,
    copied: &'w mut Vec<u8>,
    layout_next: &'w mut Vec<BlockId>,
    repl: &'w mut Vec<Value>,
    changed: &'w mut bool,
    prev: &'w mut InstId,
    next: &'w mut InstId,
}

#[derive(Clone, Copy)]
struct InlineSite {
    caller: SymbolId,
    caller_flags: u8,
    callee: SymbolId,
    b: BlockId,
    i: InstId,
    b_cold: u8,
    b_in_loop: u8,
    b_handler: u8,
    b_depth: u8,
    nests: bool,
}
impl<
    'a,
    F: FnMut(
        &mut Program,
        &mut OptimizerStats,
        &mut Vec<u32>,
        &mut Vec<u8>,
        SymbolId,
    ) -> Result<(), BadAlloc>,
> InlineWaveRunner<'a, F>
{
    fn new(
        program: &'a mut Program,
        options: &'a OptimizerOptions,
        stats: &'a mut OptimizerStats,
        wave: InlineWave,
        budgets: &'a mut InlineBudgets,
        (original_size, unrolled_size): (&'a [u32], &'a mut Vec<u32>),
        (nounwind, simplify, source_required): (&'a mut Vec<u8>, F, bool),
    ) -> Self {
        Self {
            program_: program,
            options_: options,
            stats_: stats,
            wave_: wave,
            budgets_: budgets,
            original_size_: original_size,
            unrolled_size_: unrolled_size,
            nounwind_: nounwind,
            simplify_: simplify,
            source_required_: source_required,
            caller_cfg_changed_: false,
            graph_: CallGraph::default(),
            shapes_: Vec::new(),
            caller_: kNoId,
            caller_loop_: false,
            budget_: 0,
            outside_loop_budget_: 0,
            once_budget_: 0,
            folded_budget_: 0,
            folded_failures_: Vec::new(),
            folded_first_: Vec::new(),
            folded_entries_: Vec::new(),
            folded_constants_: Vec::new(),
            folded_names_: 0,
            original_: NullableOwned::default(),
            original_count_: 0,
            recursive_budget_: 0,
            recursive_depth_: 0,
        }
    }
    fn loop_welcome(&self, _shape: &Shape) -> bool {
        true
    }
    fn compatible(&self, caller: &FunctionBody, call: &Instruction, callee: SymbolId) -> bool {
        let function =
            &self.program_.functions[self.program_.symbols[callee as usize].detail as usize];
        let sig = &self.program_.signatures[function.signature as usize];
        let variadic = sig.boundary.arity == CAM_VARIADIC;
        if call.extra_count < sig.parameter_count
            || (!variadic && call.extra_count != sig.parameter_count)
            || call.r#type != sig.result
        {
            return false;
        }
        if (call.flags & IF_SIGNATURE.0) != 0 {
            let stated = &self.program_.signatures[call.immediate as SignatureId as usize];
            if stated.parameter_count != sig.parameter_count || stated.result != sig.result {
                return false;
            }
            for p in 0..sig.parameter_count {
                if self.program_.parameters[stated.first_parameter as usize + p as usize].r#type
                    != self.program_.parameters[sig.first_parameter as usize + p as usize].r#type
                {
                    return false;
                }
            }
        }
        for p in 0..sig.parameter_count {
            let parameter = &self.program_.parameters[sig.first_parameter as usize + p as usize];
            let arg = caller.operands[call.extra_first.wrapping_add(p) as usize];
            if parameter.metadata.pass != PPM_DIRECT
                && !(arg.is(ValueKind::Symbol)
                    || (arg.is(ValueKind::Temp)
                        && caller.temps[arg.index as usize].r#type.is_pointer()))
            {
                return false;
            }
            if parameter.r#type.is_object() && arg.is(ValueKind::Symbol) {
                return false;
            }
            if parameter.r#type.is_object() && arg.is(ValueKind::Slot) {
                for q in 0..sig.parameter_count {
                    if q != p
                        && addressed_slot(
                            caller,
                            caller.operands[call.extra_first.wrapping_add(q) as usize],
                        ) == arg.index
                    {
                        return false;
                    }
                }
            }
            if arg.is(ValueKind::Temp) {
                let have = caller.temps[arg.index as usize].r#type;
                if have != parameter.r#type
                    && (have.is_object()
                        || parameter.r#type.is_object()
                        || have.is_float() != parameter.r#type.is_float()
                        || storage_bytes(have) != storage_bytes(parameter.r#type))
                {
                    return false;
                }
            }
        }
        true
    }
    fn readonly_or_fn_symbol(&self, caller_body: &FunctionBody, mut v: Value) -> bool {
        let mut c = Value::none();
        if constant_argument(self.program_, caller_body, v, &mut c) && c.is(ValueKind::Symbol) {
            return true;
        }
        for _ in 0..6 {
            if !v.is(ValueKind::Temp) || v.index < caller_body.parameter_count {
                break;
            }
            let def_id = caller_body.temps[v.index as usize].def;
            if def_id == kNoId {
                break;
            }
            let def = &caller_body.instructions[def_id as usize];
            match def.op {
                Opcode::Addr | Opcode::Copy => v = def.ops[0],
                Opcode::Convert
                    if def.r#type.is_pointer()
                        || def.r#type.kind() == TypeKind::I64
                        || def.r#type.kind() == TypeKind::I128 =>
                {
                    v = def.ops[0];
                }
                _ => break,
            }
        }
        if !v.is(ValueKind::Symbol) {
            return false;
        }
        let sym = &self.program_.symbols[v.index as usize];
        sym.kind == SymbolKind::FunctionDefinition
            || (sym.kind == SymbolKind::GlobalDefinition
                && sym.metadata.facts.storage == GSM_READONLY
                && (sym.metadata.facts.flags & SF_REPLACEABLE.0) == 0)
    }

    fn devirtualizes(&self, caller_body: &FunctionBody, shape: &Shape, call: &Instruction) -> bool {
        if self.options_.level < 3
            || self.options_.minimize_size
            || is_wasm(self.program_.target)
            || shape.devirt_params == 0
            || shape.size > kSettledSize
        {
            return false;
        }
        let is_shl64_const_sym = |v: Value| -> bool {
            if !v.is(ValueKind::Temp) || v.index < caller_body.parameter_count {
                return false;
            }
            let def_id = caller_body.temps[v.index as usize].def;
            if def_id == kNoId {
                return false;
            }
            let def = &caller_body.instructions[def_id as usize];
            def.op == Opcode::Binary
                && BinaryOp(def.sub) == BinaryOp::Shl
                && def.r#type.kind() == TypeKind::I128
                && def.ops[1].is(ValueKind::Integer)
                && caller_body.literals[def.ops[1].index as usize].low == 64
                && caller_body.literals[def.ops[1].index as usize].high == 0
                && self.readonly_or_fn_symbol(caller_body, def.ops[0])
        };
        let mut mask = shape.devirt_params;
        let mut p = 0u32;
        while mask != 0 {
            if (mask & 1) != 0 && p < call.extra_count {
                let actual = caller_body.operands[call.extra_first.wrapping_add(p) as usize];
                if self.readonly_or_fn_symbol(caller_body, actual) || is_shl64_const_sym(actual) {
                    return true;
                }
                // Check i128 wide-pointer packing: or(low_data, shl(zext(vtable), 64)).
                if actual.is(ValueKind::Temp) && actual.index >= caller_body.parameter_count {
                    let def_id = caller_body.temps[actual.index as usize].def;
                    if def_id != kNoId {
                        let def = &caller_body.instructions[def_id as usize];
                        if def.op == Opcode::Binary
                            && BinaryOp(def.sub) == BinaryOp::Or
                            && def.r#type.kind() == TypeKind::I128
                            && (is_shl64_const_sym(def.ops[0]) || is_shl64_const_sym(def.ops[1]))
                        {
                            return true;
                        }
                    }
                }
            }
            p = p.wrapping_add(1);
            mask >>= 1;
        }
        false
    }

    // Expose a hinted function's call-free guard to the caller on AArch64.
    fn arm_fast_return(&self, callee: SymbolId, shape: &Shape) -> bool {
        self.options_.level >= 3
            && is_aarch64(self.program_.target)
            && (self.program_.symbols[callee as usize].metadata.facts.flags & SF_INLINE_HINT.0) != 0
            && shape.fast_return
            && !shape.r#loop
            && shape.calls <= 2
            && shape.size <= 144
    }

    #[inline(always)]
    fn non_growing(&self, body: &FunctionBody, shape: &Shape, call: &Instruction) -> bool {
        if shape.unpriced == shape.atomics
            && shape
                .cost
                .wrapping_add(kAtomicCost.wrapping_mul(shape.atomics))
                <= call_site_cost(call)
        {
            return true;
        }
        if !shape.constant_body {
            return false;
        }
        let mut mask = shape.constant_parameters;
        let mut p = 0u32;
        while mask != 0 {
            if mask & 1 != 0
                && (p >= call.extra_count
                    || !body.operands[call.extra_first.wrapping_add(p) as usize].is_literal())
            {
                return false;
            }
            p = p.wrapping_add(1);
            mask >>= 1;
        }
        true
    }
    fn local_slot(body: &FunctionBody, v: Value) -> bool {
        if v.is(ValueKind::Slot) {
            return true;
        }
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return false;
        }
        let id = body.temps[v.index as usize].def;
        if id == kNoId {
            return false;
        }
        let def = &body.instructions[id as usize];
        def.op == Opcode::Addr && def.ops[0].is(ValueKind::Slot)
    }
    // Cold callers often chain a checked operation and a test of its result.
    // Let the normal cost model consider hinted leaves when promotion can
    // remove the local result. Never relax the veto for a cold callee.
    fn hinted_slot_result(
        &self,
        body: &FunctionBody,
        callee: SymbolId,
        shape: &Shape,
        call: &Instruction,
    ) -> bool {
        let flags = self.program_.symbols[callee as usize].metadata.facts.flags;
        self.options_.level >= 3
            && !self.options_.minimize_size
            && !shape.call
            && !shape.r#loop
            && !shape.eh
            && call.extra_count != 0
            && (flags & (SF_COLD.0 | SF_INLINE_HINT.0)) == SF_INLINE_HINT.0
            && matches!(exclusive_result_bytes(self.program_, callee), 1..=32)
            && Self::local_slot(body, body.operands[call.extra_first as usize])
    }
    fn pins_slot(&self, body: &FunctionBody, shape: &Shape, call: &Instruction) -> bool {
        if shape.size > kSlotLeaf || shape.r#loop || shape.eh {
            return false;
        }
        for p in 0..call.extra_count {
            let v = body.operands[call.extra_first.wrapping_add(p) as usize];
            if Self::local_slot(body, v) {
                return true;
            }
        }
        false
    }
    // A forwarding wrapper passes one of its small by-address inputs through.
    fn forwards_small_reference(
        &self,
        callee: u32,
        body: &FunctionBody,
        call: &Instruction,
    ) -> bool {
        let from = &self.program_.symbols[self.graph_.functions[self.caller_ as usize] as usize];
        let to = &self.program_.symbols[self.graph_.functions[callee as usize] as usize];
        if (from.metadata.facts.flags & SF_INLINE_HINT.0) == 0 {
            return false;
        }
        let signature = &self.program_.signatures
            [self.program_.functions[to.detail as usize].signature as usize];
        let caller = &self.program_.signatures
            [self.program_.functions[from.detail as usize].signature as usize];
        for i in 0..signature.parameter_count {
            let arg = &self.program_.parameters[signature.first_parameter as usize + i as usize];
            if arg.metadata.pass != PPM_BY_ADDRESS
                || arg.metadata.object_bytes == 0
                || arg.metadata.object_bytes > 8
            {
                continue;
            }
            let source = body.operands[call.extra_first.wrapping_add(i) as usize];
            if source.is(ValueKind::Temp) && source.index < caller.parameter_count {
                let input = &self.program_.parameters
                    [caller.first_parameter as usize + source.index as usize];
                if input.metadata.pass == PPM_BY_ADDRESS
                    && input.metadata.object_bytes == arg.metadata.object_bytes
                {
                    return true;
                }
            }
        }
        false
    }

    fn cleanup_welcome(&self, shape: &Shape, handler_code: bool, loop_site: bool) -> bool {
        if handler_code
            || self.options_.level < 2
            || (self.wave_ != InlineWave::Late && !loop_site)
            || (shape.catches && !shape.fast_return)
        {
            return false;
        }
        let symbol = &self.program_.symbols[self.graph_.functions[self.caller_ as usize] as usize];
        let sig = &self.program_.signatures
            [self.program_.functions[symbol.detail as usize].signature as usize];
        sig.boundary.unwind != CUM_NO
    }
    // Coldness of the caller says nothing about how frequently the
    // call runs relative to its siblings. Keep checking cold sites and
    // cold callees, even when optimizing inside a cold function.
    fn cold_call(&self, caller_flags: u8, callee_flags: u8) -> bool {
        callee_flags & SF_COLD.0 != 0
            || (caller_flags & SF_COLD.0 != 0
                && (self.options_.level < 3
                    || self.options_.minimize_size
                    || is_wasm(self.program_.target)))
    }
    fn admit(
        &self,
        caller_body: &FunctionBody,
        g: u32,
        call: &Instruction,
        (handler_code, loop_site): (bool, bool),
        charge: &mut u32,
        once: &mut bool,
    ) -> Result<bool, BadAlloc> {
        let callee = self.graph_.functions[g as usize];
        let m = &self.program_.symbols[callee as usize].metadata.facts;
        let shape = &self.shapes_[g as usize];
        *once = false;
        if self.source_required_ && (m.flags & SF_FORCE_INLINE.0) == 0 {
            return Ok(false);
        }
        let collapse = self.graph_.recursive[g as usize] != 0
            && !self.source_required_
            && self.options_.level >= 2
            && loop_site
            && self.graph_.component[g as usize] == self.graph_.component[self.caller_ as usize]
            && !shape.r#loop
            && !shape.eh
            && shape.self_calls == 0
            && shape.component_calls == 1;
        let link = self.graph_.recursive[g as usize] != 0
            && !self.source_required_
            && self.options_.level >= 3
            && !shape.r#loop
            && !shape.eh
            && shape.self_calls == 0;
        if (self.graph_.recursive[g as usize] != 0 && !collapse && !link)
            || g == self.caller_
            || (m.flags & SF_NO_INLINE.0) != 0
            || shape.r#unsafe
            || (!self.source_required_
                && ((m.flags & SF_REPLACEABLE.0) != 0
                    || (shape.eh
                        && !self.cleanup_welcome(shape, handler_code, loop_site)
                        && !(shape.guarded
                            && !shape.unwinds
                            && !handler_code
                            && self.options_.level >= 2))
                    || (handler_code && shape.unwinds)))
        {
            return Ok(false);
        }
        if (m.flags & SF_FORCE_INLINE.0) != 0 {
            *charge = 0;
            return Ok(true);
        }
        let removed = call_site_cost(call);
        if self.non_growing(caller_body, shape, call) {
            *charge = 0;
            return Ok(true);
        }
        if !self.source_required_
            && shape.size > kTrivialLeaf
            && self.cold_call(
                self.program_.symbols[self.graph_.functions[self.caller_ as usize] as usize]
                    .metadata
                    .facts
                    .flags,
                m.flags,
            )
            && !self.hinted_slot_result(caller_body, callee, shape, call)
        {
            return Ok(false);
        }
        if self.wave_ != InlineWave::Once && !self.options_.minimize_size {
            let hint = (m.flags & SF_INLINE_HINT.0) != 0;
            let forwards_reference = hint
                && !self.caller_loop_
                && self.wave_ == InlineWave::Late
                && self.options_.level >= 3
                && !is_wasm(self.program_.target)
                && !shape.r#loop
                && !shape.eh
                && shape.calls <= 1
                && shape.size <= 128
                && self.forwards_small_reference(g, caller_body, call);
            let hinted =
                if self.wave_ == InlineWave::Late && self.options_.limits.hint_late_cap != 0 {
                    self.options_.limits.hint_late_cap
                } else if forwards_reference {
                    kReferenceHintAllowance
                } else {
                    kHintAllowance
                };
            let plain = if is_wasm(self.program_.target) {
                kWasmAllowance
            } else {
                kAllowance
            };
            // The allowance does not shrink with the caller's size: a call
            // costs its site the same in a function of any length.
            let allowance = (if self.arm_fast_return(callee, shape) {
                2u32.wrapping_mul(hinted)
            } else if hint {
                hinted
            } else {
                plain
            })
            .wrapping_mul(if self.options_.level >= 3 { 5 } else { 4 })
                / 4;
            let devirt_bonus = if self.devirtualizes(caller_body, shape, call) {
                if hint || shape.r#loop {
                    kDevirtLoopBonus
                } else {
                    kDevirtBonus
                }
            } else {
                0
            };
            let limit = allowance
                .wrapping_add(if loop_site { removed } else { 0 })
                .wrapping_add(devirt_bonus);
            let (mut hot, mut unpriced) = (0, 0);
            crate::compat::cpp_try!(call_cost_after_constants(
                shape,
                caller_body,
                call,
                self.options_.level >= 3
                    && (shape.hot_unpriced != 0 || shape.hot_cost.saturating_sub(removed) > limit),
                &mut hot,
                &mut unpriced
            ));
            *charge = hot.saturating_sub(removed);
            let past_budget = self.options_.level >= 2
                && *charge <= kSpentBudgetCharge
                && self.shapes_[self.caller_ as usize].size <= kSpentBudgetCaller;
            let added = if (callee as usize) < self.unrolled_size_.len() {
                self.unrolled_size_[callee as usize]
            } else {
                0
            };
            let judged = (*charge).saturating_sub(added).max(*charge / 8);
            if unpriced == 0 && (u64::from(*charge) <= self.budget_ || past_budget) {
                if judged <= limit {
                    return Ok(true);
                }
                // A promotion credit affects profitability only. Charge the
                // full copy to the caller and compilation unit as usual.
                if self.options_.level >= 3
                    && !(hint
                        && self.wave_ == InlineWave::Late
                        && self.options_.limits.hint_late_cap != 0)
                    && judged - limit <= slot_cost::MAX_CREDIT
                    && !caller_body.slots.is_empty()
                    && call.extra_count != 0
                    && call.extra_count as usize <= slot_cost::MAX_ARGUMENTS
                    && shape.size <= kSettledSize
                    && !is_wasm(self.program_.target)
                {
                    let function = &self.program_.functions
                        [self.program_.symbols[callee as usize].detail as usize];
                    if let Some(body) = function.body.get()
                        && slot_cost::covers(caller_body, call, body, judged - limit)
                    {
                        return Ok(true);
                    }
                }
            }
            if self.wave_ == InlineWave::Late {
                return Ok(false);
            }
        }
        let size = shape.hot;
        let single = discardable(self.program_, callee)
            && self.graph_.calls_in[g as usize] == 1
            && self.graph_.observed[g as usize] == 0;
        if self.budgets_.absorb_single {
            // The closing wave: a private body with one call left moves
            // into it whatever the two sizes are, within the unit's budget
            // and while the caller stays under kAbsorbedCaller.
            if !single
                || m.binding != SBM_INTERNAL
                || self.graph_.recursive[g as usize] != 0
                || u64::from(size) > self.budgets_.once_unit
                || (caller_body.instructions.len() as u64).saturating_add(u64::from(size))
                    > u64::from(kAbsorbedCaller)
            {
                return Ok(false);
            }
            *charge = size;
            *once = true;
            return Ok(true);
        }
        let requested_once_cap = if self.options_.limits.once_cap != 0 {
            self.options_.limits.once_cap
        } else {
            kOnceCap.wrapping_mul(if self.options_.level >= 2 {
                kOnceO2Scale
            } else {
                1
            })
        };
        let once_cap = if m.binding == SBM_WEAK && self.options_.level < 2 {
            requested_once_cap.min(kWeakOnceO1Cap)
        } else {
            requested_once_cap
        };
        let sole = self.options_.level >= 2
            && m.binding == SBM_INTERNAL
            && self.graph_.callers_in[g as usize] == 1
            && self.graph_.observed[g as usize] == 0
            && discardable(self.program_, callee)
            && size.wrapping_mul(self.graph_.calls_in[g as usize]) <= once_cap;
        if !(single || (sole && !self.options_.minimize_size))
            || u64::from(size) > self.budgets_.once_unit
        {
            return Ok(false);
        }
        if size > once_cap || u64::from(size) > self.once_budget_ {
            // Moving a private body to its only use removes the original.
            // Require a small side to avoid combining two large functions
            // and driving up placement and register allocation costs.
            let caller_size = caller_body.instructions.len() as u32;
            let absorbs_wrapper = self.wave_ == InlineWave::Once
                && self.options_.level >= 3
                && !self.options_.minimize_size
                && single
                && m.binding == SBM_INTERNAL
                && self.graph_.recursive[g as usize] == 0
                && self.options_.limits.once_cap == 0
                && self.options_.limits.once_caller_budget == 0
                && (caller_size <= kSettledSize
                    || (size <= kSettledSize && caller_size.saturating_add(size) <= 2048));
            if !absorbs_wrapper {
                return Ok(false);
            }
        }
        *charge = size;
        *once = true;
        Ok(true)
    }
    fn admit_partial(
        &self,
        g: u32,
        call: &Instruction,
        (handler_code, loop_site): (bool, bool),
        partial: &mut PartialCut,
        charge: &mut u32,
        source: Option<&FunctionBody>,
    ) -> Result<bool, BadAlloc> {
        let callee = self.graph_.functions[g as usize];
        let m = &self.program_.symbols[callee as usize].metadata.facts;
        let shape = &self.shapes_[g as usize];
        let cycle = self.graph_.recursive[g as usize] != 0 && g != self.caller_;
        if self.options_.level < 2
            || self.options_.minimize_size
            || (m.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0)) != 0
            || shape.r#unsafe
            || shape.eh
            || (handler_code && shape.unwinds)
            || (call.result != kNoId && !inline_return_type(call.r#type))
        {
            return Ok(false);
        }
        let function =
            &self.program_.functions[self.program_.symbols[callee as usize].detail as usize];
        let sig = &self.program_.signatures[function.signature as usize];
        for p in 0..sig.parameter_count {
            let parameter = &self.program_.parameters[sig.first_parameter as usize + p as usize];
            if parameter.metadata.pass == PPM_INDIRECT_RESULT || parameter.r#type.is_object() {
                return Ok(false);
            }
        }
        let hint = (m.flags & (SF_INLINE_HINT.0 | SF_FORCE_INLINE.0)) != 0;
        let ordinary_cap = if cycle {
            kPartialRecursiveCap
        } else {
            (if self.graph_.calls_in[g as usize] <= 2 {
                kPartialFewCap
            } else if hint {
                kPartialHintCap
            } else {
                kPartialCap
            })
            .wrapping_mul(if loop_site { kLoopSiteScale } else { 1 })
        };
        let first_iteration = self.options_.level >= 3
            && is_aarch64(self.program_.target)
            && shape.r#loop
            && shape.fast_return
            && !shape.allocates
            && !cycle
            && g != self.caller_
            && shape.calls <= 2
            && shape.size <= 144;
        let cap = if first_iteration {
            ordinary_cap.max(3 * kHintAllowance)
        } else {
            ordinary_cap
        };
        let body = match source {
            None => function
                .body
                .get()
                .expect("a call graph function has a body"),
            Some(source) => source,
        };
        if !crate::compat::cpp_try!(partial_cut(
            self.program_,
            body,
            partial,
            cap,
            first_iteration,
            is_aarch64(self.program_.target) && !self.options_.minimize_size,
        )) || partial.size > cap
            || (shape.allocates && partial.size > kPartialAllocatingCap)
        {
            return Ok(false);
        }
        *charge = partial.size;
        Ok(u64::from(*charge) <= self.budget_)
    }
    fn release(&mut self, copy: SymbolId) {
        let symbol = &mut self.program_.symbols[copy as usize];
        self.program_.functions[symbol.detail as usize]
            .body
            .reset(None);
        symbol.kind = SymbolKind::FunctionDeclaration;
    }
    fn folded_copy(
        &mut self,
        caller_symbol: SymbolId,
        call: &Instruction,
        g: u32,
        handler_code: bool,
    ) -> Result<SymbolId, BadAlloc> {
        let callee = self.graph_.functions[g as usize];
        let metadata = self.program_.symbols[callee as usize].metadata;
        let detail = self.program_.symbols[callee as usize].detail;
        let caller_detail = self.program_.symbols[caller_symbol as usize].detail as usize;
        let shape = &self.shapes_[g as usize];
        let hint = (metadata.facts.flags & (SF_INLINE_HINT.0 | SF_FORCE_INLINE.0)) != 0;
        if (!shape.eh && self.options_.level < 2)
            || shape.size > kFoldedCalleeCap
            || self.graph_.recursive[g as usize] != 0
            || shape.r#unsafe
            || (metadata.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0)) != 0
            || (shape.r#loop && (!hint || !self.loop_welcome(shape)))
            || self.folded_failures_[g as usize] >= kFoldedFailures
            || self.folded_budget_ == 0
        {
            return Ok(kNoId);
        }
        let mut constants = Vec::new();
        let parameters = self.program_.signatures
            [self.program_.functions[detail as usize].signature as usize]
            .parameter_count;
        {
            let caller = self.program_.functions[caller_detail]
                .body
                .get()
                .expect("a call graph function has a body");
            for k in 0..parameters {
                let mut c = Value::none();
                if constant_argument(
                    self.program_,
                    caller,
                    caller.operands[call.extra_first.wrapping_add(k) as usize],
                    &mut c,
                ) {
                    crate::compat::cpp_try!(vector::push(&mut constants, (k, c)));
                }
            }
        }
        if constants.is_empty() {
            return Ok(kNoId);
        }
        let first = self.folded_constants_.len();
        {
            let caller = self.program_.functions[caller_detail]
                .body
                .get()
                .expect("a call graph function has a body");
            for c in &constants {
                let constant = if c.1.is(ValueKind::Integer) {
                    let bits = caller.literals[c.1.index as usize];
                    FoldedConstant {
                        parameter: c.0,
                        global: kNoId,
                        low: bits.low,
                        high: bits.high,
                    }
                } else {
                    FoldedConstant {
                        parameter: c.0,
                        global: c.1.index,
                        low: 0,
                        high: 0,
                    }
                };
                crate::compat::cpp_try!(vector::push(&mut self.folded_constants_, constant));
            }
        }
        let mut e = self.folded_first_[g as usize];
        while e != kNoId {
            let entry = self.folded_entries_[e as usize];
            let made = entry.first as usize..(entry.first as usize + entry.count as usize);
            if self.folded_constants_[made] == self.folded_constants_[first..] {
                self.folded_constants_.truncate(first);
                if entry.copy == kNoId
                    || u64::from(entry.size) > self.folded_budget_
                    || (handler_code && entry.unwinds)
                {
                    return Ok(kNoId);
                }
                self.folded_budget_ = self.folded_budget_.wrapping_sub(u64::from(entry.size));
                return Ok(entry.copy);
            }
            e = entry.next;
        }
        // std::to_string on uint32 and string concatenation use the existing
        // byte-string small-string storage; the decimal buffer is stack-only.
        let mut name;
        loop {
            let number = self.folded_names_;
            self.folded_names_ = self.folded_names_.wrapping_add(1);
            let mut digits = [0u8; 10];
            let mut at = digits.len();
            let mut n = number;
            loop {
                at -= 1;
                digits[at] = b'0' + (n % 10) as u8;
                n /= 10;
                if n == 0 {
                    break;
                }
            }
            let mut made = crate::compat::cpp_try!(
                crate::compat::byte_string::ByteString::from_bytes(b"__folded_copy")
                    .map_err(|_| BadAlloc)
            );
            crate::compat::cpp_try!(made.append(&digits[at..]).map_err(|_| BadAlloc));
            name = made;
            let id = self.program_.names().find_bytes(name.as_bytes());
            if id == 0 || self.program_.find_symbol(id) == kNoId {
                break;
            }
        }
        let name_id = crate::compat::cpp_try!(self.program_.intern_name(name.as_bytes()));
        let copy = crate::compat::cpp_try!(self.program_.symbol_for(name_id));
        let source = &self.program_.functions[detail as usize];
        let mut function = Function {
            signature: source.signature,
            location: source.location,
            body: NullableOwned::default(),
        };
        function.body.reset(Some(crate::compat::cpp_try!(copy_body(
            source.body.get().expect("a call graph function has a body"),
        ))));
        self.program_.symbols[copy as usize].kind = SymbolKind::FunctionDefinition;
        self.program_.symbols[copy as usize].detail = self.program_.functions.len() as u32;
        self.program_.symbols[copy as usize].metadata = metadata;
        self.program_.symbols[copy as usize].metadata.facts.binding = SBM_INTERNAL;
        self.program_.symbols[copy as usize].metadata.object = 0;
        self.program_.symbols[copy as usize].metadata.facts.flags &= !SF_OBJECT_ROOT.0;
        crate::compat::cpp_try!(vector::push(&mut self.program_.functions, function));
        let copy_detail = self.program_.symbols[copy as usize].detail as usize;
        // copy_detail was just pushed at the end, strictly after caller_detail.
        let (head, tail) = self.program_.functions.split_at_mut(copy_detail);
        let caller = head[caller_detail]
            .body
            .get()
            .expect("a call graph function has a body");
        let body = tail[0].body.get_mut().expect("a folded copy has a body");
        for c in &constants {
            let value = if c.1.is(ValueKind::Integer) {
                crate::compat::cpp_try!(integer_value(body, caller.literals[c.1.index as usize]))
            } else {
                c.1
            };
            for k in 0..body.layout.len() {
                let b = body.layout[k];
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &mut body.instructions[i as usize];
                    let op = inst.op;
                    let mut position = 0u32;
                    let called = for_each_operand_mut(&mut body.operands, inst, |v| {
                        let callee_slot = op == Opcode::Call && {
                            let old = position;
                            position = position.wrapping_add(1);
                            old == 0
                        };
                        if v.is(ValueKind::Temp)
                            && v.index == c.0
                            && !(callee_slot && value.is_literal())
                        {
                            *v = value;
                        }
                        Ok::<(), BadAlloc>(())
                    });
                    crate::compat::cpp_try!(called);
                    i = body.instructions[i as usize].next;
                }
            }
        }
        crate::compat::cpp_try!((self.simplify_)(
            self.program_,
            self.stats_,
            self.unrolled_size_,
            self.nounwind_,
            copy,
        ));
        let folded = shape_of::<false>(self.program_, copy, self.nounwind_, None);
        let folded = crate::compat::cpp_try!(folded);
        let cap = if hint { kFoldedHintCap } else { kFoldedCap };
        let usable = !folded.eh && !folded.r#unsafe && folded.size <= cap;
        if !usable {
            self.release(copy);
            self.folded_failures_[g as usize] = self.folded_failures_[g as usize].wrapping_add(1);
        }
        let entry = FoldedEntry {
            next: self.folded_first_[g as usize],
            first: first as u32,
            count: (self.folded_constants_.len() - first) as u32,
            copy: if usable { copy } else { kNoId },
            size: folded.size,
            unwinds: folded.unwinds,
        };
        self.folded_first_[g as usize] = self.folded_entries_.len() as u32;
        crate::compat::cpp_try!(vector::push(&mut self.folded_entries_, entry));
        if !usable
            || u64::from(folded.size) > self.folded_budget_
            || (handler_code && folded.unwinds)
        {
            return Ok(kNoId);
        }
        self.folded_budget_ = self.folded_budget_.wrapping_sub(u64::from(folded.size));
        Ok(copy)
    }
    // The wave is over: its folded copies have gone inline wherever a call
    // took one, and none is called.
    fn release_folded_copies(&mut self) {
        for k in 0..self.folded_entries_.len() {
            let copy = self.folded_entries_[k].copy;
            if copy != kNoId {
                self.release(copy);
            }
        }
        self.folded_entries_.clear();
        self.folded_constants_.clear();
    }
    // Classify terminal paths and predicted rare edges in the frozen order.
    fn cold_paths(
        &self,
        body: &FunctionBody,
        cfg: &Cfg,
        count: usize,
    ) -> Result<Vec<u8>, BadAlloc> {
        let mut cold = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut cold, count, 0u8));
        if self.options_.level < 2 || count == 0 {
            return Ok(cold);
        }
        let Some(&entry_raw) = body.layout.first() else {
            return Ok(cold);
        };
        IndexSpace::with2(count, body.instructions.len(), |blks, insts| {
            let blocks = blks.slice(&body.blocks);
            let instrs = insts.slice(&body.instructions);
            let rpo = cfg.rpo.bind(blks);
            let rpo_index = blks.slice(&cfg.rpo_index);
            let succs = cfg.succ.bind(blks, blks);
            let preds = cfg.pred.bind(blks, blks);
            let entry = blks.expect(entry_raw);
            let mut cold_d = blks.slice_mut(&mut cold);
            for (r_idx, &b) in rpo.iter().enumerate().rev() {
                let r = r_idx as u32;
                let mut ends = false;
                let mut i = blocks[b].first;
                while !ends {
                    let Some(id) = insts.next_link(i) else {
                        break;
                    };
                    let inst = &instrs[id];
                    ends = self.program_.rare_call(inst) || inst.op == Opcode::Unreachable;
                    i = inst.next;
                }
                let s_row = succs.row(b);
                let mut all = !s_row.is_empty();
                for &s in s_row {
                    all = all && cold_d[s] != 0 && rpo_index[s] > r;
                }
                cold_d[b] = u8::from((ends || all) && b != entry);
            }
            if !self.source_required_ {
                for &b in rpo {
                    if b == entry {
                        continue;
                    }
                    let p_row = preds.row(b);
                    let rb = rpo_index[b];
                    let mut inherited = !p_row.is_empty();
                    for &p in p_row {
                        if cold_d[p] == 0 || rpo_index[p] >= rb {
                            inherited = false;
                            break;
                        }
                    }
                    if inherited {
                        cold_d[b] = 1;
                    }
                    if p_row.len() != 1 {
                        continue;
                    }
                    let from = p_row[0];
                    let Some(last) = insts.next_link(blocks[from].last) else {
                        continue;
                    };
                    let branch = &instrs[last];
                    if branch.op != Opcode::Branch || branch.ops[1].index == branch.ops[2].index {
                        continue;
                    }
                    let prediction = BranchPrediction(branch.sub);
                    if (prediction == BranchPrediction::Unlikely && branch.ops[1].index == b.raw())
                        || (prediction == BranchPrediction::Likely
                            && branch.ops[2].index == b.raw())
                    {
                        cold_d[b] = 1;
                    }
                }
            }
        });
        Ok(cold)
    }

    fn prepare_recursion(&mut self, body: &FunctionBody, caller: SymbolId) -> Result<(), BadAlloc> {
        self.original_.reset(None);
        self.original_count_ = 0;
        self.recursive_budget_ = 0;
        self.recursive_depth_ = 0;
        let shape = &self.shapes_[self.caller_ as usize];
        if self.wave_ != InlineWave::Late
            || self.options_.level < 2
            || self.options_.minimize_size
            || self.graph_.recursive[self.caller_ as usize] == 0
            || shape.eh
            || shape.r#unsafe
            || shape.size > kRecursiveCap
            || (self.program_.symbols[caller as usize].metadata.facts.flags & SF_NO_INLINE.0) != 0
        {
            return Ok(());
        }
        let self_calls = u64::from(shape.self_calls);
        let chain = shape.r#loop && self_calls == 1;
        let chain_depth = if chain
            && self.options_.level >= 3
            && is_aarch64(self.program_.target)
            && read_only_recursive_chain(self.program_, body, caller)
        {
            kAArch64RecursiveChainDepth
        } else {
            kRecursiveChainDepth
        };
        let depth_cap = if chain { chain_depth } else { kRecursiveDepth };
        let (mut copies, mut level) = (0u64, 1u64);
        for d in 1..=depth_cap {
            if !(chain || (self_calls >= u64::from(kRecursiveTreeCalls) && !shape.r#loop)) {
                break;
            }
            level = level.wrapping_mul(self_calls);
            copies = copies.wrapping_add(level);
            if copies.wrapping_mul(u64::from(shape.size)) > u64::from(kRecursiveTotal) {
                break;
            }
            self.recursive_depth_ = d;
        }
        if self.recursive_depth_ != 0 {
            self.original_
                .reset(Some(crate::compat::cpp_try!(copy_body(body))));
            self.original_count_ = shape.size;
            self.recursive_budget_ = kRecursiveTotal;
        }
        Ok(())
    }

    fn process(&mut self, caller: SymbolId) -> Result<bool, BadAlloc> {
        self.caller_ = self.graph_.index_of[caller as usize];
        self.caller_cfg_changed_ = false;
        // The existing cold-call scan also tells us whether any direct
        // target permits inlining. Cold calls still need branch prediction.
        let mut cold_callee = false;
        if !self.source_required_ {
            let f = self.caller_ as usize;
            let start = self.graph_.callee_first[f] as usize;
            let end = self.graph_.callee_first[f + 1] as usize;
            let mut candidate = false;
            for &g in &self.graph_.callees[start..end] {
                let symbol = self.graph_.functions[g as usize];
                let flags = self.program_.symbols[symbol as usize].metadata.facts.flags;
                if flags & SF_COLD.0 != 0 {
                    cold_callee = true;
                    break;
                }
                candidate |= flags & SF_NO_INLINE.0 == 0;
            }
            if !candidate && !cold_callee {
                return Ok(false);
            }
        }
        self.caller_loop_ = self.shapes_[self.caller_ as usize].r#loop;
        let default_budget = if self.options_.limits.caller_budget != 0 {
            self.options_.limits.caller_budget
        } else {
            kCallerBudget
        };
        self.budget_ = u64::from(default_budget);
        self.outside_loop_budget_ = u64::from(kOutsideLoopBudget.wrapping_mul(
            if self.options_.level >= 3 {
                kOutsideLoopO3Scale
            } else {
                1
            },
        ));
        self.once_budget_ = u64::from(if self.options_.limits.once_caller_budget != 0 {
            self.options_.limits.once_caller_budget
        } else {
            kOnceCallerBudget.wrapping_mul(if self.options_.level >= 2 {
                kOnceO2Scale
            } else {
                1
            })
        });
        self.folded_budget_ = u64::from(kFoldedCallerBudget);
        let caller_detail = self.program_.symbols[caller as usize].detail as usize;
        let owner = mem::take(&mut self.program_.functions[caller_detail].body);
        let mut guard = RestoreRunnerBody {
            runner: self,
            detail: caller_detail,
            owner,
        };
        let (mut handler, mut work, mut cold, mut in_loop, nests, mut layout_next, policy_blocks) =
            crate::compat::cpp_try!(PROCESS_CFG.with(|cell| -> Result<_, BadAlloc> {
                let mut scratch = cell.borrow_mut();
                let cfg = get_cfg_slot(&mut scratch, 2);
                let runner = &mut *guard.runner;
                let body = guard
                    .owner
                    .get_mut()
                    .expect("a call graph function has a body");
                if !runner.source_required_ {
                    crate::compat::cpp_try!(build_cfg_light(runner.program_, body, cfg));
                }
                if !runner.source_required_ && runner.caller_loop_ {
                    crate::compat::cpp_try!(complete_cfg(cfg));
                }
                if cold_callee {
                    predict_cold_calls(runner.program_, body, cfg);
                }
                let policy_blocks = if runner.source_required_ {
                    0
                } else {
                    body.blocks.len()
                };
                let handler = crate::compat::cpp_try!(handler_paths(cfg, policy_blocks));
                let mut work = Vec::new();
                let cold = crate::compat::cpp_try!(runner.cold_paths(body, cfg, policy_blocks));
                let mut in_loop = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut in_loop, policy_blocks, 0u8));
                if runner.caller_loop_ {
                    let mut forest = LoopForest::default();
                    crate::compat::cpp_try!(find_loops(body, cfg, &mut forest));
                    for &b in &cfg.rpo {
                        let r#loop = forest.innermost[b as usize];
                        in_loop[b as usize] = if r#loop == kNoId {
                            0
                        } else if forest.loops[r#loop as usize].parent == kNoId {
                            1
                        } else {
                            2
                        };
                    }
                }
                let nests = !runner.source_required_
                    && runner.options_.level >= 3
                    && !runner.options_.minimize_size;
                crate::compat::cpp_try!(vector::assign(&mut work, body.layout.len(), kNoId,));
                for (to, from) in work.iter_mut().zip(body.layout.iter().rev()) {
                    *to = *from;
                }
                let mut layout_next = Vec::new();
                crate::compat::cpp_try!(vector::assign(
                    &mut layout_next,
                    if runner.source_required_ {
                        0
                    } else {
                        body.blocks.len()
                    },
                    kNoId,
                ));
                if !runner.source_required_ {
                    for pair in body.layout.windows(2) {
                        layout_next[pair[0] as usize] = pair[1];
                    }
                }
                crate::compat::cpp_try!(runner.prepare_recursion(body, caller));
                Ok((
                    handler,
                    work,
                    cold,
                    in_loop,
                    nests,
                    layout_next,
                    policy_blocks,
                ))
            }));
        let mut repl: Vec<Value> = Vec::new();
        let mut changed = false;
        let mut depth = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut depth, policy_blocks, 0u8));
        // Instruction IDs track the copy level of revisited nested sites.
        let mut copied = Vec::new();
        let caller_flags = guard.runner.program_.symbols[caller as usize]
            .metadata
            .facts
            .flags;
        while let Some(b) = work.pop() {
            let (b_cold, b_in_loop, b_handler, b_depth) = if guard.runner.source_required_ {
                (0u8, 0u8, 0u8, 0u8)
            } else {
                (
                    cold[b as usize],
                    in_loop[b as usize],
                    handler[b as usize],
                    depth[b as usize],
                )
            };
            let mut prev = kNoId;
            let mut i = guard
                .owner
                .get()
                .expect("a call graph function has a body")
                .blocks[b as usize]
                .first;
            while i != kNoId {
                let Some((mut next, callee)) = ({
                    let body = guard.owner.get().expect("a call graph function has a body");
                    let instructions = InstructionWindow::new(body);
                    let mut found = None;
                    while let Some(inst) = instructions.link(i) {
                        if inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Symbol) {
                            found = Some((inst.next, inst.ops[0].index));
                            break;
                        }
                        prev = i;
                        i = inst.next;
                    }
                    found
                }) else {
                    break;
                };
                let before_call = prev;
                prev = i;
                let split = Self::inline_site(
                    &mut guard,
                    InlineSite {
                        caller,
                        caller_flags,
                        callee,
                        b,
                        i,
                        b_cold,
                        b_in_loop,
                        b_handler,
                        b_depth,
                        nests,
                    },
                    InlineWork {
                        work: &mut work,
                        handler: &mut handler,
                        cold: &mut cold,
                        in_loop: &mut in_loop,
                        depth: &mut depth,
                        copied: &mut copied,
                        layout_next: &mut layout_next,
                        repl: &mut repl,
                        changed: &mut changed,
                        prev: &mut prev,
                        next: &mut next,
                    },
                    before_call,
                )?;
                if split {
                    break;
                }
                i = next;
            }
        }
        if !changed {
            return Ok(false);
        }
        if !guard.runner.source_required_ || guard.runner.caller_cfg_changed_ {
            let body = guard
                .owner
                .get_mut()
                .expect("a call graph function has a body");
            crate::compat::cpp_try!(guard.runner.settle(body, &layout_next, &repl));
        }
        Ok(true)
    }

    fn finish_inline(
        guard: &mut RestoreRunnerBody<'_, 'a, F>,
        site: InlineSite,
        state: InlineWork<'_>,
        plan: &InlinePlan,
        expansion: InlineExpansion,
    ) -> Result<bool, BadAlloc> {
        let InlineSite {
            callee,
            b,
            b_cold,
            b_in_loop,
            b_handler,
            b_depth,
            ..
        } = site;
        let InlineWork {
            work,
            handler,
            cold,
            in_loop,
            depth,
            copied,
            changed,
            prev,
            next,
            ..
        } = state;
        let InlinePlan {
            before_call,
            g,
            charge,
            once,
            level,
            copied_site,
            copy,
            partly,
            fully,
            ..
        } = *plan;
        let InlineExpansion {
            before,
            held,
            body_blocks_len,
            body_insts_len,
            again,
            tail,
            size,
            r#loop,
        } = expansion;
        if again {
            crate::compat::cpp_try!(vector::resize(copied, held, 0));
            crate::compat::cpp_try!(vector::resize(
                copied,
                body_insts_len,
                level.wrapping_add(1),
            ));
        }
        if !guard.runner.source_required_ {
            crate::compat::cpp_try!(vector::resize(handler, body_blocks_len, b_handler));
            crate::compat::cpp_try!(vector::resize(in_loop, body_blocks_len, b_in_loop));
            crate::compat::cpp_try!(vector::resize(cold, body_blocks_len, b_cold));
            let d = b_depth.wrapping_add(1);
            crate::compat::cpp_try!(vector::resize(depth, body_blocks_len, d));
            if body_blocks_len != before {
                depth[before] = b_depth;
            }
        }
        if once {
            guard.runner.once_budget_ = guard.runner.once_budget_.saturating_sub(u64::from(charge));
            guard.runner.budgets_.once_unit = guard
                .runner
                .budgets_
                .once_unit
                .wrapping_sub(u64::from(charge));
        } else {
            guard.runner.budget_ = if guard.runner.budget_ >= u64::from(charge) {
                guard.runner.budget_ - u64::from(charge)
            } else {
                0
            };
        }
        if fully {
            guard.runner.recursive_budget_ = guard
                .runner
                .recursive_budget_
                .wrapping_sub(guard.runner.original_count_);
        } else if !partly && !copied_site {
            guard.runner.graph_.calls_in[g as usize] =
                guard.runner.graph_.calls_in[g as usize].wrapping_sub(1);
        }
        guard.runner.caller_loop_ = guard.runner.caller_loop_ || r#loop;
        if !partly
            && copy == kNoId
            && (callee as usize) < guard.runner.unrolled_size_.len()
            && guard.runner.unrolled_size_[callee as usize] != 0
        {
            let into = guard.runner.graph_.functions[guard.runner.caller_ as usize];
            if guard.runner.unrolled_size_.len() <= into as usize {
                crate::compat::cpp_try!(vector::resize(
                    guard.runner.unrolled_size_,
                    guard.runner.program_.symbols.len(),
                    0
                ));
            }
            guard.runner.unrolled_size_[into as usize] = guard.runner.unrolled_size_[into as usize]
                .wrapping_add(guard.runner.unrolled_size_[callee as usize]);
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            guard.runner.stats_.calls_inlined = guard.runner.stats_.calls_inlined.wrapping_add(1);
            guard.runner.stats_.inlined_instructions =
                guard.runner.stats_.inlined_instructions.wrapping_add(size);
        }
        #[cfg(feature = "telemetry-off")]
        {
            guard.runner.stats_.calls_inlined.pre_increment();
            guard.runner.stats_.inlined_instructions.add_value(size);
        }
        *changed = true;
        if body_blocks_len == before {
            *prev = if again { before_call } else { tail };
            if again {
                let body = guard.owner.get().expect("a call graph function has a body");
                *next = if before_call == kNoId {
                    body.blocks[b as usize].first
                } else {
                    body.instructions[before_call as usize].next
                };
            }
            return Ok(false);
        }
        guard.runner.caller_cfg_changed_ = true;
        crate::compat::cpp_try!(vector::push(work, before as BlockId,));
        if fully || again {
            for k in (before + 1..body_blocks_len).rev() {
                crate::compat::cpp_try!(vector::push(work, k as BlockId,));
            }
        }
        Ok(true)
    }

    fn inline_site(
        guard: &mut RestoreRunnerBody<'_, 'a, F>,
        site: InlineSite,
        state: InlineWork<'_>,
        before_call: InstId,
    ) -> Result<bool, BadAlloc> {
        let Some(plan) = Self::plan_inline(guard, site, &state, before_call)? else {
            return Ok(false);
        };
        let InlineSite {
            caller,
            callee,
            b,
            i,
            b_handler,
            b_in_loop,
            ..
        } = site;
        let InlinePlan {
            before_call,
            callee_flags,
            g,
            once,
            nest_site,
            level,
            copied_site,
            copy,
            ref partial,
            partly,
            fully,
            ..
        } = plan;
        let source = if copy != kNoId { copy } else { callee };
        let callee_shape = &guard.runner.shapes_[g as usize];
        let mut snapshot = NullableOwned::default();
        let (before, held, free_leaf, folds_result, devirt) = {
            let body = guard.owner.get().expect("a call graph function has a body");
            if partly && g == guard.runner.caller_ && guard.runner.original_.is_null() {
                snapshot.reset(Some(crate::compat::cpp_try!(copy_body(body))));
            }
            let call_inst = &body.instructions[i as usize];
            let free_leaf =
                !partly && copy == kNoId && guard.runner.non_growing(body, callee_shape, call_inst);
            let folds_result = call_inst.result != kNoId
                && callee_shape.constant_result
                && (callee as usize) < guard.runner.original_size_.len()
                && guard.runner.original_size_[callee as usize] != 0
                && guard.runner.original_size_[callee as usize] <= kWrapperCap;
            let devirt = !partly
                && copy == kNoId
                && guard.runner.devirtualizes(body, callee_shape, call_inst);
            (
                body.blocks.len(),
                body.instructions.len(),
                free_leaf,
                folds_result,
                devirt,
            )
        };
        let size = if copy != kNoId {
            let kb = guard.runner.inline_source(g, source, &snapshot);
            instruction_count(kb)
        } else {
            u64::from(if partly {
                partial.size
            } else {
                callee_shape.size
            })
        };
        let forced = copy == kNoId && (callee_flags & SF_FORCE_INLINE.0) != 0;
        let outside_loop = guard.runner.options_.level >= 2
            && guard.runner.options_.limits.caller_budget == 0
            && !guard.runner.source_required_
            && !once
            && !forced
            && !free_leaf
            && !folds_result
            && !devirt
            && copy == kNoId
            && !fully
            && !guard.runner.arm_fast_return(callee, callee_shape)
            && callee_shape.size > kWrapperCap
            && callee_shape.hot_call
            && guard.runner.shapes_[guard.runner.caller_ as usize].size >= kSettledSize
            && b_in_loop == 0
            && b_handler == 0;
        if outside_loop && size > guard.runner.outside_loop_budget_ {
            return Ok(false);
        }
        let callee_loop = callee_shape.r#loop;
        let unit = if forced {
            &mut guard.runner.budgets_.force_unit
        } else if copied_site {
            &mut guard.runner.budgets_.nest_unit
        } else {
            &mut guard.runner.budgets_.growth_unit
        };
        if !once && !free_leaf && size > *unit {
            return Ok(false);
        }
        if !once && !free_leaf {
            *unit = unit.wrapping_sub(size);
        }
        if outside_loop {
            guard.runner.outside_loop_budget_ =
                guard.runner.outside_loop_budget_.wrapping_sub(size);
        }
        let r#loop = if copy != kNoId {
            crate::compat::cpp_try!(shape_of::<false>(
                guard.runner.program_,
                copy,
                guard.runner.nounwind_,
                None,
            ))
            .r#loop
        } else {
            callee_loop
        };
        let again = nest_site
            && !partly
            && copy == kNoId
            && guard.runner.original_.is_null()
            && guard.runner.graph_.recursive[g as usize] == 0
            && u32::from(level) < kNestLevels;
        let mut tail = kNoId;
        let (body_insts_len, body_blocks_len) = {
            let body = guard
                .owner
                .get_mut()
                .expect("a call graph function has a body");
            let kb = guard.runner.inline_source(g, source, &snapshot);
            if !guard.runner.source_required_
                || !crate::compat::cpp_try!(inline_return(body, b, before_call, i, kb, &mut tail,))
            {
                tail = crate::compat::cpp_try!(clone_call(
                    (guard.runner.program_, caller, source),
                    body,
                    (b, before_call, i),
                    kb,
                    state.layout_next,
                    state.repl,
                    (
                        if partly { Some(partial) } else { None },
                        guard.runner.source_required_ || !fully
                    ),
                ));
            }
            (body.instructions.len(), body.blocks.len())
        };

        Self::finish_inline(
            guard,
            site,
            state,
            &plan,
            InlineExpansion {
                before,
                held,
                body_blocks_len,
                body_insts_len,
                again,
                tail,
                size,
                r#loop,
            },
        )
    }

    fn inline_source<'s>(
        &'s self,
        g: u32,
        source: SymbolId,
        snapshot: &'s NullableOwned<FunctionBody>,
    ) -> &'s FunctionBody {
        if g == self.caller_ && !self.original_.is_null() {
            self.original_.get().expect("original snapshot")
        } else if !snapshot.is_null() {
            snapshot.get().expect("partial snapshot")
        } else {
            self.program_.functions[self.program_.symbols[source as usize].detail as usize]
                .body
                .get()
                .expect("a callee has a body")
        }
    }

    fn plan_inline(
        guard: &mut RestoreRunnerBody<'_, 'a, F>,
        site: InlineSite,
        state: &InlineWork<'_>,
        mut before_call: InstId,
    ) -> Result<Option<InlinePlan>, BadAlloc> {
        let InlineSite {
            caller,
            caller_flags,
            callee,
            b,
            i,
            b_cold,
            b_in_loop,
            b_handler,
            b_depth,
            nests,
        } = site;
        let changed = *state.changed;
        let copied = &*state.copied;
        let repl = &*state.repl;
        let layout_next = &*state.layout_next;
        if !repl.is_empty() {
            let body = guard
                .owner
                .get_mut()
                .expect("a call graph function has a body");
            let inst = &mut body.instructions[i as usize];
            let Ok(()) = for_each_operand_mut(&mut body.operands, inst, |v| {
                while (*v).is(ValueKind::Temp)
                    && (v.index as usize) < repl.len()
                    && !repl[v.index as usize].is(ValueKind::None)
                {
                    *v = repl[v.index as usize];
                }
                Ok::<(), std::convert::Infallible>(())
            });
        }
        let callee_flags = guard.runner.program_.symbols[callee as usize]
            .metadata
            .facts
            .flags;
        if (guard.runner.source_required_ || !guard.runner.options_.optional_inlining)
            && (callee_flags & SF_FORCE_INLINE.0) == 0
        {
            return Ok(None);
        }
        if guard.runner.source_required_ {
            let body = guard
                .owner
                .get_mut()
                .expect("a call graph function has a body");
            crate::compat::cpp_try!(super::optimizer_cpp::materialize_call_arguments(
                guard.runner.program_,
                body,
                b,
                &mut before_call,
                i,
            ));
        }
        let g = guard.runner.graph_.function_of(callee);
        if g == kNoId {
            return Ok(None);
        }
        let callee_shape = &guard.runner.shapes_[g as usize];
        let mut charge = 0;
        let mut once = false;
        let (cold_site, nest_site, level, copied_site, admitted) = {
            let body = guard.owner.get().expect("a call graph function has a body");
            let call_inst = &body.instructions[i as usize];
            if !guard.runner.compatible(body, call_inst, callee) {
                return Ok(None);
            }
            let cold_site = !guard.runner.source_required_
                && b_cold != 0
                && callee_shape.size > kTrivialLeaf
                && !guard.runner.non_growing(body, callee_shape, call_inst)
                && !guard.runner.pins_slot(body, callee_shape, call_inst)
                && !guard
                    .runner
                    .hinted_slot_result(body, callee, callee_shape, call_inst)
                && (callee_flags & SF_FORCE_INLINE.0) == 0;
            let nest_site = nests && b_in_loop >= 2;
            let level = copied.get(i as usize).copied().unwrap_or(0u8);
            let copied_site = level != 0;
            let admitted = !cold_site
                && crate::compat::cpp_try!(guard.runner.admit(
                    body,
                    g,
                    call_inst,
                    (
                        !guard.runner.source_required_ && b_handler != 0,
                        !guard.runner.source_required_ && b_in_loop != 0
                    ),
                    &mut charge,
                    &mut once,
                ));
            (cold_site, nest_site, level, copied_site, admitted)
        };
        if admitted && once && copied_site {
            return Ok(None);
        }
        let mut copy = kNoId;
        let mut partial = PartialCut::default();
        let (mut partly, mut fully) = (false, false);
        if !admitted {
            if guard.runner.source_required_
                || guard.runner.cold_call(caller_flags, callee_flags)
                || (guard.runner.options_.level >= 3 && cold_site)
            {
                return Ok(None);
            }
            if guard.runner.wave_ == InlineWave::Late
                && g == guard.runner.caller_
                && !guard.runner.original_.is_null()
                && u32::from(b_depth) < guard.runner.recursive_depth_
                && guard.runner.original_count_ <= guard.runner.recursive_budget_
                && u64::from(guard.runner.original_count_) <= guard.runner.budget_
                && !(b_handler != 0 && callee_shape.unwinds)
            {
                fully = true;
                charge = guard.runner.original_count_;
            } else {
                if guard.runner.wave_ == InlineWave::Late
                    && g == guard.runner.caller_
                    && guard.runner.original_.is_null()
                    && changed
                {
                    let body = guard
                        .owner
                        .get_mut()
                        .expect("a call graph function has a body");
                    crate::compat::cpp_try!(guard.runner.settle(body, layout_next, repl,));
                }
                let body = guard.owner.get().expect("a call graph function has a body");
                let skip_giant_partial = guard.runner.options_.level >= 3
                    && b_in_loop == 0
                    && !is_wasm(guard.runner.program_.target)
                    && guard.runner.options_.limits.caller_budget == 0
                    && callee_shape.calls > 0
                    && body.instructions.len() as u32 >= 2048;
                partly = guard.runner.wave_ == InlineWave::Late
                    && !skip_giant_partial
                    && crate::compat::cpp_try!(guard.runner.admit_partial(
                        g,
                        &body.instructions[i as usize],
                        (b_handler != 0, b_in_loop != 0),
                        &mut partial,
                        &mut charge,
                        if g == guard.runner.caller_ {
                            Some(guard.runner.original_.get().unwrap_or(body))
                        } else {
                            None
                        },
                    ));
            }
            if !partly
                && !fully
                && guard.runner.wave_ != InlineWave::Ordinary
                && guard.runner.options_.level < 2
            {
                return Ok(None);
            }
            if !partly && !fully {
                if guard.runner.options_.verify_passes && changed {
                    let body = guard
                        .owner
                        .get_mut()
                        .expect("a call graph function has a body");
                    crate::compat::cpp_try!(guard.runner.settle(body, layout_next, repl,));
                }
                // Copy the instruction and temporarily restore caller's body so
                // simplify_ inside folded_copy sees the intact program.
                let call = guard
                    .owner
                    .get()
                    .expect("a call graph function has a body")
                    .instructions[i as usize];
                guard.runner.program_.functions[guard.detail].body = mem::take(&mut guard.owner);
                let copy_result = guard.runner.folded_copy(caller, &call, g, b_handler != 0);
                guard.owner = mem::take(&mut guard.runner.program_.functions[guard.detail].body);
                copy = crate::compat::cpp_try!(copy_result);
                if copy == kNoId {
                    return Ok(None);
                }
                charge = 0;
            }
        }

        Ok(Some(InlinePlan {
            before_call,
            callee_flags,
            g,
            charge,
            once,
            nest_site,
            level,
            copied_site,
            copy,
            partial,
            partly,
            fully,
        }))
    }

    fn settle(
        &self,
        body: &mut FunctionBody,
        layout_next: &[BlockId],
        repl: &[Value],
    ) -> Result<(), BadAlloc> {
        let mut layout = Vec::new();
        crate::compat::cpp_try!(
            layout
                .try_reserve_exact(body.blocks.len())
                .map_err(|_| BadAlloc)
        );
        let mut b = if body.layout.is_empty() {
            kNoId
        } else {
            body.layout[0]
        };
        while b != kNoId {
            crate::compat::cpp_try!(vector::push(&mut layout, b));
            b = layout_next[b as usize];
        }
        mem::swap(&mut body.layout, &mut layout);
        if repl.is_empty() {
            return Ok(());
        }
        let resolve = |mut v: Value| {
            while v.is(ValueKind::Temp)
                && (v.index as usize) < repl.len()
                && !repl[v.index as usize].is(ValueKind::None)
            {
                v = repl[v.index as usize];
            }
            v
        };
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                let called = for_each_operand_mut(&mut body.operands, inst, |v| {
                    *v = resolve(*v);
                    Ok::<(), BadAlloc>(())
                });
                crate::compat::cpp_try!(called);
                i = inst.next;
            }
        }
        Ok(())
    }
    fn has_sites(&self, f: usize) -> bool {
        self.graph_.callee_first[f] != self.graph_.callee_first[f + 1]
    }

    #[inline]
    fn refresh_shape(&mut self, f: usize) -> Result<(), BadAlloc> {
        let symbol = self.graph_.functions[f];
        // A body that may have changed is folded afresh.
        if f < self.folded_first_.len() {
            self.folded_first_[f] = kNoId;
        }
        self.shapes_[f] = if self.source_required_ {
            shape_of::<true>(self.program_, symbol, self.nounwind_, None)?
        } else {
            // An isolated body cannot be a caller or a callee in this wave.
            // Keep address-taken targets because an indirect call may fold.
            if self.graph_.calls_in[f] == 0 && self.graph_.observed[f] == 0 && !self.has_sites(f) {
                return Ok(());
            }
            let graph = (self.graph_.recursive[f] != 0).then_some(&self.graph_);
            shape_of::<false>(self.program_, symbol, self.nounwind_, graph)?
        };
        Ok(())
    }

    fn run(&mut self) -> Result<(), BadAlloc> {
        if self.source_required_ {
            for at in 0..self.program_.order.len() {
                let symbol = self.program_.order[at];
                if self.program_.symbols[symbol as usize].kind == SymbolKind::FunctionDefinition
                    && (self.program_.symbols[symbol as usize].metadata.facts.flags
                        & SF_FORCE_INLINE.0)
                        != 0
                {
                    crate::compat::cpp_try!((self.simplify_)(
                        self.program_,
                        self.stats_,
                        self.unrolled_size_,
                        self.nounwind_,
                        symbol
                    ));
                }
            }
        }
        crate::compat::cpp_try!(build_call_graph(
            self.program_,
            &mut self.graph_,
            self.source_required_
        ));
        crate::compat::cpp_try!(vector::resize(
            &mut self.shapes_,
            self.graph_.functions.len(),
            Shape::default()
        ));
        if !self.source_required_ {
            crate::compat::cpp_try!(vector::assign(
                &mut self.folded_failures_,
                self.graph_.functions.len(),
                0
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut self.folded_first_,
                self.graph_.functions.len(),
                kNoId
            ));
        }
        for f in 0..self.graph_.functions.len() {
            if !self.source_required_ || self.graph_.calls_in[f] != 0 {
                self.refresh_shape(f)?;
            }
        }
        let ordinary = !self.source_required_ && self.wave_ == InlineWave::Ordinary;
        for at in 0..self.graph_.bottom_up.len() {
            let f = self.graph_.bottom_up[at] as usize;
            let caller = self.graph_.functions[f];
            let sites = self.has_sites(f);
            if !sites && !ordinary {
                continue;
            }
            if this_adjusting_thunk(self.program_, caller)
                && (!self.options_.inline_thunk_targets
                    || self.program_.signatures[self.program_.functions
                        [self.program_.symbols[caller as usize].detail as usize]
                        .signature as usize]
                        .boundary
                        .arity
                        == CAM_VARIADIC)
            {
                continue;
            }
            // Only callers with direct targets need a CFG and loop analysis.
            // The ordinary wave still simplifies leaves and infers readonly.
            let changed = sites && self.process(caller)?;
            if changed || ordinary {
                if !self.source_required_ || self.caller_cfg_changed_ {
                    crate::compat::cpp_try!((self.simplify_)(
                        self.program_,
                        self.stats_,
                        self.unrolled_size_,
                        self.nounwind_,
                        caller
                    ));
                }
                if !self.source_required_
                    || (self.program_.symbols[caller as usize].metadata.facts.flags
                        & SF_FORCE_INLINE.0)
                        != 0
                {
                    self.refresh_shape(f)?;
                }
                if !self.source_required_ {
                    crate::compat::cpp_try!(infer_optimized_readonly(self.program_, caller));
                }
            }
        }
        self.release_folded_copies();
        Ok(())
    }
}
fn addressed_slot(body: &FunctionBody, mut v: Value) -> u32 {
    for _step in 0..8 {
        if !v.is(ValueKind::Temp) {
            break;
        }
        if v.index < body.parameter_count || body.temps[v.index as usize].def == kNoId {
            return kNoId;
        }
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        if def.op == Opcode::Addr && def.ops[0].is(ValueKind::Slot) {
            return def.ops[0].index;
        }
        if def.op != Opcode::Index && !(def.op == Opcode::Copy && def.r#type.is_pointer()) {
            return kNoId;
        }
        v = def.ops[0];
    }
    kNoId
}
fn constant_argument(
    program: &Program,
    body: &FunctionBody,
    mut v: Value,
    out: &mut Value,
) -> bool {
    if v.is(ValueKind::Integer) {
        *out = v;
        return true;
    }
    if v.is(ValueKind::Temp)
        && v.index >= body.parameter_count
        && body.temps[v.index as usize].def != kNoId
        && body.instructions[body.temps[v.index as usize].def as usize].op == Opcode::Addr
    {
        v = body.instructions[body.temps[v.index as usize].def as usize].ops[0];
    }
    if !v.is(ValueKind::Symbol) {
        return false;
    }
    let symbol = &program.symbols[v.index as usize];
    if symbol.kind != SymbolKind::GlobalDefinition
        || symbol.metadata.facts.storage != GSM_READONLY
        || (symbol.metadata.facts.flags & SF_REPLACEABLE.0) != 0
    {
        return false;
    }
    *out = v;
    true
}

pub fn run_inline_wave(
    program: &mut Program,
    options: &OptimizerOptions,
    stats: &mut OptimizerStats,
    wave: InlineWave,
    budgets: &mut InlineBudgets,
    (original_size, unrolled_size): (&[u32], &mut Vec<u32>),
    (nounwind, simplify): (
        &mut Vec<u8>,
        impl FnMut(
            &mut Program,
            &mut OptimizerStats,
            &mut Vec<u32>,
            &mut Vec<u8>,
            SymbolId,
        ) -> Result<(), BadAlloc>,
    ),
) -> Result<(), BadAlloc> {
    let mut runner = InlineWaveRunner::new(
        program,
        options,
        stats,
        wave,
        budgets,
        (original_size, unrolled_size),
        (nounwind, simplify, false),
    );
    runner.run()
}

pub fn run_source_inline_wave(
    program: &mut Program,
    simplify: impl FnMut(
        &mut Program,
        &mut OptimizerStats,
        &mut Vec<u32>,
        &mut Vec<u8>,
        SymbolId,
    ) -> Result<(), BadAlloc>,
) -> Result<(), BadAlloc> {
    let defaults = OptimizerOptions::default();
    let options = OptimizerOptions {
        level: 0,
        ..defaults
    };
    let mut stats = OptimizerStats::default();
    let defaults = InlineBudgets::default();
    let mut budgets = InlineBudgets {
        force_unit: u64::MAX,
        ..defaults
    };
    let original = Vec::new();
    let mut unrolled = Vec::new();
    let mut nounwind = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut nounwind, program.symbols.len(), 0u8));
    let mut runner = InlineWaveRunner::new(
        program,
        &options,
        &mut stats,
        InlineWave::Ordinary,
        &mut budgets,
        (&original, &mut unrolled),
        (&mut nounwind, simplify, true),
    );
    runner.run()
}

#[path = "expansion/call_expansion.rs"]
mod call_expansion;
#[path = "expansion/slot_cost.rs"]
mod slot_cost;
use call_expansion::{
    clone_call, handler_paths, inline_return, partial_cut, predict_cold_calls,
    read_only_recursive_chain, shape_of,
};
