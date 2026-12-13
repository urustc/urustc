#![forbid(unsafe_code)]
//! Translation of dev/src/machine/exception_regions.cpp.
use super::flat_map_h::FlatMap;
use super::ir_symbol_model_h::CUM_NO;
use super::lowir_assembly_h::assembly_may_unwind;
use super::lowir_instruction_h::{BlockId, Instruction, Literal, Value, kNoId};
use super::lowir_program_h::{Block, FunctionBody, Program, Temp};
use super::lowir_types_h::{ComparePredicate, Opcode, ValueKind};
use super::machine_exception_analysis_h::{
    EhNode, Error, ExceptionAnalysis, ExceptionBlock, ExceptionDemand, ExceptionDiagnostic,
    ExceptionError, ExceptionGraph, ExceptionWordHash,
};
use super::machine_exception_clauses_h::{clause, selector_bit};
use super::machine_exception_tables_h::ExceptionTables;
use crate::compat::byte_string::ByteString;
use crate::compat::indexed::{BoundedVec, DenseSlice, DenseSliceMut, IndexSpace, ValidIdx};
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, heap, vector};
use std::ffi::CStr;
const kResumeTerminal: u32 = kNoId;

#[inline(always)]
fn exception_entry_selector_in<'i>(
    insts: IndexSpace<'i>,
    ir_insts: DenseSlice<'i, '_, Instruction>,
    ir_blocks: &[Block],
    block: u32,
    handler: bool,
) -> i64 {
    if !handler {
        return 0;
    }
    let mut i = ir_blocks.get(block as usize).must().first;
    while let Some(ii) = insts.next_link(i) {
        let inst = &ir_insts[ii];
        if !clause(inst) {
            return 0;
        }
        if inst.op == Opcode::EhCatchAll {
            return inst.immediate;
        }
        if inst.op == Opcode::EhCatch {
            return 0;
        }
        i = inst.next;
    }
    0
}

pub fn exception_entry_selector(body: &FunctionBody, block: u32, handler: bool) -> i64 {
    if !handler {
        return 0;
    }
    IndexSpace::with(body.instructions.len(), |insts| {
        exception_entry_selector_in(
            insts,
            insts.slice(&body.instructions),
            &body.blocks,
            block,
            true,
        )
    })
}

#[inline(always)]
fn eh_landing_mask_in<'i>(
    insts: IndexSpace<'i>,
    ir_insts: DenseSlice<'i, '_, Instruction>,
    ir_blocks: &[Block],
    ir_block_id: u32,
) -> u64 {
    let mut mask = 1;
    let mut catch_all = false;
    let mut i = ir_blocks.get(ir_block_id as usize).must().first;
    while let Some(ii) = insts.next_link(i) {
        let inst = &ir_insts[ii];
        if !clause(inst) {
            break;
        }
        if inst.op == Opcode::EhCatch
            || inst.op == Opcode::EhCatchAll
            || inst.op == Opcode::EhFilter
        {
            mask |= selector_bit(inst.immediate);
        }
        catch_all = catch_all || inst.op == Opcode::EhCatchAll;
        i = inst.next;
    }
    if catch_all { mask & !1u64 } else { mask }
}

#[inline(always)]
fn eh_resume_only_in<'i>(
    insts: IndexSpace<'i>,
    ir_insts: DenseSlice<'i, '_, Instruction>,
    ir_blocks: &[Block],
    ir_block_id: u32,
) -> bool {
    let block = ir_blocks.get(ir_block_id as usize).must();
    block.first == block.last
        && insts
            .next_link(block.first)
            .is_some_and(|ii| ir_insts[ii].op == Opcode::Resume)
}

fn eh_refine_in<'i>(
    insts: IndexSpace<'i>,
    ir_insts: DenseSlice<'i, '_, Instruction>,
    temps: &[Temp],
    literals: &[Literal],
    branch: &Instruction,
    selector: u32,
    (yes, no): (&mut u64, &mut u64),
) {
    let condition = branch.ops[0];
    if selector == kNoId || condition.kind != ValueKind::Temp {
        return;
    }
    let def = temps.get(condition.index as usize).must().def;
    let Some(def_idx) = insts.next_link(def) else {
        return;
    };
    let compare = &ir_insts[def_idx];
    if compare.op != Opcode::Compare {
        return;
    }
    let predicate = ComparePredicate(compare.sub);
    if predicate != ComparePredicate::Eq && predicate != ComparePredicate::Ne {
        return;
    }
    let a = compare.ops[0];
    let b = compare.ops[1];
    let constant = if a.kind == ValueKind::Temp && a.index == selector {
        b
    } else if b.kind == ValueKind::Temp && b.index == selector {
        a
    } else {
        Value::none()
    };
    if constant.kind != ValueKind::Integer {
        return;
    }
    let k = literals.get(constant.index as usize).must().low as i64;
    let mut equal = *yes & selector_bit(k);
    let mut unequal = if (0..=62).contains(&k) {
        *yes & !selector_bit(k)
    } else {
        *yes
    };
    if predicate == ComparePredicate::Ne {
        std::mem::swap(&mut equal, &mut unequal);
    }
    *yes = equal;
    *no = unequal;
}

const kMaxLanding: u32 = 1 << 28;
const kTailKey: u64 = 1 << 62;
const kSmallFunctionBlocks: u32 = 32;
const kTopNone: u8 = 0;
const kTopTry: u8 = 1;
const kTopCleanup: u8 = 2;
const kTopMixed: u8 = 3;

fn combine_top(a: u8, b: u8) -> u8 {
    if a == kTopNone {
        b
    } else if b == kTopNone || a == b {
        a
    } else {
        kTopMixed
    }
}

