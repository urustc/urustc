use super::function_ir_h::*;
use super::ir_symbol_model_h::SBM_INTERNAL;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{ContextBody, FunctionContext, PassFunction};
use super::scalar_fold_h::*;
use crate::compat::indexed::{
    BoundCsr, BoundedVec, DenseSlice, DenseSliceMut, IndexSpace, ValidIdx, VerifiedCsr,
};
use crate::compat::{BadAlloc, sequence, vector};
use std::mem::MaybeUninit;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lattice {
    Top,
    Constant,
    Bottom,
}
use Lattice::{Bottom as L_BOTTOM, Constant as L_CONSTANT, Top as L_TOP};
// Only a guarded source write makes a Constant observable. Initialized stand-ins
// replace C++ indeterminate locals and vector scalar bytes without reading them.
const EMPTY: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};
fn operand_type(inst: &Instruction) -> Type {
    if inst.op == Opcode::Convert {
        convert_source_type(inst)
    } else {
        inst.r#type
    }
}
#[derive(Default)]
struct Pool {
    // Use Rust field destruction to release scratch in the original order.
    temp_work: Vec<TempId>,
    block_work: Vec<BlockId>,
    label_slot: Vec<u32>,
    slot_inputs: Vec<u32>,
    slot_input_first: Vec<u32>,
    phis: Vec<u32>,
    phi_first: Vec<u32>,
    user_operand: Vec<u32>,
    users: Vec<u32>,
    user_first: Vec<u32>,
    succ_slot: Vec<u32>,
    value: Vec<Constant>,
    edge: Vec<u8>,
    executable: Vec<u8>,
    lattice: Vec<Lattice>,
}
// The source's reference members: the context, whose loan reaches the body
// (c.body), whose graph is c.cfg and whose block table is c.block_of. The
// solver tables below are sized in run and index_phis from the dense IR and
// Cfg extents that index them.
struct Propagator<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    work: PropagatorWork,
}
#[derive(Default)]
struct PropagatorWork {
    // Use Rust field destruction to release scratch in the original order.
    temp_work: Vec<TempId>,
    block_work: Vec<BlockId>,
    label_slot: Vec<u32>,
    slot_inputs: Vec<u32>,
    slot_input_first: Vec<u32>,
    phis: Vec<u32>,
    phi_first: Vec<u32>,
    user_operand: Vec<u32>,
    users: Vec<u32>,
    user_first: Vec<u32>,
    succ_slot: Vec<u32>,
    edge: Vec<u8>,
    executable: Vec<u8>,
    phis_present: bool,
    waiting: bool,
    value: Vec<Constant>,
    lattice: Vec<Lattice>,
}
impl<'ctx> ContextBody<'ctx> for Propagator<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}
impl<'a, 'ctx> Propagator<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            work: PropagatorWork::default(),
        }
    }
    fn exchange(&mut self, pool: &mut Pool) {
        vector::swap(&mut self.work.lattice, &mut pool.lattice);
        vector::swap(&mut self.work.executable, &mut pool.executable);
        vector::swap(&mut self.work.edge, &mut pool.edge);
        vector::swap(&mut self.work.value, &mut pool.value);
        vector::swap(&mut self.work.succ_slot, &mut pool.succ_slot);
        vector::swap(&mut self.work.user_first, &mut pool.user_first);
        vector::swap(&mut self.work.users, &mut pool.users);
        vector::swap(&mut self.work.user_operand, &mut pool.user_operand);
        vector::swap(&mut self.work.phi_first, &mut pool.phi_first);
        vector::swap(&mut self.work.phis, &mut pool.phis);
        vector::swap(&mut self.work.slot_input_first, &mut pool.slot_input_first);
        vector::swap(&mut self.work.slot_inputs, &mut pool.slot_inputs);
        vector::swap(&mut self.work.label_slot, &mut pool.label_slot);
        vector::swap(&mut self.work.block_work, &mut pool.block_work);
        vector::swap(&mut self.work.temp_work, &mut pool.temp_work);
    }
}