impl ExceptionDiagnostic<'_> {
    pub(super) fn eh_fail(&self, what: &CStr) -> Result<(), Error> {
        let mut message = crate::compat::cpp_try!(ByteString::from_bytes(what.to_bytes()));
        crate::compat::cpp_try!(message.append(b" (in @"));
        crate::compat::cpp_try!(
            message.append(
                self.program
                    .spelling_cstr(self.program.symbols.get(self.symbol as usize).must().name)
                    .to_bytes(),
            )
        );
        crate::compat::cpp_try!(message.append(b")"));
        Err(crate::compat::cpp_try!(ExceptionError::from_string(message.as_bytes())).into())
    }
}

struct EhNodeStore<'a> {
    nodes: &'a mut Vec<EhNode>,
    index: &'a mut FlatMap<u64, u32, ExceptionWordHash>,
}

impl EhNodeStore<'_> {
    fn eh_node(
        &mut self,
        diagnostic: &ExceptionDiagnostic<'_>,
        parent: u32,
        landing: u32,
        cleanup: bool,
        active: bool,
    ) -> Result<u32, Error> {
        if landing >= kMaxLanding {
            crate::compat::cpp_try!(diagnostic.eh_fail(c"too many blocks"));
        }
        let key = parent as u64
            | ((landing as u64) << 32)
            | ((cleanup as u64) << 60)
            | ((active as u64) << 61);
        if let Some(&mut known) = self.index.find_mut(&key) {
            return Ok(known);
        }
        let id = self.nodes.len() as u32;
        let below = *self.nodes.get(parent as usize).must();
        let node = EhNode {
            parent,
            landing,
            depth: below.depth.wrapping_add(1),
            cleanup,
            active,
            inside: parent != 0 && (below.active || below.inside),
            tail_lo: 0,
            tail_hi: 0,
            tail_top: kTopNone,
            protect: if active { below.protect } else { id },
            chain: 0,
            chain_count: kNoId,
        };
        crate::compat::cpp_try!(vector::push(self.nodes, node));
        crate::compat::cpp_try!(self.index.insert(&key, &id));
        Ok(id)
    }

    fn eh_tail(
        &mut self,
        diagnostic: &ExceptionDiagnostic<'_>,
        base: u32,
        lo: u32,
        hi: u32,
        top: u8,
    ) -> Result<u32, Error> {
        if hi == 0 {
            return Ok(base);
        }
        if hi > 255 {
            crate::compat::cpp_try!(diagnostic.eh_fail(c"too many landing records merge"));
        }
        let key = base as u64
            | ((lo as u64) << 32)
            | ((hi as u64) << 40)
            | ((top as u64) << 48)
            | kTailKey;
        if let Some(&mut known) = self.index.find_mut(&key) {
            return Ok(known);
        }
        let id = self.nodes.len() as u32;
        let below = *self.nodes.get(base as usize).must();
        let node = EhNode {
            parent: base,
            landing: kNoId,
            depth: below.depth.wrapping_add(1),
            cleanup: false,
            active: true,
            inside: true,
            tail_lo: lo as u8,
            tail_hi: hi as u8,
            tail_top: top,
            protect: below.protect,
            chain: 0,
            chain_count: kNoId,
        };
        crate::compat::cpp_try!(vector::push(self.nodes, node));
        crate::compat::cpp_try!(self.index.insert(&key, &id));
        Ok(id)
    }

    fn eh_merge(
        &mut self,
        diagnostic: &ExceptionDiagnostic<'_>,
        a: u32,
        b: u32,
    ) -> Result<u32, Error> {
        if a == b {
            return Ok(a);
        }
        let mut base = [a, b];
        let mut lo = [0u32; 2];
        let mut hi = [0u32; 2];
        let mut top = [kTopNone; 2];
        let mut climbed = [0u32; 2];
        let mut first = [kTopNone; 2];
        let mut nodes_pair = {
            let nodes = self.nodes.as_slice();
            for s in 0..2 {
                let node = *nodes.get(base[s] as usize).must();
                if node.tail_hi == 0 {
                    continue;
                }
                lo[s] = node.tail_lo as u32;
                hi[s] = node.tail_hi as u32;
                top[s] = node.tail_top;
                base[s] = node.parent;
            }
            [
                *nodes.get(base[0] as usize).must(),
                *nodes.get(base[1] as usize).must(),
            ]
        };
        let mut climb = |nodes: &[EhNode],
                         s: usize,
                         base: &mut [u32; 2],
                         nodes_pair: &mut [EhNode; 2]|
         -> Result<(), Error> {
            let node = nodes_pair[s];
            if base[s] == 0 || !node.active || node.tail_hi != 0 {
                crate::compat::cpp_try!(
                    diagnostic.eh_fail(c"control-flow paths with different EH regions merge")
                );
            }
            let before = climbed[s];
            climbed[s] = before.wrapping_add(1);
            if before == 0 {
                first[s] = if node.cleanup { kTopCleanup } else { kTopTry };
            }
            let parent = node.parent;
            base[s] = parent;
            nodes_pair[s] = *nodes.get(parent as usize).must();
            Ok(())
        };
        {
            let nodes = self.nodes.as_slice();
            while nodes_pair[0].depth > nodes_pair[1].depth {
                crate::compat::cpp_try!(climb(nodes, 0, &mut base, &mut nodes_pair));
            }
            while nodes_pair[1].depth > nodes_pair[0].depth {
                crate::compat::cpp_try!(climb(nodes, 1, &mut base, &mut nodes_pair));
            }
        }
        while base[0] != base[1] {
            let x = nodes_pair[0];
            let y = nodes_pair[1];
            if x.landing == y.landing && x.tail_hi == 0 && y.tail_hi == 0 {
                let mut cleanup = x.cleanup;
                let mut active = x.active;
                let mut position = x.cleanup == y.cleanup;
                if x.active != y.active {
                    if !(if x.active { x.cleanup } else { y.cleanup }) {
                        crate::compat::cpp_try!(
                            diagnostic
                                .eh_fail(c"control-flow paths with different EH regions merge")
                        );
                    }
                    cleanup = true;
                    active = true;
                    position = true;
                } else if !position && !x.active {
                    crate::compat::cpp_try!(
                        diagnostic.eh_fail(c"control-flow paths with different EH regions merge")
                    );
                }
                if position {
                    let parent =
                        crate::compat::cpp_try!(self.eh_merge(diagnostic, x.parent, y.parent));
                    let merged = crate::compat::cpp_try!(
                        self.eh_node(diagnostic, parent, x.landing, cleanup, active)
                    );
                    base[0] = merged;
                    base[1] = merged;
                    break;
                }
            }
            let nodes = self.nodes.as_slice();
            crate::compat::cpp_try!(climb(nodes, 0, &mut base, &mut nodes_pair));
            crate::compat::cpp_try!(climb(nodes, 1, &mut base, &mut nodes_pair));
        }
        let mut merged_top = kTopNone;
        for s in 0..2 {
            let mut t = if hi[s] > 0 { top[s] } else { kTopNone };
            if climbed[s] > 0 && lo[s] == 0 {
                t = combine_top(t, first[s]);
            }
            merged_top = combine_top(merged_top, t);
            lo[s] = lo[s].wrapping_add(climbed[s]);
            hi[s] = hi[s].wrapping_add(climbed[s]);
        }
        self.eh_tail(
            diagnostic,
            base[0],
            if lo[0] < lo[1] { lo[0] } else { lo[1] },
            if hi[0] > hi[1] { hi[0] } else { hi[1] },
            merged_top,
        )
    }
}

#[derive(Clone, Copy)]
struct EhView<'lb, 'ir, 'i, 'a> {
    lblks: IndexSpace<'lb>,
    irblks: IndexSpace<'ir>,
    insts: IndexSpace<'i>,
    ir_blocks: DenseSlice<'ir, 'a, Block>,
    ir_insts: DenseSlice<'i, 'a, Instruction>,
    succ_begin: DenseSlice<'lb, 'a, u32>,
    succ_end: DenseSlice<'lb, 'a, u32>,
    succs: &'a [u32],
}

struct WalkState<'lb, 'ir, 'i, 'a> {
    lblks: IndexSpace<'lb>,
    irblks: IndexSpace<'ir>,
    insts: IndexSpace<'i>,
    ir_blocks: DenseSlice<'ir, 'a, Block>,
    ir_insts: DenseSlice<'i, 'a, Instruction>,
    ir_temps: &'a [Temp],
    ir_lits: &'a [Literal],
    layout_of: DenseSlice<'ir, 'a, u32>,
    succ_begin: DenseSlice<'lb, 'a, u32>,
    succ_end: DenseSlice<'lb, 'a, u32>,
    succs: &'a [u32],
    blocks: DenseSlice<'lb, 'a, ExceptionBlock>,
    eh_in: DenseSliceMut<'lb, 'a, u32>,
    eh_mask_in: DenseSliceMut<'lb, 'a, u64>,
    eh_landing_node: DenseSliceMut<'lb, 'a, u32>,
    eh_sites: DenseSliceMut<'i, 'a, u32>,
    eh_context: Option<DenseSliceMut<'i, 'a, u32>>,
    nodes: EhNodeStore<'a>,
    block_insts: BoundedVec<'lb, 'a>,
    eh_mid_clauses: &'a mut bool,
    rematch_resumes: bool,
}