// The source leaves `out` indeterminate on failure: write it
// only then, and return that borrow to prove the result is initialized.
fn readonly_global<'out>(
    c: &FunctionContext,
    inst: &Instruction,
    out: &'out mut MaybeUninit<Constant>,
) -> Option<&'out Constant> {
    if inst.flags & IF_VOLATILE.0 != 0 || !inst.ops[0].is(ValueKind::Symbol) {
        return None;
    }
    let program = c.program();
    let symbol = &program.symbols[inst.ops[0].index as usize];
    let unwritten = c.unwritten().map(|v| v.as_slice());
    if !constant_contents(program, inst.ops[0].index, unwritten)
        || symbol.metadata.facts.binding != SBM_INTERNAL
    {
        return None;
    }
    let global = &program.globals[symbol.detail as usize];
    if !global.typed
        || global.r#type != inst.r#type
        || !inst.r#type.is_integer()
        || inst.r#type.kind() == TypeKind::I128
    {
        return None;
    }
    if global.init == GlobalInit::Zero {
        let zero = Literal { low: 0, high: 0 };
        return Some(out.write(integer_constant(inst.r#type, zero)));
    }
    if global.init != GlobalInit::Constant || global.constant.kind != ValueKind::Integer {
        return None;
    }
    Some(out.write(integer_constant(inst.r#type, global.constant.bits)))
}

// Whether a value of the body can be constant at all. The solver derives every
// constant from others. So the first one needs an operation on literals alone,
// a constant global or a phi that a literal enters. Other bodies need no solver.
fn has_constant_seed(c: &FunctionContext) -> bool {
    let body = &*c.body;
    let mut global = MaybeUninit::<Constant>::uninit();
    body.layout.iter().any(|&b| {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = body.instructions.get(i as usize) {
            let [x, y, z] = inst.ops;
            let seed = match inst.op {
                Opcode::Const | Opcode::Copy | Opcode::Unary | Opcode::Convert => x.is_literal(),
                Opcode::Binary | Opcode::Compare => x.is_literal() && y.is_literal(),
                Opcode::Select => x.is_literal() && (y.is_literal() || z.is_literal()),
                Opcode::Load => readonly_global(c, inst, &mut global).is_some(),
                Opcode::Phi => {
                    let first = inst.extra_first as usize;
                    body.operands[first..first + inst.extra_count as usize]
                        .iter()
                        .skip(1)
                        .step_by(2)
                        .any(|v| v.is_literal())
                }
                _ => false,
            };
            if seed {
                return true;
            }
            i = inst.next;
        }
        false
    })
}

// How far the solver is with a block. The sweep takes the blocks in reverse
// postorder, so it sees all edges into a block but the ones that close a loop.
const AHEAD: u8 = 0;
/// An executable edge enters the block and the sweep will come to it.
const REACHED: u8 = 1;
/// The sweep has passed the block without an edge into it.
const PASSED: u8 = 2;
const VISITED: u8 = 3;

// The worklists may change the lattice, edge marks and scratch queues,
// but cannot edit or move the graph. A demanded instruction can stay
// borrowed while its solver work runs, through its original successor read.
struct Solve<'solve, 'ctx, 'b, 'i, 't, 'se, 'pe> {
    c: &'solve FunctionContext<'ctx>,
    blks: IndexSpace<'b>,
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    pred_edges: IndexSpace<'pe>,
    blocks: DenseSlice<'b, 'solve, Block>,
    instructions: DenseSlice<'i, 'solve, Instruction>,
    temps: DenseSlice<'t, 'solve, Temp>,
    succ_csr: VerifiedCsr<'b, 'se, 'b, 'solve>,
    pred_csr: BoundCsr<'b, 'b, 'solve>,
    succ_slot: DenseSlice<'se, 'solve, u32>,
    phis_present: bool,
    phi_first: &'solve [u32],
    phis: &'solve [u32],
    slot_input_first: &'solve [u32],
    slot_inputs: &'solve [u32],
    label_slot: &'solve [u32],
    lattice: DenseSliceMut<'t, 'solve, Lattice>,
    value: DenseSliceMut<'t, 'solve, Constant>,
    executable: DenseSliceMut<'b, 'solve, u8>,
    edge: DenseSliceMut<'pe, 'solve, u8>,
    block_work: BoundedVec<'b, 'solve>,
    temp_work: BoundedVec<'t, 'solve>,
    /// An evaluation has met an operand that had no state yet.
    waiting: bool,
}
impl<'solve, 'b, 'i, 't, 'se, 'pe> Solve<'solve, '_, 'b, 'i, 't, 'se, 'pe> {
    #[inline(always)]
    fn state<'o>(
        &'o self,
        v: Value,
        out: &'o mut MaybeUninit<Constant>,
    ) -> (Lattice, Option<&'o Constant>) {
        if v.is_literal() {
            let c = out.write(Constant {
                kind: v.kind,
                float_kind: v.float_kind,
                bits: self.c.body.literals[v.index as usize],
            });
            return (L_CONSTANT, Some(c));
        }
        if !v.is(ValueKind::Temp) {
            return (L_BOTTOM, None);
        }
        let t = self.tmps.expect(v.index);
        let l = self.lattice[t];
        if l == L_CONSTANT {
            (L_CONSTANT, Some(&self.value[t]))
        } else {
            (l, None)
        }
    }
    #[inline(always)]
    fn lower(
        &mut self,
        temp: ValidIdx<'t>,
        mut to: Lattice,
        value: Option<&Constant>,
    ) -> Result<(), BadAlloc> {
        let from = self.lattice[temp];
        if to == from
            && (to != L_CONSTANT
                || same_constant(self.temps[temp].r#type, &self.value[temp], value.unwrap()))
        {
            return Ok(());
        }
        if from == L_BOTTOM {
            return Ok(());
        }
        if from == L_CONSTANT && to == L_CONSTANT {
            to = L_BOTTOM;
        }
        if to == L_TOP {
            return Ok(());
        }
        self.lattice[temp] = to;
        if to == L_CONSTANT {
            self.value[temp] = *value.unwrap();
        }
        // The block of a definition comes before the blocks of its uses. So
        // a first state has no reader yet, unless one has met no state.
        if from == L_CONSTANT || self.waiting {
            crate::compat::cpp_try!(self.temp_work.push(temp));
        }
        Ok(())
    }
    fn evaluate(&mut self, block: ValidIdx<'b>, inst: &Instruction) -> Result<(), BadAlloc> {
        if inst.op == Opcode::Phi {
            let hoisted = self.evaluate_phi(inst);
            crate::compat::cpp_try!(hoisted);
            return Ok(());
        }
        let Some(result_t) = self.tmps.next_link(inst.result) else {
            if is_terminator(inst.op) {
                let hoisted = self.evaluate_terminator(block, inst);
                crate::compat::cpp_try!(hoisted);
            }
            return Ok(());
        };
        // The source's a, b and r stay indeterminate until an operand
        // state or a fold writes them. Each operand stand-in is created
        // in the arm that reads it, and r only when a fold is attempted,
        // so the common unfolded instruction initializes nothing.
        let mut r = MaybeUninit::<Constant>::uninit();
        let mut a_slot = MaybeUninit::<Constant>::uninit();
        let mut b_slot = MaybeUninit::<Constant>::uninit();
        let la;
        let mut lb = L_CONSTANT;
        let folded = match inst.op {
            Opcode::Const | Opcode::Copy => {
                let (l, a) = self.state(inst.ops[0], &mut a_slot);
                la = l;
                if let Some(a) = a {
                    let result = r.write(EMPTY);
                    fold_copy(inst.r#type, a, result).then_some(&*result)
                } else {
                    None
                }
            }
            Opcode::Unary => {
                let (l, a) = self.state(inst.ops[0], &mut a_slot);
                la = l;
                if let Some(a) = a {
                    let result = r.write(EMPTY);
                    fold_unary(UnaryOp(inst.sub), inst.r#type, a, result).then_some(&*result)
                } else {
                    None
                }
            }
            Opcode::Binary => {
                let (l0, a) = self.state(inst.ops[0], &mut a_slot);
                let (l1, b) = self.state(inst.ops[1], &mut b_slot);
                la = l0;
                lb = l1;
                if let (Some(a), Some(b)) = (a, b) {
                    let result = r.write(EMPTY);
                    crate::compat::cpp_try!(fold_binary(
                        BinaryOp(inst.sub),
                        inst.r#type,
                        a,
                        b,
                        result,
                    ))
                    .then_some(&*result)
                } else {
                    None
                }
            }
            Opcode::Compare => {
                let (l0, a) = self.state(inst.ops[0], &mut a_slot);
                let (l1, b) = self.state(inst.ops[1], &mut b_slot);
                la = l0;
                lb = l1;
                if let (Some(a), Some(b)) = (a, b) {
                    let result = r.write(EMPTY);
                    crate::compat::cpp_try!(fold_compare(
                        ComparePredicate(inst.sub),
                        inst.r#type,
                        a,
                        b,
                        result,
                    ))
                    .then_some(&*result)
                } else {
                    None
                }
            }
            Opcode::Convert => {
                let (l, a) = self.state(inst.ops[0], &mut a_slot);
                la = l;
                if let Some(a) = a {
                    let op = ConvertOp(inst.sub);
                    let target = inst.r#type;
                    let source = operand_type(inst);
                    let result = r.write(EMPTY);
                    crate::compat::cpp_try!(fold_convert(op, target, source, a, result,))
                        .then_some(&*result)
                } else {
                    None
                }
            }
            Opcode::Select => {
                let (lc, c) = self.state(inst.ops[0], &mut b_slot);
                if let Some(c) = c.filter(|c| c.kind == ValueKind::Integer) {
                    let chosen = if c.bits.low | c.bits.high != 0 {
                        inst.ops[1]
                    } else {
                        inst.ops[2]
                    };
                    let (l, a) = self.state(chosen, &mut a_slot);
                    la = l;
                    if let Some(a) = a {
                        let result = r.write(EMPTY);
                        fold_copy(inst.r#type, a, result).then_some(&*result)
                    } else {
                        None
                    }
                } else {
                    la = if lc == L_TOP { L_TOP } else { L_BOTTOM };
                    None
                }
            }
            Opcode::Load => {
                let result = readonly_global(self.c, inst, &mut r);
                la = if result.is_some() {
                    L_CONSTANT
                } else {
                    L_BOTTOM
                };
                result
            }
            _ => {
                la = L_BOTTOM;
                None
            }
        };
        if let Some(result) = folded {
            let hoisted = self.lower(result_t, L_CONSTANT, Some(result));
            crate::compat::cpp_try!(hoisted);
        } else if la == L_TOP || lb == L_TOP {
            self.waiting = true;
        } else {
            let hoisted = self.lower(result_t, L_BOTTOM, None);
            crate::compat::cpp_try!(hoisted);
        }
        Ok(())
    }
    #[inline(always)]
    fn meet_input(&mut self, phi: ValidIdx<'t>, input: Value) -> Result<(), BadAlloc> {
        if self.lattice[phi] == L_BOTTOM {
            return Ok(());
        }
        let mut input_slot = MaybeUninit::<Constant>::uninit();
        let (l, constant) = self.state(input, &mut input_slot);
        let copied = constant.copied();
        if l != L_TOP {
            let hoisted = self.lower(phi, l, copied.as_ref());
            crate::compat::cpp_try!(hoisted);
        } else {
            self.waiting = true;
        }
        Ok(())
    }
    fn evaluate_phi(&mut self, phi: &Instruction) -> Result<(), BadAlloc> {
        let res = self.tmps.expect(phi.result);
        if self.lattice[res] == L_BOTTOM {
            return Ok(());
        }
        let mut meet = L_TOP;
        let mut value = EMPTY;
        let mut k = 0u32;
        let mut input_slot = MaybeUninit::<Constant>::uninit();
        while k < phi.extra_count && meet != L_BOTTOM {
            let slot = self.label_slot[phi.extra_first.wrapping_add(k) as usize];
            // Only an executable edge demands the value half of this pair.
            if let Some(slot) = self.pred_edges.next_link(slot)
                && self.edge[slot] != 0
            {
                let value_index = phi.extra_first.wrapping_add(k).wrapping_add(1) as usize;
                let operand = self.c.body.operands[value_index];
                let (l, input) = self.state(operand, &mut input_slot);
                if l != L_TOP {
                    if let Some(input) = input {
                        if meet == L_CONSTANT && !same_constant(phi.r#type, &value, input) {
                            meet = L_BOTTOM;
                        } else if meet == L_TOP {
                            meet = L_CONSTANT;
                            value = *input;
                        }
                    } else {
                        meet = L_BOTTOM;
                    }
                } else {
                    self.waiting = true;
                }
            }
            k = k.wrapping_add(2);
        }
        if meet != L_TOP {
            let hoisted = self.lower(res, meet, Some(&value));
            crate::compat::cpp_try!(hoisted);
        }
        Ok(())
    }
    fn evaluate_terminator(
        &mut self,
        block: ValidIdx<'b>,
        term: &Instruction,
    ) -> Result<(), BadAlloc> {
        // The source's condition constant is indeterminate until state writes
        // it, so its stand-in is created only by the arms that read it.
        match term.op {
            Opcode::Jump => {
                let hoisted = self.mark_edge(block, term.ops[0].index);
                crate::compat::cpp_try!(hoisted)
            }
            Opcode::Branch => {
                let mut c_slot = MaybeUninit::<Constant>::uninit();
                let (l, c) = self.state(term.ops[0], &mut c_slot);
                if l == L_TOP {
                    self.waiting = true;
                    return Ok(());
                }
                if let Some(c) = c.filter(|c| c.kind == ValueKind::Integer) {
                    let bits = c.bits;
                    let to = if bits.low | bits.high != 0 {
                        term.ops[1].index
                    } else {
                        term.ops[2].index
                    };
                    let hoisted = self.mark_edge(block, to);
                    crate::compat::cpp_try!(hoisted);
                    return Ok(());
                }
                crate::compat::cpp_try!(self.mark_edge(block, term.ops[1].index));
                crate::compat::cpp_try!(self.mark_edge(block, term.ops[2].index));
            }
            Opcode::IndirectJump => {
                for k in self.succ_csr.row_edges(block) {
                    let hoisted = self.mark_successor(k);
                    crate::compat::cpp_try!(hoisted);
                }
            }
            Opcode::Switch => {
                let mut c_slot = MaybeUninit::<Constant>::uninit();
                let (l, c) = self.state(term.ops[0], &mut c_slot);
                if l == L_TOP {
                    self.waiting = true;
                    return Ok(());
                }
                let r#type = if !term.r#type.is_void() {
                    term.r#type
                } else if term.ops[0].is(ValueKind::Temp) {
                    self.temps[self.tmps.expect(term.ops[0].index)].r#type
                } else {
                    Type::scalar(TypeKind::I64)
                };
                if let Some(c) = c.filter(|c| c.kind == ValueKind::Integer) {
                    let body = &*self.c.body;
                    let mut target = term.ops[1].index;
                    let mut k = 0u32;
                    while k < term.extra_count {
                        let mut label = EMPTY;
                        let key = body.operands[term.extra_first.wrapping_add(k) as usize];
                        if literal_constant(body, key, &mut label)
                            && same_constant(r#type, &label, c)
                        {
                            let target_index =
                                term.extra_first.wrapping_add(k).wrapping_add(1) as usize;
                            target = body.operands[target_index].index;
                            break;
                        }
                        k = k.wrapping_add(2);
                    }
                    let hoisted = self.mark_edge(block, target);
                    crate::compat::cpp_try!(hoisted);
                    return Ok(());
                }
                for k in self.succ_csr.row_edges(block) {
                    let hoisted = self.mark_successor(k);
                    crate::compat::cpp_try!(hoisted);
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn mark_edge(&mut self, from: ValidIdx<'b>, to: BlockId) -> Result<(), BadAlloc> {
        for k in self.succ_csr.row_edges(from) {
            if self.succ_csr.target(k).raw() == to {
                let hoisted = self.mark_successor(k);
                crate::compat::cpp_try!(hoisted);
                return Ok(());
            }
        }
        Ok(())
    }
    fn mark_successor(&mut self, k: ValidIdx<'se>) -> Result<(), BadAlloc> {
        // Parallel edges consume distinct predecessor slots in CFG order.
        let to = self.succ_csr.target(k);
        let slot = self.pred_edges.expect(self.succ_slot[k]);
        if self.edge[slot] != 0 {
            return Ok(());
        }
        self.edge[slot] = 1;
        if self.executable[to] != VISITED {
            return self.reach(to);
        }
        if !self.phis_present {
            return Ok(());
        }
        self.meet_successor_phis(to, slot)
    }

    // Let a block run that has not run yet.
    fn reach(&mut self, to: ValidIdx<'b>) -> Result<(), BadAlloc> {
        match self.executable[to] {
            AHEAD => self.executable[to] = REACHED,
            PASSED => {
                self.executable[to] = REACHED;
                crate::compat::cpp_try!(self.block_work.push(to));
            }
            _ => {}
        }
        Ok(())
    }

    #[inline(never)]
    fn meet_successor_phis(
        &mut self,
        to: ValidIdx<'b>,
        slot: ValidIdx<'pe>,
    ) -> Result<(), BadAlloc> {
        let (first, phis, row) = {
            let to_i = to.usize();
            let first = self.phi_first[to_i];
            let phis = self.phi_first[to_i + 1].wrapping_sub(first);
            if phis == 0 {
                return Ok(());
            }
            let row = self.slot_input_first[to_i].wrapping_add(
                slot.raw()
                    .wrapping_sub(self.pred_csr.row_start(to))
                    .wrapping_mul(phis),
            );
            (first, phis, row)
        };
        // index_phis retains one phi span per block and one row of that
        // length per predecessor slot. Neither table moves while meeting
        // inputs. Only the lattice and temporary worklist are updated.
        let inputs = &self.slot_inputs[row as usize..row.wrapping_add(phis) as usize];
        let phi_ids = &self.phis[first as usize..first.wrapping_add(phis) as usize];
        for (&input, &phi_raw) in inputs.iter().zip(phi_ids) {
            if input != kNoId {
                let phi = self.insts.expect(phi_raw);
                let result = self.tmps.expect(self.instructions[phi].result);
                let value = self.c.body.operands[input as usize];
                let hoisted = self.meet_input(result, value);
                crate::compat::cpp_try!(hoisted);
            }
        }
        Ok(())
    }
    fn visit_block(&mut self, block: ValidIdx<'b>) -> Result<(), BadAlloc> {
        self.executable[block] = VISITED;
        let mut i = self.blocks[block].first;
        while let Some(id) = self.insts.next_link(i) {
            let inst = self.instructions.get_ref(id);
            let hoisted = self.evaluate(block, inst);
            crate::compat::cpp_try!(hoisted);
            if matches!(inst.op, Opcode::EhTry | Opcode::EhCleanup)
                && inst.ops[0].is(ValueKind::Block)
            {
                self.reach(self.blks.expect(inst.ops[0].index))?;
            }
            if inst.op == Opcode::Call && self.c.program().may_end_block(inst) {
                return Ok(());
            }
            i = inst.next;
        }
        Ok(())
    }
    // Visit the blocks that can run, each after all ways into it that do not
    // close a loop.
    fn sweep(&mut self, order: &[ValidIdx<'b>]) -> Result<(), BadAlloc> {
        self.reach(order[0])?;
        for &b in order {
            if self.executable[b] == REACHED {
                self.visit_block(b)?;
            } else if self.executable[b] == AHEAD {
                self.executable[b] = PASSED;
            }
            self.visit_late_blocks()?;
        }
        Ok(())
    }
    fn visit_late_blocks(&mut self) -> Result<(), BadAlloc> {
        while let Some(b) = self.block_work.pop() {
            self.visit_block(b)?;
        }
        Ok(())
    }
    // Evaluate the readers of the values that have fallen since.
    fn tell_users<'ue>(
        &mut self,
        block_of: DenseSlice<'i, '_, BlockId>,
        users: VerifiedCsr<'t, 'ue, 'i, '_>,
        user_operand: Option<DenseSlice<'ue, '_, u32>>,
    ) -> Result<(), BadAlloc> {
        while let Some(t) = self.temp_work.pop() {
            for k in users.row_edges(t) {
                let user = users.target(k);
                let Some(block) = self.blks.next_link(block_of[user]) else {
                    continue;
                };
                if self.executable[block] != VISITED {
                    continue;
                }
                let operand = user_operand.map_or(kNoId, |uo| uo[k]);
                if operand == kNoId {
                    let inst = self.instructions.get_ref(user);
                    let evaluate = if let Some(res) = self.tmps.next_link(inst.result) {
                        self.lattice[res] != L_BOTTOM
                    } else {
                        is_terminator(inst.op)
                    };
                    if evaluate {
                        self.evaluate(block, inst)?;
                    }
                } else {
                    let edge = self.label_slot[operand.wrapping_sub(1) as usize];
                    if let Some(edge) = self.pred_edges.next_link(edge)
                        && self.edge[edge] != 0
                    {
                        let result = self.tmps.expect(self.instructions[user].result);
                        self.meet_input(result, Value::temp(t.raw()))?;
                    }
                }
            }
            self.visit_late_blocks()?;
        }
        Ok(())
    }
}
// Lend the solver over the tables that `run` has prepared.
fn with_solver<'ctx, R>(
    c: &FunctionContext<'ctx>,
    work: &mut PropagatorWork,
    f: impl for<'s, 'b, 'i, 't, 'se, 'pe> FnOnce(
        &mut Solve<'s, 'ctx, 'b, 'i, 't, 'se, 'pe>,
    ) -> Result<R, BadAlloc>,
) -> Result<R, BadAlloc> {
    IndexSpace::with4(
        c.cfg.block_count as usize,
        c.body.instructions.len(),
        c.body.temps.len(),
        c.cfg.pred.targets().len(),
        |blks, insts, tmps, pred_edges| {
            c.cfg.succ.bind_edges(blks, blks, |succ_edges, succ_csr| {
                let mut solve = Solve {
                    c,
                    blks,
                    insts,
                    tmps,
                    pred_edges,
                    blocks: blks.slice(&c.body.blocks),
                    instructions: insts.slice(&c.body.instructions),
                    temps: tmps.slice(&c.body.temps),
                    succ_csr,
                    pred_csr: c.cfg.pred.bind(blks, blks),
                    succ_slot: succ_edges.slice(&work.succ_slot),
                    phis_present: work.phis_present,
                    phi_first: &work.phi_first,
                    phis: &work.phis,
                    slot_input_first: &work.slot_input_first,
                    slot_inputs: &work.slot_inputs,
                    label_slot: &work.label_slot,
                    lattice: tmps.slice_mut(&mut work.lattice),
                    value: tmps.slice_mut(&mut work.value),
                    executable: blks.slice_mut(&mut work.executable),
                    edge: pred_edges.slice_mut(&mut work.edge),
                    block_work: blks.bounded_vec(&mut work.block_work),
                    temp_work: tmps.bounded_vec(&mut work.temp_work),
                    waiting: work.waiting,
                };
                let result = f(&mut solve);
                let waiting = solve.waiting;
                work.waiting = waiting;
                result
            })
        },
    )
}
impl<'a, 'ctx> Propagator<'a, 'ctx> {
    fn index_phis(&mut self) -> Result<(), BadAlloc> {
        let cfg = &self.c.cfg;
        let n = cfg.block_count;
        crate::compat::cpp_try!(vector::assign(
            &mut self.work.succ_slot,
            cfg.succ.targets().len(),
            0,
        ));
        let mut fill = crate::compat::cpp_try!(sequence::copy(
            &cfg.pred.offsets()[..cfg.pred.offsets().len() - 1],
        ));
        assert!(
            cfg.succ.offsets().len() > n as usize
                && cfg.pred.offsets().len() > n as usize
                && cfg.flags.len() >= n as usize,
            "cfg edges do not cover its blocks"
        );
        self.work.phis_present = false;
        let body = &*self.c.body;
        IndexSpace::with2(n as usize, body.instructions.len(), |blks, insts| {
            let succ = cfg.succ.bind(blks, blks);
            let mut fill_d = blks.slice_mut(&mut fill);
            for (slot, &target) in self.work.succ_slot.iter_mut().zip(succ.targets()) {
                let at = &mut fill_d[target];
                *slot = *at;
                *at = (*at).wrapping_add(1);
            }
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            for &b in &body.layout {
                if let Some(first) = insts.next_link(blocks[blks.expect(b)].first)
                    && instructions[first].op == Opcode::Phi
                {
                    self.work.phis_present = true;
                    break;
                }
            }
        });
        if !self.work.phis_present {
            return Ok(());
        }
        let instructions = InstructionWindow::new(body);
        crate::compat::cpp_try!(vector::assign(
            &mut self.work.label_slot,
            body.operands.len(),
            kNoId,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.work.phi_first,
            n.wrapping_add(1) as usize,
            0,
        ));
        self.work.phis.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.work.slot_input_first,
            n.wrapping_add(1) as usize,
            0,
        ));
        self.work.slot_inputs.clear();
        let mut slot_of = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut slot_of, n as usize, kNoId));
        for (b, ((first_phi, first_input), &flag)) in self.work.phi_first[..n as usize]
            .iter_mut()
            .zip(&mut self.work.slot_input_first[..n as usize])
            .zip(&cfg.flags[..n as usize])
            .enumerate()
        {
            *first_phi = self.work.phis.len() as u32;
            *first_input = self.work.slot_inputs.len() as u32;
            if flag & BF_PLACED == 0 {
                continue;
            }
            let mut i = body.blocks[b].first;
            while let Some(inst) = instructions.link(i) {
                if inst.op != Opcode::Phi {
                    break;
                }
                crate::compat::cpp_try!(vector::push(&mut self.work.phis, i));
                i = inst.next;
            }
            let phis = (self.work.phis.len() as u32).wrapping_sub(*first_phi);
            if phis == 0 {
                continue;
            }
            let pred_begin = cfg.pred.offsets()[b];
            let pred_end = cfg.pred.offsets()[b + 1];
            if pred_begin < pred_end {
                for (i, &pred) in cfg.pred.targets()[pred_begin as usize..pred_end as usize]
                    .iter()
                    .enumerate()
                {
                    slot_of[pred as usize] = pred_begin.wrapping_add(i as u32);
                }
            }
            let size = self
                .work
                .slot_inputs
                .len()
                .wrapping_add((phis as usize).wrapping_mul(cfg.pred_count(b as u32) as usize));
            crate::compat::cpp_try!(vector::resize(&mut self.work.slot_inputs, size, kNoId,));
            for j in 0..phis {
                let phi_id = self.work.phis[(*first_phi).wrapping_add(j) as usize];
                let phi = &body.instructions[phi_id as usize];
                let mut k = 0u32;
                while k < phi.extra_count {
                    let pred = body.operands[phi.extra_first.wrapping_add(k) as usize].index;
                    let slot = if pred < n {
                        slot_of[pred as usize]
                    } else {
                        kNoId
                    };
                    if slot != kNoId
                        && slot >= pred_begin
                        && slot < pred_end
                        && cfg.pred.targets()[slot as usize] == pred
                    {
                        self.work.label_slot[phi.extra_first.wrapping_add(k) as usize] = slot;
                        let input = &mut self.work.slot_inputs[(*first_input)
                            .wrapping_add(slot.wrapping_sub(pred_begin).wrapping_mul(phis))
                            .wrapping_add(j)
                            as usize];
                        if *input == kNoId {
                            *input = phi.extra_first.wrapping_add(k).wrapping_add(1);
                        }
                    }
                    k = k.wrapping_add(2);
                }
            }
        }
        self.work.phi_first[n as usize] = self.work.phis.len() as u32;
        self.work.slot_input_first[n as usize] = self.work.slot_inputs.len() as u32;
        // Explicit reverse destruction follows C++ construction order.
        drop(slot_of);
        drop(fill);
        Ok(())
    }
    fn rewrite(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let body = &mut *self.c.body;
        // Bound the lattice once by the unchanged temp extent. The first
        // scan still stops at the first constant before allocating literal.
        let temps = body.temps.len();
        let lattice = &self.work.lattice[..temps];
        let start = body.parameter_count as usize;
        let Some(offset) = lattice[start..].iter().position(|&l| l == L_CONSTANT) else {
            return Ok(false);
        };
        let first = start + offset;
        let mut literal = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut literal, temps, Value::none()));
        for (k, (&state, out)) in lattice[first..]
            .iter()
            .zip(&mut literal[first..])
            .enumerate()
        {
            if state == L_CONSTANT {
                let v = self.work.value[first + k];
                *out = crate::compat::cpp_try!(literal_value(body, v.kind, v.float_kind, v.bits,));
            }
        }
        IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            temps,
            |blks, insts, tmps| {
                let layout = blks.validate_slice(&body.layout);
                let blocks = blks.slice(&body.blocks);
                let mut instructions = insts.slice_mut(&mut body.instructions);
                let lit_d = tmps.slice(&literal);
                for &b in layout {
                    let mut i = blocks[b].first;
                    while let Some(id) = insts.next_link(i) {
                        let mut position = 0u32;
                        let inst = &mut instructions[id];
                        let opcode = inst.op;
                        let Ok(()) = for_each_operand_mut(&mut body.operands, inst, |v| {
                            let callee = opcode == Opcode::Call && {
                                let before = position;
                                position = position.wrapping_add(1);
                                before == 0
                            };
                            if (*v).is(ValueKind::Temp) && !callee {
                                let repl = lit_d[tmps.expect(v.index)];
                                if !repl.is(ValueKind::None) {
                                    *v = repl;
                                    changed = true;
                                    #[cfg(not(feature = "telemetry-off"))]
                                    {
                                        self.c.stats.propagated =
                                            self.c.stats.propagated.wrapping_add(1);
                                    }
                                    #[cfg(feature = "telemetry-off")]
                                    {
                                        self.c.stats.propagated.pre_increment();
                                    }
                                }
                            }
                            Ok::<(), std::convert::Infallible>(())
                        });
                        i = inst.next;
                    }
                }
            },
        );
        Ok(changed)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.c.ensure_cfg_light());
        if self.c.cfg.rpo.is_empty() || !has_constant_seed(self.c) {
            return Ok(false);
        }
        let temps = self.body().temps.len();
        crate::compat::cpp_try!(vector::assign(&mut self.work.lattice, temps, L_TOP));
        crate::compat::cpp_try!(vector::resize(&mut self.work.value, temps, EMPTY));
        for t in 0..self.body().parameter_count {
            self.work.lattice[t as usize] = L_BOTTOM;
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.work.executable,
            self.c.cfg.block_count as usize,
            PASSED,
        ));
        for &b in self.c.cfg.rpo.iter() {
            self.work.executable[b as usize] = AHEAD;
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.work.edge,
            self.c.cfg.pred.targets().len(),
            0,
        ));
        crate::compat::cpp_try!(self.index_phis());
        self.work.waiting = false;
        let c = &*self.c;
        with_solver(c, &mut self.work, |solve| {
            solve.sweep(c.cfg.rpo.bind(solve.blks))
        })?;
        if !self.work.temp_work.is_empty() {
            self.run_users()?;
        }
        self.rewrite()
    }
    // Few bodies have a constant that falls again, so list who reads each
    // value only for these.
    fn run_users(&mut self) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.c.entry_block_of(Some(&PROPAGATE_CONSTANTS), true));
        let c = &*self.c;
        let fallen = std::mem::take(&mut self.work.temp_work);
        let mut user_first = std::mem::take(&mut self.work.user_first);
        let mut users = std::mem::take(&mut self.work.users);
        let mut user_operand = std::mem::take(&mut self.work.user_operand);
        vector::assign(&mut user_first, c.body.temps.len() + 1, 0)?;
        with_solver(c, &mut self.work, |solve| {
            for &t in &fallen {
                solve.temp_work.push(solve.tmps.expect(t))?;
            }
            let (insts, phis) = (solve.insts, solve.phis_present);
            super::function_ir_cpp::with_propagation_users(
                solve.blks,
                insts,
                solve.tmps,
                &c.body,
                &mut user_first,
                &mut users,
                &mut user_operand,
                phis,
                |edges, csr, operands, _| {
                    let operands = phis.then(|| edges.slice(operands));
                    solve.tell_users(insts.slice(&c.block_of), csr, operands)
                },
            )
        })?;
        self.work.user_first = user_first;
        self.work.users = users;
        self.work.user_operand = user_operand;
        Ok(())
    }
}
thread_local! {
    static POOL: std::cell::RefCell<std::mem::ManuallyDrop<Option<Pool>>> =
        const { std::cell::RefCell::new(std::mem::ManuallyDrop::new(None)) };
}
// Called by host process teardown after all compiler users have ended.
extern "C" fn drop_pool(_: *mut std::ffi::c_void) {
    POOL.with(|cell| drop(cell.borrow_mut().take()));
}
pub static PROPAGATE_CONSTANTS: PassFunction = PassFunction {
    run: propagate_constants,
};
pub fn propagate_constants(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    POOL.with(|cell| {
        let mut pool = cell.borrow_mut();
        if pool.is_none() {
            **pool = Some(Pool::default());
            crate::compat::static_destructors::register(drop_pool, 0);
        }
        // The propagator returns its scratch to the static pool only on source
        // success.
        let mut propagator = Propagator::new(context);
        propagator.exchange(pool.as_mut().unwrap());
        let changed = crate::compat::cpp_try!(propagator.run());
        propagator.exchange(pool.as_mut().unwrap());
        Ok(changed)
    })
}