impl<'lb, 'ir, 'i> WalkState<'lb, 'ir, 'i, '_> {
    #[inline(always)]
    fn eh_landing_mask(&self, block: ValidIdx<'lb>) -> u64 {
        eh_landing_mask_in(
            self.insts,
            self.ir_insts,
            self.ir_blocks.as_slice(),
            self.blocks[block].id,
        )
    }

    #[inline(always)]
    fn eh_edge_mask(&self, target: ValidIdx<'lb>, mask: u64) -> u64 {
        let blk = &self.blocks[target];
        let entry = exception_entry_selector_in(
            self.insts,
            self.ir_insts,
            self.ir_blocks.as_slice(),
            blk.id,
            blk.handler,
        );
        if entry != 0 && mask & 1 != 0 {
            (mask & !1u64) | selector_bit(entry)
        } else {
            mask
        }
    }

    #[inline(always)]
    fn eh_resume_only(&self, target: ValidIdx<'lb>) -> bool {
        eh_resume_only_in(
            self.insts,
            self.ir_insts,
            self.ir_blocks.as_slice(),
            self.blocks[target].id,
        )
    }

    #[inline]
    fn eh_enter(
        &mut self,
        diagnostic: &ExceptionDiagnostic<'_>,
        block: ValidIdx<'lb>,
        state: u32,
        mask: u64,
    ) -> Result<(), Error> {
        let incoming = self.eh_in[block];
        if incoming == kNoId {
            self.eh_in[block] = state;
            self.eh_mask_in[block] = mask;
            crate::compat::cpp_try!(self.block_insts.push(block));
            return Ok(());
        }
        let merged = if incoming == state {
            incoming
        } else {
            crate::compat::cpp_try!(self.nodes.eh_merge(diagnostic, incoming, state))
        };
        let old_mask = self.eh_mask_in[block];
        let new_mask = old_mask | mask;
        if merged != incoming || new_mask != old_mask {
            self.eh_in[block] = merged;
            self.eh_mask_in[block] = new_mask;
            crate::compat::cpp_try!(self.block_insts.push(block));
        }
        Ok(())
    }

    fn eh_walk<const RECORD: bool>(
        &mut self,
        diagnostic: &ExceptionDiagnostic<'_>,
        b: ValidIdx<'lb>,
    ) -> Result<(), Error> {
        let mut node = self.eh_in[b];
        let mut mask = self.eh_mask_in[b];
        let mut selector = kNoId;
        let mut leading = self.eh_landing_node[b] != kNoId;
        let first = self.ir_blocks[self.irblks.get(self.blocks[b].id).must()].first;
        let Some(mut ii) = self.insts.next_link(first) else {
            return Ok(());
        };
        let mut current = *self.nodes.nodes.get(node as usize).must();
        loop {
            let inst = self.ir_insts.get_ref(ii);
            if !clause(inst) {
                leading = false;
            } else if !leading && inst.op != Opcode::EhCleanup {
                if inst.op != Opcode::EhCatchAll {
                    crate::compat::cpp_try!(
                        diagnostic.eh_fail(
                            c"a typed catch clause outside the leading clauses of a landing",
                        )
                    );
                }
                *self.eh_mid_clauses = true;
                if RECORD {
                    self.eh_sites[ii] = 1;
                }
                if mask & 1 != 0 {
                    mask = (mask & !1u64) | selector_bit(inst.immediate);
                }
                selector = kNoId;
            }
            if RECORD
                && node != 0
                && current.active
                && current.tail_hi == 0
                && let Some(ref mut ctx) = self.eh_context
            {
                ctx[ii] = current.landing;
            }
            match inst.op {
                Opcode::EhTry | Opcode::EhCleanup => {
                    if inst.ops[0].kind != ValueKind::Block {
                        let tail = current.tail_hi != 0;
                        if !tail {
                            let base_try = node != 0 && current.active && !current.cleanup;
                            if base_try {
                                node = crate::compat::cpp_try!(self.nodes.eh_node(
                                    diagnostic,
                                    current.parent,
                                    current.landing,
                                    true,
                                    true,
                                ));
                                current = *self.nodes.nodes.get(node as usize).must();
                            }
                        } else if current.tail_lo == 0 || current.tail_top == kTopMixed {
                            crate::compat::cpp_try!(
                                diagnostic.eh_fail(
                                    c"a cleanup clause where merged landing records differ",
                                )
                            );
                        } else if current.tail_top == kTopTry {
                            node = crate::compat::cpp_try!(self.nodes.eh_tail(
                                diagnostic,
                                current.parent,
                                current.tail_lo as u32,
                                current.tail_hi as u32,
                                kTopCleanup,
                            ));
                            current = *self.nodes.nodes.get(node as usize).must();
                        }
                    } else {
                        let landing_raw = self.layout_of[self.irblks.get(inst.ops[0].index).must()];
                        let landing = self.lblks.get(landing_raw).must();
                        let cleanup = inst.op == Opcode::EhCleanup;
                        node = crate::compat::cpp_try!(self.nodes.eh_node(
                            diagnostic,
                            node,
                            landing_raw,
                            cleanup,
                            false
                        ));
                        current = *self.nodes.nodes.get(node as usize).must();
                        if RECORD {
                            if self.eh_landing_node[landing] != node {
                                crate::compat::cpp_try!(diagnostic.eh_fail(
                                    c"a landing installed under different enclosing regions",
                                ));
                            }
                        } else {
                            self.eh_landing_node[landing] = node;
                            let active = crate::compat::cpp_try!(self.nodes.eh_node(
                                diagnostic,
                                current.parent,
                                landing_raw,
                                cleanup,
                                true,
                            ));
                            let landing_mask = self.eh_landing_mask(landing);
                            crate::compat::cpp_try!(self.eh_enter(
                                diagnostic,
                                landing,
                                active,
                                landing_mask,
                            ));
                        }
                    }
                }
                Opcode::EhEnd => {
                    let tail = current.tail_hi != 0;
                    if !tail && node == 0 {
                        crate::compat::cpp_try!(
                            diagnostic.eh_fail(c"eh_end without an open region of the function")
                        );
                    }
                    if tail && current.tail_lo == 0 {
                        crate::compat::cpp_try!(
                            diagnostic.eh_fail(c"eh_end where merged landing records differ")
                        );
                    }
                    node = if tail {
                        crate::compat::cpp_try!(self.nodes.eh_tail(
                            diagnostic,
                            current.parent,
                            (current.tail_lo as u32).wrapping_sub(1),
                            (current.tail_hi as u32).wrapping_sub(1),
                            kTopMixed,
                        ))
                    } else {
                        current.parent
                    };
                    current = *self.nodes.nodes.get(node as usize).must();
                }
                Opcode::Exception => {
                    let tail = current.tail_hi != 0;
                    if !tail {
                        let base_try = node != 0 && current.active && !current.cleanup;
                        if base_try {
                            node = current.parent;
                            current = *self.nodes.nodes.get(node as usize).must();
                        }
                    } else {
                        let base_id = current.parent;
                        let base = *self.nodes.nodes.get(base_id as usize).must();
                        let base_try =
                            base_id != 0 && base.active && !base.cleanup && base.tail_hi == 0;
                        if (current.tail_lo == 0 && base_try) || current.tail_top == kTopMixed {
                            crate::compat::cpp_try!(
                                diagnostic.eh_fail(
                                    c"an exception read where merged landing records differ",
                                )
                            );
                        }
                        if current.tail_top == kTopTry {
                            node = crate::compat::cpp_try!(self.nodes.eh_tail(
                                diagnostic,
                                current.parent,
                                if current.tail_lo == 0 {
                                    0
                                } else {
                                    current.tail_lo as u32 - 1
                                },
                                (current.tail_hi as u32).wrapping_sub(1),
                                kTopMixed,
                            ));
                            current = *self.nodes.nodes.get(node as usize).must();
                        }
                    }
                }
                Opcode::ExceptionSelector => {
                    selector = inst.result;
                }
                Opcode::Call | Opcode::Throw | Opcode::Asm => {
                    if inst.op == Opcode::Throw && !self.rematch_resumes {
                        crate::compat::cpp_try!(diagnostic.eh_fail(c"a throw instruction (host objects throw through the eh_throw runtime role)"));
                    }
                    if RECORD
                        && (inst.op != Opcode::Asm || assembly_may_unwind(diagnostic.program, inst))
                    {
                        let sig = if inst.op == Opcode::Call {
                            diagnostic.program.call_signature(inst)
                        } else {
                            None
                        };
                        if sig.is_none_or(|s| s.boundary.unwind != CUM_NO) {
                            let protect = current.protect;
                            self.eh_sites[ii] = if protect == 0 {
                                0
                            } else {
                                1u32.wrapping_add(
                                    self.nodes.nodes.get(protect as usize).must().landing,
                                )
                            };
                        }
                    }
                }
                Opcode::Jump | Opcode::Resume => {
                    let normal_jump = if inst.op == Opcode::Jump {
                        let target_raw = self.layout_of[self.irblks.get(inst.ops[0].index).must()];
                        let target = self.lblks.get(target_raw).must();
                        if !self.eh_resume_only(target) {
                            if !RECORD {
                                let edge_mask = self.eh_edge_mask(target, mask);
                                crate::compat::cpp_try!(
                                    self.eh_enter(diagnostic, target, node, edge_mask)
                                );
                            }
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    if !normal_jump {
                        if inst.op == Opcode::Jump && RECORD && current.protect == 0 {
                            self.eh_sites[ii] = kResumeTerminal;
                        }
                        let protect = current.protect;
                        if protect == 0 {
                            return Ok(());
                        }
                        let target = *self.nodes.nodes.get(protect as usize).must();
                        if !self.rematch_resumes && protect == node {
                            let mut k = node;
                            while k != 0 {
                                let kn = *self.nodes.nodes.get(k as usize).must();
                                if kn.active {
                                    break;
                                }
                                if kn.inside
                                    && (self.eh_landing_mask(self.lblks.get(kn.landing).must())
                                        & !1u64)
                                        != 0
                                {
                                    crate::compat::cpp_try!(diagnostic.eh_fail(c"resume into a catching region opened while handling the exception"));
                                }
                                k = kn.parent;
                            }
                        }
                        if RECORD {
                            self.eh_sites[ii] = 1u32.wrapping_add(target.landing);
                        } else {
                            let target_landing = self.lblks.get(target.landing).must();
                            let active = crate::compat::cpp_try!(self.nodes.eh_node(
                                diagnostic,
                                target.parent,
                                target.landing,
                                target.cleanup,
                                true,
                            ));
                            let landing_mask = self.eh_landing_mask(target_landing);
                            crate::compat::cpp_try!(self.eh_enter(
                                diagnostic,
                                target_landing,
                                active,
                                landing_mask,
                            ));
                        }
                        return Ok(());
                    }
                }
                Opcode::Branch => {
                    if !RECORD {
                        let mut yes = mask;
                        let mut no = mask;
                        if selector != kNoId {
                            eh_refine_in(
                                self.insts,
                                self.ir_insts,
                                self.ir_temps,
                                self.ir_lits,
                                inst,
                                selector,
                                (&mut yes, &mut no),
                            );
                        }
                        let on_true = self
                            .lblks
                            .get(self.layout_of[self.irblks.get(inst.ops[1].index).must()])
                            .must();
                        let on_false = self
                            .lblks
                            .get(self.layout_of[self.irblks.get(inst.ops[2].index).must()])
                            .must();
                        if yes != 0 {
                            let m = self.eh_edge_mask(on_true, yes);
                            crate::compat::cpp_try!(self.eh_enter(diagnostic, on_true, node, m));
                        }
                        if no != 0 {
                            let m = self.eh_edge_mask(on_false, no);
                            crate::compat::cpp_try!(self.eh_enter(diagnostic, on_false, node, m));
                        }
                    }
                }
                Opcode::Switch | Opcode::IndirectJump if !RECORD => {
                    let start = self.succ_begin[b] as usize;
                    let end = self.succ_end[b] as usize;
                    let succs = self.succs;
                    for &s_raw in succs.get(start..end).must() {
                        let s = self.lblks.get(s_raw).must();
                        let m = self.eh_edge_mask(s, mask);
                        crate::compat::cpp_try!(self.eh_enter(diagnostic, s, node, m));
                    }
                }
                _ => {}
            }
            let Some(next_ii) = self.insts.next_link(inst.next) else {
                break;
            };
            ii = next_ii;
        }
        Ok(())
    }
}

#[inline(always)]
fn reach_block<'lb>(
    eh_live: &mut DenseSliceMut<'lb, '_, u8>,
    work_list: &mut BoundedVec<'lb, '_>,
    s: ValidIdx<'lb>,
    how: u8,
) -> Result<(), Error> {
    let prev = eh_live[s];
    if prev == 0 {
        crate::compat::cpp_try!(work_list.push(s));
    }
    if prev < how {
        eh_live[s] = how;
    }
    Ok(())
}

impl ExceptionAnalysis {
    pub fn eh_landing_mask(&self, body: &FunctionBody, block: u32) -> u64 {
        let ir_block_id = self.blocks_.get(block as usize).must().id;
        IndexSpace::with(body.instructions.len(), |insts| {
            eh_landing_mask_in(
                insts,
                insts.slice(&body.instructions),
                &body.blocks,
                ir_block_id,
            )
        })
    }

    pub fn eh_edge_mask(&self, body: &FunctionBody, target: u32, mask: u64) -> u64 {
        let entry = self.eh_entry_selector(body, target);
        if entry != 0 && mask & 1 != 0 {
            (mask & !1u64) | selector_bit(entry)
        } else {
            mask
        }
    }

    pub fn eh_refine(
        &self,
        body: &FunctionBody,
        branch: &Instruction,
        selector: u32,
        yes: &mut u64,
        no: &mut u64,
    ) {
        if selector == kNoId {
            return;
        }
        IndexSpace::with(body.instructions.len(), |insts| {
            eh_refine_in(
                insts,
                insts.slice(&body.instructions),
                &body.temps,
                &body.literals,
                branch,
                selector,
                (yes, no),
            );
        });
    }

    pub(super) fn eh_walk(
        &mut self,
        demand: &ExceptionDemand<'_>,
        b: u32,
        record: bool,
    ) -> Result<(), Error> {
        let body = demand.body;
        IndexSpace::with3(
            self.blocks_.len(),
            body.blocks.len(),
            body.instructions.len(),
            |lblks, irblks, insts| {
                let mut walk = WalkState {
                    lblks,
                    irblks,
                    insts,
                    ir_blocks: irblks.slice(&body.blocks),
                    ir_insts: insts.slice(&body.instructions),
                    ir_temps: &body.temps,
                    ir_lits: &body.literals,
                    layout_of: irblks.slice(demand.graph.layout_of),
                    succ_begin: lblks.slice(demand.graph.succ_first),
                    succ_end: lblks.slice(demand.graph.succ_first.get(1..).must()),
                    succs: demand.graph.succs.as_slice(),
                    blocks: lblks.slice(&self.blocks_),
                    eh_in: lblks.slice_mut(&mut self.eh_in_),
                    eh_mask_in: lblks.slice_mut(&mut self.eh_mask_in_),
                    eh_landing_node: lblks.slice_mut(&mut self.eh_landing_node_),
                    eh_sites: insts.slice_mut(&mut self.eh_sites_),
                    eh_context: if self.rematch_resumes_ {
                        Some(insts.slice_mut(&mut self.eh_context_))
                    } else {
                        None
                    },
                    nodes: EhNodeStore {
                        nodes: &mut self.eh_nodes_,
                        index: &mut self.eh_node_index_,
                    },
                    block_insts: lblks.bounded_vec(&mut self.block_insts_),
                    eh_mid_clauses: &mut self.eh_mid_clauses_,
                    rematch_resumes: self.rematch_resumes_,
                };
                let b_idx = lblks.get(b).must();
                if record {
                    walk.eh_walk::<true>(&demand.diagnostic, b_idx)
                } else {
                    walk.eh_walk::<false>(&demand.diagnostic, b_idx)
                }
            },
        )
    }

    pub fn eh_resume_only(&self, body: &FunctionBody, b: u32) -> bool {
        let ir_block_id = self.blocks_.get(b as usize).must().id;
        IndexSpace::with(body.instructions.len(), |insts| {
            eh_resume_only_in(
                insts,
                insts.slice(&body.instructions),
                &body.blocks,
                ir_block_id,
            )
        })
    }

    fn eh_order_in<'lb>(
        &mut self,
        lblks: IndexSpace<'lb>,
        graph: &ExceptionGraph<'_>,
    ) -> Result<(), Error> {
        let n_usize = lblks.len();
        let n = lblks.len_u32();
        crate::compat::cpp_try!(vector::assign(&mut self.eh_rank_, n_usize, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.eh_dfs_next_, n_usize, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.eh_listed_, n_usize, 0));
        let mut eh_rank = lblks.slice_mut(&mut self.eh_rank_);
        let mut eh_dfs_next = lblks.slice_mut(&mut self.eh_dfs_next_);
        let mut eh_listed = lblks.slice_mut(&mut self.eh_listed_);
        let mut work_list = lblks.bounded_vec(&mut self.eh_work_list_);
        let entry = lblks.get(0).must();
        crate::compat::cpp_try!(work_list.push(entry));
        eh_listed[entry] = 1;
        let succ_begin = lblks.slice(graph.succ_first);
        let succ_end = lblks.slice(graph.succ_first.get(1..).must());
        let handler_begin = lblks.slice(graph.handler_first);
        let handler_end = lblks.slice(graph.handler_first.get(1..).must());
        let succs_s = graph.succs.as_slice();
        let handlers_s = graph.handlers.as_slice();
        let mut finished = 0u32;
        while let Some(&b) = work_list.as_slice().last() {
            let s_first = succ_begin[b];
            let succs = succ_end[b].wrapping_sub(s_first);
            let k = eh_dfs_next[b];
            eh_dfs_next[b] = k.wrapping_add(1);
            let h_first = handler_begin[b];
            let handlers = handler_end[b].wrapping_sub(h_first);
            if k < succs.wrapping_add(handlers) {
                let s_raw = if k < succs {
                    *succs_s.get(s_first.wrapping_add(k) as usize).must()
                } else {
                    *handlers_s
                        .get(h_first.wrapping_add(k.wrapping_sub(succs)) as usize)
                        .must()
                };
                let s = lblks.get(s_raw).must();
                if eh_listed[s] == 0 {
                    eh_listed[s] = 1;
                    crate::compat::cpp_try!(work_list.push(s));
                }
                continue;
            }
            work_list.pop();
            eh_rank[b] = ((n.wrapping_sub(1).wrapping_sub(finished) as u64) << 32) | b.raw() as u64;
            finished = finished.wrapping_add(1);
        }
        for b in lblks.iter() {
            if eh_listed[b] == 0 {
                eh_rank[b] = ((n as u64) << 32) | b.raw() as u64;
            }
        }
        Ok(())
    }

    pub fn eh_order(&mut self, graph: &ExceptionGraph<'_>) -> Result<(), Error> {
        IndexSpace::with(self.blocks_.len(), |lblks| self.eh_order_in(lblks, graph))
    }

    fn eh_prune_in(
        &mut self,
        view: &EhView<'_, '_, '_, '_>,
        landings: &mut u32,
        reads: &mut bool,
    ) -> Result<(), Error> {
        let lblks = view.lblks;
        let irblks = view.irblks;
        let insts = view.insts;
        let n = lblks.len();
        crate::compat::cpp_try!(vector::assign(&mut self.eh_live_, n, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.eh_resumed_, n, 0));
        let entry = lblks.get(0).must();
        let mut eh_live = lblks.slice_mut(&mut self.eh_live_);
        let mut eh_resumed = lblks.slice_mut(&mut self.eh_resumed_);
        let mut work_list = lblks.bounded_vec(&mut self.eh_work_list_);
        crate::compat::cpp_try!(work_list.push(entry));
        eh_live[entry] = 1;
        let mut has_reads = false;
        let mut blocks = lblks.slice_mut(&mut self.blocks_);
        let eh_landing_node = lblks.slice(&self.eh_landing_node_);
        let eh_in = lblks.slice(&self.eh_in_);
        let mut eh_landing_index = lblks.slice_mut(&mut self.eh_landing_index_);
        let mut eh_sites = insts.slice_mut(&mut self.eh_sites_);
        while let Some(b) = work_list.pop() {
            let start = view.succ_begin[b] as usize;
            let end = view.succ_end[b] as usize;
            for &s_raw in view.succs.get(start..end).must() {
                let s = lblks.get(s_raw).must();
                crate::compat::cpp_try!(reach_block(&mut eh_live, &mut work_list, s, 1));
            }
            let mut i = view.ir_blocks[irblks.get(blocks[b].id).must()].first;
            while let Some(ii) = insts.next_link(i) {
                let site = eh_sites[ii];
                let inst = &view.ir_insts[ii];
                match inst.op {
                    Opcode::Exception | Opcode::ExceptionSelector => {
                        has_reads = true;
                    }
                    Opcode::Call | Opcode::Throw | Opcode::Asm => {
                        if site != 0 {
                            let target = lblks.get(site - 1).must();
                            crate::compat::cpp_try!(reach_block(
                                &mut eh_live,
                                &mut work_list,
                                target,
                                2,
                            ));
                        }
                    }
                    Opcode::Resume | Opcode::Jump => {
                        if inst.op == Opcode::Resume {
                            has_reads = true;
                        }
                        if site != 0 && site != kResumeTerminal {
                            let target = lblks.get(site - 1).must();
                            eh_resumed[target] = 1;
                            crate::compat::cpp_try!(reach_block(
                                &mut eh_live,
                                &mut work_list,
                                target,
                                1,
                            ));
                        }
                    }
                    _ => {}
                }
                i = inst.next;
            }
        }
        *reads = has_reads;
        for b in lblks.iter() {
            if eh_live[b] == 0 && blocks[b].reachable {
                blocks[b].reachable = false;
            }
        }
        let mut landing_count = *landings;
        for b in lblks.iter() {
            if eh_landing_node[b] != kNoId
                && eh_in[b] != kNoId
                && (eh_live[b] == 2 || eh_resumed[b] != 0)
            {
                eh_landing_index[b] = landing_count;
                landing_count = landing_count.wrapping_add(1);
            }
        }
        *landings = landing_count;
        for b in lblks.iter() {
            if eh_live[b] != 0 {
                let mut i = view.ir_blocks[irblks.get(blocks[b].id).must()].first;
                while let Some(ii) = insts.next_link(i) {
                    let site = eh_sites[ii];
                    let inst = &view.ir_insts[ii];
                    if site != 0 && matches!(inst.op, Opcode::Call | Opcode::Throw | Opcode::Asm) {
                        let target = lblks.get(site - 1).must();
                        eh_sites[ii] = 1u32.wrapping_add(eh_landing_index[target]);
                    }
                    i = inst.next;
                }
            }
        }
        Ok(())
    }

    pub(super) fn eh_prune(
        &mut self,
        demand: &ExceptionDemand<'_>,
        landings: &mut u32,
        reads: &mut bool,
    ) -> Result<(), Error> {
        let body = demand.body;
        IndexSpace::with3(
            self.blocks_.len(),
            body.blocks.len(),
            body.instructions.len(),
            |lblks, irblks, insts| {
                let view = EhView {
                    lblks,
                    irblks,
                    insts,
                    ir_blocks: irblks.slice(&body.blocks),
                    ir_insts: insts.slice(&body.instructions),
                    succ_begin: lblks.slice(demand.graph.succ_first),
                    succ_end: lblks.slice(demand.graph.succ_first.get(1..).must()),
                    succs: demand.graph.succs.as_slice(),
                };
                self.eh_prune_in(&view, landings, reads)
            },
        )
    }

    pub fn eh_entry_selector(&self, body: &FunctionBody, b: u32) -> i64 {
        let blk = self.blocks_.get(b as usize).must();
        exception_entry_selector(body, blk.id, blk.handler)
    }

    pub fn suspended_regions(
        &self,
        program: &Program,
        symbol: u32,
        block: u32,
        regions: &mut Vec<(Opcode, BlockId)>,
    ) -> Result<bool, Error> {
        let mut node = *self.eh_in_.get(block as usize).must();
        if node == kNoId {
            return Ok(false);
        }
        regions.clear();
        let nodes = self.eh_nodes_.as_slice();
        let blocks = self.blocks_.as_slice();
        while node != 0 {
            let region = nodes.get(node as usize).must();
            if region.active || region.tail_hi != 0 {
                ExceptionDiagnostic { program, symbol }
                    .eh_fail(c"a coroutine cannot suspend while handling an exception")?;
            }
            let op = if region.cleanup {
                Opcode::EhCleanup
            } else {
                Opcode::EhTry
            };
            let block_id = blocks.get(region.landing as usize).must().id;
            vector::push(regions, (op, block_id))?;
            node = region.parent;
        }
        Ok(true)
    }

    pub fn reset(&mut self, blocks: u32, instructions: u32) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::assign(
            &mut self.eh_sites_,
            instructions as usize,
            0
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.eh_landing_node_,
            blocks as usize,
            kNoId
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.eh_landing_index_,
            blocks as usize,
            kNoId
        ));
        self.eh_raw_ = false;
        self.eh_walks_ = 0;
        self.eh_states_ = 0;
        if self.rematch_resumes_ {
            crate::compat::cpp_try!(vector::assign(
                &mut self.eh_context_,
                instructions as usize,
                kNoId
            ));
        } else {
            self.eh_context_.clear();
        }
        Ok(())
    }

    pub fn analyze(
        &mut self,
        program: &Program,
        symbol: u32,
        body: &FunctionBody,
        graph: ExceptionGraph<'_>,
        tables: &mut ExceptionTables,
        rematch_resumes: bool,
    ) -> Result<(), Error> {
        self.rematch_resumes_ = rematch_resumes;
        let demand = ExceptionDemand {
            body,
            graph,
            diagnostic: ExceptionDiagnostic { program, symbol },
        };
        let n_usize = self.blocks_.len();
        let n = n_usize as u32;
        crate::compat::cpp_try!(self.reset(n, body.instructions.len() as u32));
        let mut reads = false;
        self.eh_nodes_.clear();
        crate::compat::cpp_try!(self.eh_node_index_.clear_expected(n_usize));
        let empty = EhNode {
            parent: 0,
            landing: kNoId,
            cleanup: false,
            active: false,
            inside: false,
            depth: 0,
            tail_lo: 0,
            tail_hi: 0,
            tail_top: kTopNone,
            protect: 0,
            chain: 0,
            chain_count: 0,
        };
        crate::compat::cpp_try!(vector::push(&mut self.eh_nodes_, empty));
        crate::compat::cpp_try!(vector::assign(&mut self.eh_in_, n_usize, kNoId));
        crate::compat::cpp_try!(vector::assign(&mut self.eh_mask_in_, n_usize, 0));
        self.eh_mid_clauses_ = false;
        let mut landings = 0u32;
        IndexSpace::with3(
            n_usize,
            body.blocks.len(),
            body.instructions.len(),
            |lblks, irblks, insts| -> Result<(), Error> {
                let entry = lblks.get(0).must();
                let ir_blocks = irblks.slice(&body.blocks);
                let ir_insts = insts.slice(&body.instructions);
                let succ_begin = lblks.slice(demand.graph.succ_first);
                let succ_end = lblks.slice(demand.graph.succ_first.get(1..).must());
                let succs = demand.graph.succs.as_slice();
                lblks.slice_mut(&mut self.eh_in_)[entry] = 0;
                lblks.slice_mut(&mut self.eh_mask_in_)[entry] = !0u64;
                if n > kSmallFunctionBlocks {
                    crate::compat::cpp_try!(self.eh_order_in(lblks, &demand.graph));
                    crate::compat::cpp_try!(vector::assign(&mut self.eh_listed_, n_usize, 0));
                    let entry_rank = lblks.slice(&self.eh_rank_)[entry];
                    crate::compat::cpp_try!(vector::assign(&mut self.eh_heap_, 1, entry_rank));
                }
                let mut walks = self.eh_walks_;
                {
                    let mut walk = WalkState {
                        lblks,
                        irblks,
                        insts,
                        ir_blocks,
                        ir_insts,
                        ir_temps: &body.temps,
                        ir_lits: &body.literals,
                        layout_of: irblks.slice(demand.graph.layout_of),
                        succ_begin,
                        succ_end,
                        succs,
                        blocks: lblks.slice(&self.blocks_),
                        eh_in: lblks.slice_mut(&mut self.eh_in_),
                        eh_mask_in: lblks.slice_mut(&mut self.eh_mask_in_),
                        eh_landing_node: lblks.slice_mut(&mut self.eh_landing_node_),
                        eh_sites: insts.slice_mut(&mut self.eh_sites_),
                        eh_context: if self.rematch_resumes_ {
                            Some(insts.slice_mut(&mut self.eh_context_))
                        } else {
                            None
                        },
                        nodes: EhNodeStore {
                            nodes: &mut self.eh_nodes_,
                            index: &mut self.eh_node_index_,
                        },
                        block_insts: lblks.bounded_vec(&mut self.block_insts_),
                        eh_mid_clauses: &mut self.eh_mid_clauses_,
                        rematch_resumes: self.rematch_resumes_,
                    };
                    if n <= kSmallFunctionBlocks {
                        let mut work_list = lblks.bounded_vec(&mut self.eh_work_list_);
                        crate::compat::cpp_try!(work_list.push(entry));
                        while let Some(b) = work_list.pop() {
                            walk.block_insts.clear();
                            crate::compat::cpp_try!(walk.eh_walk::<false>(&demand.diagnostic, b));
                            walks = walks.wrapping_add(1);
                            for &s in walk.block_insts.as_slice() {
                                crate::compat::cpp_try!(work_list.push(s));
                            }
                        }
                    } else {
                        let eh_rank = lblks.slice(&self.eh_rank_);
                        let mut eh_listed = lblks.slice_mut(&mut self.eh_listed_);
                        eh_listed[entry] = 1;
                        while !self.eh_heap_.is_empty() {
                            heap::pop_heap(&mut self.eh_heap_, |a, b| a > b);
                            let b = lblks.get(self.eh_heap_.pop().must() as u32).must();
                            eh_listed[b] = 0;
                            walk.block_insts.clear();
                            crate::compat::cpp_try!(walk.eh_walk::<false>(&demand.diagnostic, b));
                            walks = walks.wrapping_add(1);
                            for &s in walk.block_insts.as_slice() {
                                if eh_listed[s] != 0 {
                                    continue;
                                }
                                eh_listed[s] = 1;
                                crate::compat::cpp_try!(vector::push(
                                    &mut self.eh_heap_,
                                    eh_rank[s],
                                ));
                                heap::push_heap(&mut self.eh_heap_, |a, b| a > b);
                            }
                        }
                    }
                    for b in lblks.iter() {
                        if walk.blocks[b].reachable && walk.eh_in[b] != kNoId {
                            crate::compat::cpp_try!(walk.eh_walk::<true>(&demand.diagnostic, b));
                        }
                    }
                }
                self.eh_walks_ = walks;
                self.eh_states_ = self.eh_states_.wrapping_add(self.eh_nodes_.len() as u64);
                let view = EhView {
                    lblks,
                    irblks,
                    insts,
                    ir_blocks,
                    ir_insts,
                    succ_begin,
                    succ_end,
                    succs,
                };
                self.eh_prune_in(&view, &mut landings, &mut reads)
            },
        )?;
        if landings == 0 && !reads {
            return Ok(());
        }
        if landings == 0 {
            crate::compat::cpp_try!(
                demand
                    .diagnostic
                    .eh_fail(c"an exception read or resume outside every landing")
            );
        }
        self.eh_build_tables(&demand, tables, landings)
    }
}
