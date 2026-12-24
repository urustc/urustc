use super::function_ir_h::*;
use super::loops_cpp::find_loops;
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_literals_h::integer_as_float;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::HeldBody;
use super::passes_h::{FunctionContext, Pass, PassFunction};
use super::scalar_fold_h::normalize_integer;
use super::target_model_h::{OptimizationModel, is_wasm};
use crate::compat::indexed::{
    BoundCsr, BoundedVec, DenseSlice, DenseSliceMut, IndexSpace, OptIdx, OwnedCsr, ValidIdx,
    VerifiedCsr, build_counted_csr,
};
use crate::compat::{BadAlloc, sequence, static_destructors, vector};

const kConditionalFloatFieldCap: u32 = 4;

fn conditional_float_field_room(costs: &OptimizationModel) -> u32 {
    u32::from(costs.floating_registers).wrapping_mul(3) / 8
}

#[inline]
fn value_bits(t: Type) -> u32 {
    if t.is_pointer() {
        8u32.wrapping_mul(storage_bytes(t) as u32)
    } else {
        integer_bits(t.kind())
    }
}
fn held_bits(t: Type) -> u32 {
    if t.is_float() {
        8u32.wrapping_mul(storage_bytes(t) as u32)
    } else {
        value_bits(t)
    }
}
fn integer_view(t: Type) -> Type {
    if t.is_integer() {
        t
    } else {
        Type::scalar(if held_bits(t) == 32 {
            TypeKind::I32
        } else {
            TypeKind::I64
        })
    }
}
fn retyped_literal(body: &mut FunctionBody, v: Value, t: Type) -> Result<Value, BadAlloc> {
    if t.is_float() == v.is(ValueKind::Float) {
        return Ok(v);
    }
    let Some(&orig) = body.literals.get(v.index as usize) else {
        debug_assert!((v.index as usize) < body.literals.len());
        return Ok(v);
    };
    let mut bits = orig;
    if !t.is_float() {
        return integer_value(body, normalize_integer(t, bits));
    }
    bits.low &= if t.kind() == TypeKind::F32 {
        0xffff_ffff
    } else {
        u64::MAX
    };
    bits.high = 0;
    literal_value(body, ValueKind::Float, t.kind(), bits)
}
fn zero_of(body: &mut FunctionBody, t: Type) -> Result<Value, BadAlloc> {
    let zero = Literal { low: 0, high: 0 };
    if t.is_float() {
        literal_value(body, ValueKind::Float, t.kind(), zero)
    } else {
        integer_value(body, zero)
    }
}
/// What stands for `v` once the loads of promoted slots are gone.
#[inline(always)]
fn replaced(repl: &[Value], mut v: Value) -> Value {
    while v.is(ValueKind::Temp)
        && let Some(&next) = repl.get(v.index as usize)
        && !next.is(ValueKind::None)
    {
        v = next;
    }
    v
}
#[inline(always)]
fn storable_dense<'t>(
    tmps: IndexSpace<'t>,
    temps: DenseSlice<'t, '_, Temp>,
    store: &Instruction,
) -> bool {
    let from = if store.ops[0].is(ValueKind::Temp) {
        if let Some(t) = tmps.get(store.ops[0].index) {
            temps[t].r#type
        } else {
            debug_assert!((store.ops[0].index as usize) < tmps.len());
            store.r#type
        }
    } else {
        store.r#type
    };
    if from == store.r#type {
        return true;
    }
    value_bits(from) != 0 && value_bits(store.r#type) != 0
}
fn signed_kind(t: Type) -> bool {
    matches!(
        t.kind(),
        TypeKind::I8 | TypeKind::I16 | TypeKind::I32 | TypeKind::I64 | TypeKind::I128
    )
}
fn with_candidate_blocks<'r, 'c, R>(
    rows: IndexSpace<'r>,
    cols: IndexSpace<'c>,
    pairs: &[(u32, u32)],
    first: &mut Vec<u32>,
    blocks: &mut Vec<u32>,
    f: impl for<'s> FnOnce(BoundCsr<'r, 'c, 's>) -> Result<R, BadAlloc>,
) -> Result<R, BadAlloc> {
    crate::compat::cpp_try!(vector::assign(first, rows.len().wrapping_add(1), 0));
    if let Some(tail) = first.get_mut(1..) {
        let mut counts = rows.slice_mut(tail);
        for &(r, _) in pairs {
            if let Some(r) = rows.get(r) {
                let c = &mut counts[r];
                *c = c.wrapping_add(1);
            } else {
                debug_assert!((r as usize) < rows.len());
            }
        }
    }
    build_counted_csr(
        rows,
        cols,
        first.as_mut_slice(),
        blocks,
        |_edges, mut writer| {
            for &(r, c) in pairs {
                if let (Some(r), Some(c)) = (rows.get(r), cols.get(c)) {
                    writer.put(r, c);
                } else {
                    debug_assert!((r as usize) < rows.len() && (c as usize) < cols.len());
                }
            }
            writer.finish_with(|csr, fill| {
                drop(fill);
                f(csr.as_bound())
            })
        },
    )
}
#[inline(always)]
fn mark_live<'b, 'c>(
    c: ValidIdx<'c>,
    (def_csr, read_csr): (BoundCsr<'c, 'b, '_>, BoundCsr<'c, 'b, '_>),
    (pred, handler_pred_csr): (BoundCsr<'b, 'b, '_>, BoundCsr<'b, 'b, '_>),
    live_budget: &mut u64,
    live_d: &mut DenseSliceMut<'b, '_, u32>,
    defined_d: &mut DenseSliceMut<'b, '_, u32>,
    live_work_v: &mut BoundedVec<'b, '_>,
) -> Result<bool, BadAlloc> {
    let c_raw = c.raw();
    live_work_v.clear();
    for &b in def_csr.row(c) {
        defined_d[b] = c_raw;
    }
    for &b in read_csr.row(c) {
        if live_d[b] != c_raw {
            live_d[b] = c_raw;
            crate::compat::cpp_try!(live_work_v.push(b));
        }
    }
    while let Some(block) = live_work_v.pop() {
        let preds = pred.row(block);
        let hpreds = handler_pred_csr.row(block);
        let edges = (preds.len() as u64).wrapping_add(hpreds.len() as u64);
        if *live_budget < edges.wrapping_add(1) {
            return Ok(false);
        }
        *live_budget = live_budget.wrapping_sub(edges.wrapping_add(1));
        for &p in preds {
            if defined_d[p] != c_raw && live_d[p] != c_raw {
                live_d[p] = c_raw;
                crate::compat::cpp_try!(live_work_v.push(p));
            }
        }
        for &p in hpreds {
            if defined_d[p] != c_raw && live_d[p] != c_raw {
                live_d[p] = c_raw;
                crate::compat::cpp_try!(live_work_v.push(p));
            }
        }
    }
    Ok(true)
}
struct RenameContext<'b, 'e, 's, 'c, 'g, 'm> {
    blks: IndexSpace<'b>,
    slts: IndexSpace<'s>,
    cands: IndexSpace<'c>,
    body: &'m mut FunctionBody,
    succ: VerifiedCsr<'b, 'e, 'b, 'g>,
    pred: BoundCsr<'b, 'b, 'g>,
    succ_slot: DenseSlice<'e, 'g, u32>,
    phi_begin: DenseSlice<'b, 'g, u32>,
    phi_end: DenseSlice<'b, 'g, u32>,
    phis: &'g [(u32, InstId)],
    valid_slots: DenseSlice<'c, 'g, ValidIdx<'s>>,
    candidate: DenseSlice<'s, 'g, u32>,
    keep_handler: Option<(DenseSlice<'s, 'g, u8>, DenseSlice<'b, 'g, u8>)>,
    current: DenseSliceMut<'c, 'm, Value>,
    undo: &'m mut Vec<(u32, Value)>,
    unwritten: &'m mut Vec<TempId>,
    repl: &'m mut Vec<Value>,
    remove: &'m mut Vec<u8>,
}
enum SlowStep<'s, 'c> {
    Load {
        inst: Instruction,
        slot: ValidIdx<'s>,
        cand: ValidIdx<'c>,
        next: InstId,
    },
    Store {
        inst: Instruction,
        slot: ValidIdx<'s>,
        cand: ValidIdx<'c>,
        from: Type,
        held: Type,
        next: InstId,
    },
}

impl<'b, 'e, 's, 'c, 'g, 'm> RenameContext<'b, 'e, 's, 'c, 'g, 'm> {
    fn append_value(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        mut inst: Instruction,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        let b = &mut *self.body;
        inst.location = location;
        let id = append_instruction(b, inst)?;
        let result = append_temp(b, inst.r#type, id)?;
        if let Some(slot) = b.instructions.get_mut(id as usize) {
            slot.result = result;
        }
        insert_after(b, block, *prev, id);
        vector::resize(self.remove, b.instructions.len(), 0)?;
        *prev = id;
        Ok(Value::temp(result))
    }
    fn rename_block(&mut self, block: ValidIdx<'b>) -> Result<(), BadAlloc> {
        let pb = self.phi_begin[block] as usize;
        let pe = self.phi_end[block] as usize;
        if pb != pe
            && let Some(block_phis) = self.phis.get(pb..pe)
        {
            for &(cand_raw, phi_id) in block_phis {
                let Some(c) = self.cands.get(cand_raw) else {
                    debug_assert!((cand_raw as usize) < self.cands.len());
                    continue;
                };
                let slot = self.valid_slots[c];
                if self.candidate[slot] == kNoId {
                    continue;
                }
                crate::compat::cpp_try!(vector::push(self.undo, (cand_raw, self.current[c])));
                if let Some(phi_inst) = self.body.instructions.get(phi_id as usize) {
                    self.current[c] = Value::temp(phi_inst.result);
                }
            }
        }
        let mut prev = kNoId;
        let mut i = self.blks.slice(&self.body.blocks)[block].first;
        loop {
            let slow = crate::compat::cpp_try!(IndexSpace::with3(
                self.body.instructions.len(),
                self.body.temps.len(),
                self.repl.len(),
                |insts, tmps, repls| -> Result<Option<SlowStep<'s, 'c>>, BadAlloc> {
                    let instructions = insts.slice(&self.body.instructions);
                    let temps = tmps.slice(&self.body.temps);
                    let slot_defs = self.slts.slice(&self.body.slots);
                    let mut remove_d = insts.slice_mut(self.remove);
                    let mut repl_d = repls.slice_mut(self.repl);
                    while let Some(idx) = insts.next_link(i) {
                        let at = &instructions[idx];
                        let next = at.next;
                        if at.op == Opcode::Load && at.ops[0].is(ValueKind::Slot) {
                            if let Some(s) = self.slts.get(at.ops[0].index)
                                && let Some(c) = self.cands.get(self.candidate[s])
                                && !self
                                    .keep_handler
                                    .is_some_and(|(ks, rh)| ks[s] != 0 && rh[block] != 0)
                            {
                                let held = slot_defs[s].r#type;
                                let cur = self.current[c];
                                if !cur.is(ValueKind::None)
                                    && (!cur.is_literal()
                                        || at.r#type.is_float() == cur.is(ValueKind::Float))
                                    && (at.r#type == held || !cur.is(ValueKind::Temp))
                                {
                                    if let Some(res) = repls.get(at.result) {
                                        repl_d[res] = cur;
                                    } else {
                                        debug_assert!((at.result as usize) < repls.len());
                                    }
                                    remove_d[idx] = 1;
                                } else {
                                    return Ok(Some(SlowStep::Load {
                                        inst: *at,
                                        slot: s,
                                        cand: c,
                                        next,
                                    }));
                                }
                            }
                        } else if at.op == Opcode::Store
                            && at.ops[1].is(ValueKind::Slot)
                            && let Some(s) = self.slts.get(at.ops[1].index)
                            && let Some(c) = self.cands.get(self.candidate[s])
                        {
                            let held = slot_defs[s].r#type;
                            let src = at.ops[0];
                            let from = if src.is(ValueKind::Temp) {
                                if let Some(st) = tmps.get(src.index) {
                                    temps[st].r#type
                                } else {
                                    debug_assert!((src.index as usize) < tmps.len());
                                    at.r#type
                                }
                            } else {
                                at.r#type
                            };
                            if from == held
                                && !(src.is(ValueKind::Integer) && held.kind() == TypeKind::I1)
                                && !(src.is_literal()
                                    && held.is_float()
                                    && !src.is(ValueKind::Float))
                            {
                                crate::compat::cpp_try!(vector::push(
                                    self.undo,
                                    (c.raw(), self.current[c]),
                                ));
                                self.current[c] = src;
                                if self.keep_handler.is_none_or(|(ks, _)| ks[s] == 0) {
                                    remove_d[idx] = 1;
                                }
                            } else {
                                return Ok(Some(SlowStep::Store {
                                    inst: *at,
                                    slot: s,
                                    cand: c,
                                    from,
                                    held,
                                    next,
                                }));
                            }
                        }
                        prev = i;
                        i = next;
                    }
                    Ok(None)
                },
            ));
            let Some(step) = slow else {
                break;
            };
            (i, prev) = crate::compat::cpp_try!(self.rename_memory_access(step, block, i, prev));
        }
        let succ = self.succ;
        let pred = self.pred;
        let succ_slot = self.succ_slot;
        let phi_begin = self.phi_begin;
        let phi_end = self.phi_end;
        let b = &mut *self.body;
        for e in succ.row_edges(block) {
            let s = succ.target(e);
            let pb = phi_begin[s] as usize;
            let pe = phi_end[s] as usize;
            if pb == pe {
                continue;
            }
            let Some(succ_phis) = self.phis.get(pb..pe) else {
                continue;
            };
            let pair = 2u32.wrapping_mul(succ_slot[e].wrapping_sub(pred.row_start(s)));
            for &(cand_raw, phi_id) in succ_phis {
                let Some(c) = self.cands.get(cand_raw) else {
                    debug_assert!((cand_raw as usize) < self.cands.len());
                    continue;
                };
                let slot = self.valid_slots[c];
                if self.candidate[slot] == kNoId {
                    continue;
                }
                let Some(phi) = b.instructions.get(phi_id as usize) else {
                    continue;
                };
                let (phi_type, phi_extra_first, phi_extra_count) =
                    (phi.r#type, phi.extra_first, phi.extra_count);
                if pair < phi_extra_count {
                    let off = phi_extra_first.wrapping_add(pair) as usize;
                    if let Some(op_pair) = b.operands.get_mut(off..off + 2)
                        && op_pair[0].index == block.raw()
                    {
                        let v = self.current[c];
                        if v.is(ValueKind::None) {
                            // Decided when every input is known.
                            continue;
                        }
                        let v = if phi_type.is_float() && v.is(ValueKind::Integer) {
                            phi_input(b, phi_type, v)?
                        } else {
                            v
                        };
                        if let Some(dst) = b.operands.get_mut(off + 1) {
                            *dst = v;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn rename_memory_access(
        &mut self,
        step: SlowStep<'s, 'c>,
        block: ValidIdx<'b>,
        mut i: u32,
        mut prev: u32,
    ) -> Result<(u32, u32), BadAlloc> {
        match step {
            SlowStep::Load {
                inst,
                slot: s,
                cand: c,
                next,
            } => {
                let b = &mut *self.body;
                let held = self.slts.slice(&b.slots)[s].r#type;
                if self.current[c].is(ValueKind::None) {
                    crate::compat::cpp_try!(vector::push(self.undo, (c.raw(), self.current[c]),));
                    self.current[c] = zero_of(b, held)?;
                    vector::push(self.unwritten, inst.result)?;
                }
                let val = if self.current[c].is_literal() {
                    crate::compat::cpp_try!(retyped_literal(b, self.current[c], inst.r#type))
                } else {
                    self.current[c]
                };
                if let Some(dst) = self.repl.get_mut(inst.result as usize) {
                    *dst = val;
                }
                if inst.r#type != held && self.current[c].is(ValueKind::Temp) {
                    let boolean_byte = held.kind() == TypeKind::I1;
                    let mut retype = make_instruction(
                        if boolean_byte {
                            Opcode::Convert
                        } else {
                            Opcode::Copy
                        },
                        inst.r#type,
                    );
                    retype.ops[0] = self.current[c];
                    if boolean_byte {
                        retype.sub = ConvertOp::ZExt.0;
                        set_convert_source_type(&mut retype, held);
                    }
                    retype.location = inst.location;
                    let id = crate::compat::cpp_try!(append_instruction(b, retype));
                    let result = crate::compat::cpp_try!(append_temp(b, inst.r#type, id));
                    if let Some(slot) = b.instructions.get_mut(id as usize) {
                        slot.result = result;
                    }
                    insert_after(b, block.raw(), prev, id);
                    crate::compat::cpp_try!(vector::resize(self.remove, b.instructions.len(), 0,));
                    crate::compat::cpp_try!(vector::resize(
                        self.repl,
                        b.temps.len(),
                        Value::none(),
                    ));
                    if let Some(dst) = self.repl.get_mut(inst.result as usize) {
                        *dst = Value::temp(result);
                    }
                    prev = id;
                }
                if let Some(dst) = self.remove.get_mut(i as usize) {
                    *dst = 1;
                }
                // The source overwrites both insertion-path prev assignments.
                let _ = prev;
                prev = i;
                i = next;
            }
            SlowStep::Store {
                inst,
                slot: s,
                cand: c,
                from,
                held,
                next,
            } => {
                crate::compat::cpp_try!(vector::push(self.undo, (c.raw(), self.current[c])));
                self.current[c] = inst.ops[0];
                if inst.ops[0].is(ValueKind::Integer) && held.kind() == TypeKind::I1 {
                    if let Some(&bits) = self.body.literals.get(inst.ops[0].index as usize) {
                        self.current[c] = crate::compat::cpp_try!(integer_value(
                            self.body,
                            normalize_integer(held, bits),
                        ));
                    }
                } else if inst.ops[0].is_literal() && (from.is_float() || held.is_float()) {
                    if from.is_float()
                        && inst.ops[0].is(ValueKind::Integer)
                        && let Some(lit) = self.body.literals.get(inst.ops[0].index as usize)
                    {
                        let bits =
                            crate::compat::cpp_try!(integer_as_float(from.kind(), lit, false,));
                        self.current[c] = crate::compat::cpp_try!(literal_value(
                            self.body,
                            ValueKind::Float,
                            from.kind(),
                            bits,
                        ));
                    }
                    let cur = self.current[c];
                    self.current[c] =
                        crate::compat::cpp_try!(retyped_literal(self.body, cur, held));
                } else if from != held {
                    let bits_from = held_bits(from);
                    let bits_to = held_bits(held);
                    let mut value = inst.ops[0];
                    let mut ty = from;
                    if bits_from != bits_to {
                        ty = integer_view(held);
                        let mut convert = make_instruction(Opcode::Convert, ty);
                        convert.sub = if bits_from > bits_to {
                            ConvertOp::Trunc.0
                        } else if signed_kind(from) {
                            ConvertOp::SExt.0
                        } else {
                            ConvertOp::ZExt.0
                        };
                        set_convert_source_type(&mut convert, integer_view(from));
                        convert.ops[0] = value;
                        value =
                            self.append_value(block.raw(), &mut prev, convert, inst.location)?;
                    }
                    if ty != held {
                        let mut retype = make_instruction(Opcode::Copy, held);
                        retype.ops[0] = value;
                        value = self.append_value(block.raw(), &mut prev, retype, inst.location)?;
                    }
                    self.current[c] = value;
                }
                if self.keep_handler.is_none_or(|(ks, _)| ks[s] == 0)
                    && let Some(dst) = self.remove.get_mut(i as usize)
                {
                    *dst = 1;
                }
                // The source overwrites both insertion-path prev assignments.
                let _ = prev;
                prev = i;
                i = next;
            }
        }

        Ok((i, prev))
    }
}
// The vectors are declared in reverse source member order: Rust field
// destruction then releases them in the source's reverse member order.
// The pass borrows its context for its whole life and reaches the body, the
// graph and the statistics through it.
struct SlotPromotion<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    reached_from_handler: Vec<u8>,
    keep_handler_slot: Vec<u8>,
    accessed: Vec<u8>,
    remove: Vec<u8>,
    repl: Vec<Value>,
    undo: Vec<(u32, Value)>,
    /// The loads that found nothing in their slot.
    unwritten: Vec<TempId>,
    current: Vec<Value>,
    phis: Vec<(u32, InstId)>,
    phi_first: Vec<u32>,
    succ_slot: Vec<u32>,
    // OwnedCsr drops targets (`df`) before offsets (`df_first`), matching C++ order.
    df: OwnedCsr,
    slots: Vec<SlotId>,
    candidate: Vec<u32>,
    phi_inputs: u64,
    phi_budget: u64,
    kept_body: bool,
}
#[derive(Default)]
struct Pool {
    candidate: Vec<u32>,
    df: OwnedCsr,
    succ_slot: Vec<u32>,
    phi_first: Vec<u32>,
    slots: Vec<SlotId>,
    phis: Vec<(u32, InstId)>,
    current: Vec<Value>,
    repl: Vec<Value>,
    undo: Vec<(u32, Value)>,
    remove: Vec<u8>,
    accessed: Vec<u8>,
}
impl HeldBody for SlotPromotion<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.c.body
    }
    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.c.body
    }
}

struct PhiBuffers<'a> {
    live: &'a mut Option<Vec<u32>>,
    defined: &'a mut Option<Vec<u32>>,
    live_work: &'a mut Option<Vec<BlockId>>,
    placements: &'a mut Option<Vec<(BlockId, (u32, InstId))>>,
    placed: &'a mut Option<Vec<u32>>,
    queued: &'a mut Option<Vec<u32>>,
    work: &'a mut Option<Vec<BlockId>>,
    wanted: &'a mut Option<Vec<(BlockId, u32)>>,
    phi_fill: &'a mut Option<Vec<u32>>,
}
impl<'a, 'ctx> SlotPromotion<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            candidate: Vec::new(),
            slots: Vec::new(),
            df: OwnedCsr::default(),
            succ_slot: Vec::new(),
            phi_first: Vec::new(),
            phis: Vec::new(),
            current: Vec::new(),
            undo: Vec::new(),
            unwritten: Vec::new(),
            repl: Vec::new(),
            remove: Vec::new(),
            phi_inputs: 0,
            phi_budget: 0,
            accessed: Vec::new(),
            keep_handler_slot: Vec::new(),
            reached_from_handler: Vec::new(),
            kept_body: false,
        }
    }
    fn exchange(&mut self, pool: &mut Pool) {
        vector::swap(&mut self.candidate, &mut pool.candidate);
        std::mem::swap(&mut self.df, &mut pool.df);
        vector::swap(&mut self.succ_slot, &mut pool.succ_slot);
        vector::swap(&mut self.phi_first, &mut pool.phi_first);
        vector::swap(&mut self.slots, &mut pool.slots);
        vector::swap(&mut self.phis, &mut pool.phis);
        vector::swap(&mut self.current, &mut pool.current);
        vector::swap(&mut self.repl, &mut pool.repl);
        vector::swap(&mut self.undo, &mut pool.undo);
        vector::swap(&mut self.remove, &mut pool.remove);
        vector::swap(&mut self.accessed, &mut pool.accessed);
    }
    fn kept_body(&self) -> bool {
        self.kept_body
    }
    fn any_accessed(&self) -> bool {
        IndexSpace::with(self.c.body.slots.len(), |slts| {
            let candidate = slts.slice(&self.candidate);
            let accessed = slts.slice(&self.accessed);
            for &s in &self.slots {
                if let Some(s) = slts.get(s)
                    && candidate[s] != kNoId
                    && accessed[s] != 0
                {
                    return true;
                }
            }
            false
        })
    }
    #[cold]
    #[inline(never)]
    fn exclude_handler_state(&mut self, ok: &mut [u8]) -> Result<(), BadAlloc> {
        let n = self.c.cfg.block_count as usize;
        let any = IndexSpace::with(n, |blks| {
            let flags = blks.slice(&self.c.cfg.flags);
            let mut any = false;
            for &b in &self.c.body.layout {
                if let Some(b) = blks.get(b) {
                    any = any || flags[b] & BF_HANDLER != 0;
                }
            }
            any
        });
        if !any {
            return Ok(());
        }
        let mut reached = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut reached, n, 0u8));
        let mut work = Vec::new();
        let mut fallback = false;
        let slots = self.c.body.slots.len();
        let mut unseen = Vec::new();
        let mut depth = Vec::new();
        crate::compat::cpp_try!(IndexSpace::with3(
            n,
            self.c.body.instructions.len(),
            slots,
            |blks, insts, slts| -> Result<(), BadAlloc> {
                let body = &*self.c.body;
                let cfg = &self.c.cfg;
                let flags = blks.slice(&cfg.flags);
                let succ = cfg.succ.bind(blks, blks);
                let handler = cfg.handler.bind(blks, blks);
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let mut reached_d = blks.slice_mut(&mut reached);
                let mut work_v = blks.bounded_vec(&mut work);
                for &raw_b in &body.layout {
                    let b = blks.expect(raw_b);
                    if flags[b] & BF_HANDLER != 0 {
                        reached_d[b] = 1;
                        crate::compat::cpp_try!(work_v.push(b));
                    }
                }
                while let Some(b) = work_v.pop() {
                    for &s in succ.row(b) {
                        if reached_d[s] == 0 && flags[s] & BF_PLACED != 0 {
                            reached_d[s] = 1;
                            crate::compat::cpp_try!(work_v.push(s));
                        }
                    }
                    for &s in handler.row(b) {
                        if reached_d[s] == 0 && flags[s] & BF_PLACED != 0 {
                            reached_d[s] = 1;
                            crate::compat::cpp_try!(work_v.push(s));
                        }
                    }
                }
                crate::compat::cpp_try!(vector::assign(&mut unseen, slots, 0u8));
                crate::compat::cpp_try!(vector::assign(&mut depth, n, kNoId));
                let mut unseen_d = slts.slice_mut(&mut unseen);
                let mut depth_d = blks.slice_mut(&mut depth);
                let entry = blks.expect(body.layout[0]);
                depth_d[entry] = 0;
                crate::compat::cpp_try!(work_v.push(entry));
                while !fallback {
                    let Some(b) = work_v.pop() else {
                        break;
                    };
                    let mut d = depth_d[b];
                    let mut opened = false;
                    let mut i = blocks[b].first;
                    while !fallback {
                        let Some(idx) = insts.get(i) else {
                            debug_assert_eq!(i, kNoId);
                            break;
                        };
                        let inst = &instructions[idx];
                        if inst.op == Opcode::EhTry || inst.op == Opcode::EhCleanup {
                            d = d.wrapping_add(1);
                            opened = true;
                        } else if inst.op == Opcode::EhEnd {
                            if d == 0 {
                                fallback = true;
                            } else {
                                d = d.wrapping_sub(1);
                            }
                        } else if inst.op == Opcode::Store
                            && inst.ops[1].is(ValueKind::Slot)
                            && (d != 0 || opened)
                        {
                            unseen_d[slts.expect(inst.ops[1].index)] = 1;
                        }
                        i = inst.next;
                    }
                    for &s in succ.row(b) {
                        if depth_d[s] == kNoId {
                            depth_d[s] = d;
                            crate::compat::cpp_try!(work_v.push(s));
                        } else if depth_d[s] != d {
                            fallback = true;
                        }
                    }
                }
                for &raw_b in &body.layout {
                    let b = blks.expect(raw_b);
                    fallback = fallback || (flags[b] & BF_HANDLER != 0 && depth_d[b] != kNoId);
                }
                Ok(())
            },
        ));
        let mut loaded = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut loaded, slots, 0u8));
        let mut normal_loads = Vec::new();
        if !fallback && self.c.level >= 3 && !is_wasm(self.c.program().target) {
            crate::compat::cpp_try!(vector::assign(&mut normal_loads, slots, 0u8));
        }
        let mut clear_normal = false;
        IndexSpace::with3(
            n,
            self.c.body.instructions.len(),
            slots,
            |blks, insts, slts| {
                let body = &*self.c.body;
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let reached_d = blks.slice(&reached);
                let depth_d = blks.slice(&depth);
                let mut unseen_d = slts.slice_mut(&mut unseen);
                let mut loaded_d = slts.slice_mut(&mut loaded);
                let mut normal_loads_d =
                    (!normal_loads.is_empty()).then(|| slts.slice_mut(&mut normal_loads));
                for &raw_b in &body.layout {
                    let b = blks.expect(raw_b);
                    let mut i = blocks[b].first;
                    while let Some(idx) = insts.get(i) {
                        let inst = &instructions[idx];
                        if inst.op == Opcode::Store
                            && inst.ops[1].is(ValueKind::Slot)
                            && depth_d[b] == kNoId
                        {
                            unseen_d[slts.expect(inst.ops[1].index)] = 1;
                        }
                        if inst.op == Opcode::FrameAddress {
                            normal_loads_d = None;
                            clear_normal = true;
                        }
                        if inst.op == Opcode::Load && inst.ops[0].is(ValueKind::Slot) {
                            let slot = slts.expect(inst.ops[0].index);
                            if reached_d[b] != 0 {
                                loaded_d[slot] = 1;
                            } else if let Some(ref mut nl) = normal_loads_d
                                && depth_d[b] != kNoId
                                && nl[slot] < 2
                            {
                                nl[slot] += 1;
                            }
                        }
                        i = inst.next;
                    }
                    debug_assert_eq!(i, kNoId);
                }
            },
        );
        if clear_normal {
            normal_loads.clear();
        }
        let mut relevant = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut relevant, slots, kNoId));
        let mut at_stake = Vec::new();
        crate::compat::cpp_try!(IndexSpace::with(slots, |slts| -> Result<(), BadAlloc> {
            let ok_d = slts.slice(ok);
            let loaded_d = slts.slice(&loaded);
            let unseen_d = slts.slice(&unseen);
            let mut relevant_d = slts.slice_mut(&mut relevant);
            for s in slts.iter() {
                if ok_d[s] != 0 && loaded_d[s] != 0 && (unseen_d[s] != 0 || fallback) {
                    relevant_d[s] = at_stake.len() as u32;
                    crate::compat::cpp_try!(vector::push(&mut at_stake, s.raw()));
                }
            }
            Ok(())
        }));
        if at_stake.is_empty() {
            return Ok(());
        }
        let mut live = Vec::new();
        if !crate::compat::cpp_try!(self.handler_liveness(
            &reached,
            &relevant,
            at_stake.len() as u32,
            &mut live,
        )) {
            crate::compat::cpp_try!(vector::assign(&mut live, at_stake.len(), 1));
        }
        for (&slot_raw, &is_live) in at_stake.iter().zip(&live) {
            if is_live != 0 {
                let slot = slot_raw as usize;
                let keep_normal = !normal_loads.is_empty()
                    && normal_loads.get(slot).copied().unwrap_or(0) >= 2
                    && self
                        .c
                        .body
                        .slots
                        .get(slot)
                        .is_some_and(|s| s.r#type.is_pointer());
                if !keep_normal {
                    if let Some(o) = ok.get_mut(slot) {
                        *o = 0;
                    }
                    continue;
                }
                if self.keep_handler_slot.is_empty() {
                    crate::compat::cpp_try!(vector::assign(&mut self.keep_handler_slot, slots, 0,));
                }
                if let Some(k) = self.keep_handler_slot.get_mut(slot) {
                    *k = 1;
                }
            }
        }
        if !self.keep_handler_slot.is_empty() {
            vector::swap(&mut self.reached_from_handler, &mut reached);
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    fn handler_liveness(
        &self,
        reached: &[u8],
        relevant: &[u32],
        count: u32,
        live: &mut Vec<u8>,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        let cfg = &self.c.cfg;
        let budget_bits = 1u64 << 22;
        let words = count.wrapping_add(63) / 64;
        let mut dense = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut dense, cfg.block_count as usize, kNoId));
        IndexSpace::with2(
            cfg.block_count as usize,
            body.instructions.len(),
            |blks, insts| -> Result<bool, BadAlloc> {
                let mut blocks = Vec::new();
                let reached_d = blks.slice(reached);
                let mut dense_mut = blks.slice_mut(&mut dense);
                for &raw_b in &body.layout {
                    let b = blks.expect(raw_b);
                    if reached_d[b] != 0 {
                        dense_mut[b] = blocks.len() as u32;
                        crate::compat::cpp_try!(vector::push(&mut blocks, b));
                    }
                }
                if (blocks.len() as u64)
                    .wrapping_mul(words as u64)
                    .wrapping_mul(64)
                    > budget_bits
                {
                    return Ok(false);
                }
                let n = blocks.len();
                let words_usize = words as usize;
                let mut exposed = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut exposed, n * words_usize, 0u64));
                let mut killed = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut killed, n * words_usize, 0u64));
                let mut input = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut input, n * words_usize, 0u64));
                let dense_d = dense_mut.into_shared();
                let blk_defs = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let flags = blks.slice(&cfg.flags);
                let succ = cfg.succ.bind(blks, blks);
                let handler = cfg.handler.bind(blks, blks);
                IndexSpace::with(n, |ds| -> Result<bool, BadAlloc> {
                    let blocks_d = ds.slice(&blocks);
                    for d in ds.iter() {
                        let base = d.usize() * words_usize;
                        let mut i = blk_defs[blocks_d[d]].first;
                        while let Some(idx) = insts.get(i) {
                            let inst = &instructions[idx];
                            let load = inst.op == Opcode::Load && inst.ops[0].is(ValueKind::Slot);
                            let store = inst.op == Opcode::Store && inst.ops[1].is(ValueKind::Slot);
                            if load || store {
                                let r = relevant[inst.ops[if load { 0 } else { 1 }].index as usize];
                                if r != kNoId {
                                    let bit = 1u64 << (r % 64);
                                    let word_idx = base + (r / 64) as usize;
                                    let k = &mut killed[word_idx];
                                    if load && *k & bit == 0 {
                                        exposed[word_idx] |= bit;
                                    }
                                    if store {
                                        *k |= bit;
                                    }
                                }
                            }
                            i = inst.next;
                        }
                        debug_assert_eq!(i, kNoId);
                    }
                    let mut preds = Vec::new();
                    crate::compat::cpp_try!(preds.try_reserve_exact(n).map_err(|_| BadAlloc));
                    preds.resize_with(n, Vec::new);
                    {
                        let mut preds_d = ds.slice_mut(&mut preds);
                        for d in ds.iter() {
                            let b = blocks_d[d];
                            for &s in succ.row(b) {
                                if let Some(sd) = ds.get(dense_d[s]) {
                                    crate::compat::cpp_try!(vector::push(&mut preds_d[sd], d));
                                }
                            }
                            for &s in handler.row(b) {
                                if let Some(sd) = ds.get(dense_d[s]) {
                                    crate::compat::cpp_try!(vector::push(&mut preds_d[sd], d));
                                }
                            }
                        }
                    }
                    let preds_d = ds.slice(&preds);
                    let mut work = Vec::new();
                    let mut queued = Vec::new();
                    crate::compat::cpp_try!(vector::assign(&mut queued, n, 1u8));
                    let mut work_v = ds.bounded_vec(&mut work);
                    let mut queued_d = ds.slice_mut(&mut queued);
                    for d in ds.iter().rev() {
                        crate::compat::cpp_try!(work_v.push(d));
                        let base = d.usize() * words_usize;
                        input[base..base + words_usize]
                            .copy_from_slice(&exposed[base..base + words_usize]);
                    }
                    while let Some(d) = work_v.pop() {
                        queued_d[d] = 0;
                        let d_off = d.usize() * words_usize;
                        for &p in &preds_d[d] {
                            if p == d {
                                continue;
                            }
                            let p_off = p.usize() * words_usize;
                            let (d_in, p_in) = if d_off < p_off {
                                let (lo, hi) = input.split_at_mut(p_off);
                                (&lo[d_off..d_off + words_usize], &mut hi[..words_usize])
                            } else {
                                let (lo, hi) = input.split_at_mut(d_off);
                                (&hi[..words_usize], &mut lo[p_off..p_off + words_usize])
                            };
                            let p_kill = &killed[p_off..p_off + words_usize];
                            let mut grew = false;
                            for ((p_in_w, &d_in_w), &p_kill_w) in
                                p_in.iter_mut().zip(d_in).zip(p_kill)
                            {
                                let add = d_in_w & !p_kill_w & !*p_in_w;
                                if add != 0 {
                                    *p_in_w |= add;
                                    grew = true;
                                }
                            }
                            if grew && queued_d[p] == 0 {
                                queued_d[p] = 1;
                                crate::compat::cpp_try!(work_v.push(p));
                            }
                        }
                    }
                    crate::compat::cpp_try!(vector::assign(live, count as usize, 0));
                    let live_d = &mut live[..count as usize];
                    for d in ds.iter() {
                        if flags[blocks_d[d]] & BF_HANDLER != 0 {
                            let row =
                                &input[d.usize() * words_usize..(d.usize() + 1) * words_usize];
                            for (w, &bits) in row.iter().enumerate() {
                                if bits == 0 {
                                    continue;
                                }
                                let base = w * 64;
                                let end = (base + 64).min(count as usize);
                                for (k, out) in live_d[base..end].iter_mut().enumerate() {
                                    if (bits >> k) & 1 != 0 {
                                        *out = 1;
                                    }
                                }
                            }
                        }
                    }
                    Ok(true)
                })
            },
        )
    }
    #[inline(never)]
    fn classify(&mut self, scratch: &mut Scratch) -> Result<(), BadAlloc> {
        let slots = self.c.body.slots.len();
        let ok = retained(&mut scratch.ok, 1);
        crate::compat::cpp_try!(vector::assign(ok, slots, 1));
        crate::compat::cpp_try!(vector::assign(&mut self.accessed, slots, 0));
        let accessed = IndexSpace::with4(
            self.c.body.blocks.len(),
            self.c.body.instructions.len(),
            slots,
            self.c.body.temps.len(),
            |blks, insts, slts, tmps| -> bool {
                let body = &*self.c.body;
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let slot_defs = slts.slice(&body.slots);
                let temps = tmps.slice(&body.temps);
                let operands = &body.operands;
                let mut ok_d = slts.slice_mut(ok);
                let mut accessed_d = slts.slice_mut(&mut self.accessed);
                for s in slts.iter() {
                    ok_d[s] = u8::from(slot_defs[s].r#type.is_phi_type());
                }
                for &raw_b in &body.layout {
                    let Some(b) = blks.get(raw_b) else {
                        debug_assert!((raw_b as usize) < blks.len());
                        continue;
                    };
                    let mut i = blocks[b].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = &instructions[idx];
                        let v0 = inst.ops[0];
                        if v0.is(ValueKind::Slot)
                            && let Some(s) = slts.get(v0.index)
                        {
                            let t = slot_defs[s].r#type;
                            accessed_d[s] = 1;
                            let typed = inst.r#type == t
                                || integer_twins(inst.r#type, t)
                                || float_twins(inst.r#type, t);
                            let boolean_byte = t.kind() == TypeKind::I1
                                && matches!(inst.r#type.kind(), TypeKind::I8 | TypeKind::U8);
                            let load = inst.op == Opcode::Load
                                && inst.flags & IF_VOLATILE.0 == 0
                                && (typed || boolean_byte);
                            if !load {
                                ok_d[s] = 0;
                            }
                        }
                        let v1 = inst.ops[1];
                        if v1.is(ValueKind::Slot)
                            && let Some(s) = slts.get(v1.index)
                        {
                            let t = slot_defs[s].r#type;
                            accessed_d[s] = 1;
                            let typed = inst.r#type == t
                                || integer_twins(inst.r#type, t)
                                || float_twins(inst.r#type, t);
                            let store = inst.op == Opcode::Store
                                && inst.flags & IF_VOLATILE.0 == 0
                                && typed
                                && !v0.is(ValueKind::Slot)
                                && storable_dense(tmps, temps, inst);
                            if !store {
                                ok_d[s] = 0;
                            }
                        }
                        let v2 = inst.ops[2];
                        if v2.is(ValueKind::Slot)
                            && let Some(s) = slts.get(v2.index)
                        {
                            accessed_d[s] = 1;
                            ok_d[s] = 0;
                        }
                        if inst.extra_count != 0 {
                            let first = inst.extra_first as usize;
                            let end = first.wrapping_add(inst.extra_count as usize);
                            if let Some(extra) = operands.get(first..end) {
                                for v in extra {
                                    if v.is(ValueKind::Slot)
                                        && let Some(s) = slts.get(v.index)
                                    {
                                        accessed_d[s] = 1;
                                        ok_d[s] = 0;
                                    }
                                }
                            }
                        }
                        i = inst.next;
                    }
                }
                for s in slts.iter() {
                    if ok_d[s] != 0 && accessed_d[s] != 0 {
                        return true;
                    }
                }
                false
            },
        );
        if accessed {
            crate::compat::cpp_try!(self.exclude_handler_state(ok));
        }
        crate::compat::cpp_try!(vector::assign(&mut self.candidate, slots, kNoId));
        self.slots.clear();
        IndexSpace::with(slots, |slts| -> Result<(), BadAlloc> {
            let ok_d = slts.slice(ok);
            let mut candidate = slts.slice_mut(&mut self.candidate);
            for s in slts.iter() {
                if ok_d[s] != 0 {
                    candidate[s] = self.slots.len() as u32;
                    crate::compat::cpp_try!(vector::push(&mut self.slots, s.raw()));
                }
            }
            Ok(())
        })
    }
    #[inline(never)]
    fn dominance_frontiers<'b>(
        &mut self,
        blks: IndexSpace<'b>,
        handler_preds: BoundCsr<'b, 'b, '_>,
        found: &mut Vec<(BlockId, BlockId)>,
        last: &mut Vec<BlockId>,
    ) -> Result<(), BadAlloc> {
        let cfg = &self.c.cfg;
        found.clear();
        crate::compat::cpp_try!(vector::assign(last, blks.len(), kNoId));
        let rpo = cfg.rpo.bind(blks);
        let pred = cfg.pred.bind(blks, blks);
        let flags = blks.slice(&cfg.flags);
        let idom = cfg.idom.bind_dense(blks, blks);
        {
            let mut last_d = blks.slice_mut(last);
            for &b in rpo {
                let preds = pred.row(b);
                // A cleanup can join several throw sites without any normal
                // predecessors. A live phi there must prevent promotion.
                let exceptional = handler_preds.row(b);
                if preds.len() + exceptional.len() < 2 {
                    continue;
                }
                let stop = idom[b];
                for &p in preds.iter().chain(exceptional) {
                    if flags[p] & BF_REACHABLE == 0 {
                        continue;
                    }
                    let mut runner = p.opt();
                    while let Some(r) = runner.get() {
                        if runner == stop {
                            break;
                        }
                        if last_d[r] != b.raw() {
                            last_d[r] = b.raw();
                            crate::compat::cpp_try!(vector::push(found, (r.raw(), b.raw())));
                        }
                        runner = idom[r];
                    }
                }
            }
        }
        crate::compat::cpp_try!(self.df.build_counted_with_scratch(
            blks,
            blks,
            last,
            |counts| {
                for &(from, _) in found.iter() {
                    if let Some(f0) = blks.get(from) {
                        let c = &mut counts[f0];
                        *c = c.wrapping_add(1);
                    } else {
                        debug_assert!((from as usize) < blks.len());
                    }
                }
            },
            || {},
            |writer| -> Result<(), BadAlloc> {
                for &(from, to) in found.iter() {
                    if let (Some(f0), Some(t0)) = (blks.get(from), blks.get(to)) {
                        writer.put(f0, t0);
                    } else {
                        debug_assert!((from as usize) < blks.len() && (to as usize) < blks.len());
                    }
                }
                Ok(())
            },
        ));
        Ok(())
    }
    #[inline(never)]
    fn place_phis(&mut self, scratch: &mut Scratch) -> Result<(), BadAlloc> {
        let n = self.c.cfg.block_count as usize;
        let num_slots = self.c.body.slots.len();
        let count = self.slots.len();
        self.phi_inputs = 0;
        let mut phi_budget = 4096u64;
        IndexSpace::with2(
            self.c.body.blocks.len(),
            self.c.body.instructions.len(),
            |blks, insts| {
                let body = &*self.c.body;
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                for &raw_b in &body.layout {
                    let Some(block) = blks.get(raw_b) else {
                        debug_assert!((raw_b as usize) < blks.len());
                        continue;
                    };
                    let mut i = blocks[block].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = &instructions[idx];
                        phi_budget =
                            phi_budget.wrapping_add(if inst.op == Opcode::Phi { 0 } else { 4 });
                        i = inst.next;
                    }
                }
            },
        );
        self.phi_budget = phi_budget;
        let stores = retained(&mut scratch.stores, 4);
        let reads = retained(&mut scratch.reads, 19);
        stores.clear();
        reads.clear();
        let exposed = retained(&mut scratch.exposed, 5);
        let stored_in = retained(&mut scratch.stored_in, 6);
        crate::compat::cpp_try!(vector::assign(exposed, count, 0));
        crate::compat::cpp_try!(vector::assign(stored_in, count, kNoId));
        crate::compat::cpp_try!(IndexSpace::with4(
            n,
            self.c.body.instructions.len(),
            num_slots,
            count,
            |blks, insts, slts, cands| -> Result<(), BadAlloc> {
                let body = &*self.c.body;
                let cfg = &self.c.cfg;
                let rpo = cfg.rpo.bind(blks);
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let candidate = slts.slice(&self.candidate);
                let mut exposed_d = cands.slice_mut(exposed);
                let mut stored_in_d = cands.slice_mut(stored_in);
                let keep_handler = (!self.keep_handler_slot.is_empty()).then(|| {
                    (
                        slts.slice(&self.keep_handler_slot),
                        blks.slice(&self.reached_from_handler),
                    )
                });
                for &block in rpo {
                    let mut i = blocks[block].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = &instructions[idx];
                        if inst.op == Opcode::Load && inst.ops[0].is(ValueKind::Slot) {
                            if let Some(s) = slts.get(inst.ops[0].index)
                                && let Some(c) = cands.get(candidate[s])
                                && stored_in_d[c] != block.raw()
                                && !keep_handler
                                    .is_some_and(|(ks, rh)| ks[s] != 0 && rh[block] != 0)
                            {
                                exposed_d[c] = 1;
                                crate::compat::cpp_try!(vector::push(
                                    reads,
                                    (c.raw(), block.raw()),
                                ));
                            }
                        } else if inst.op == Opcode::Store
                            && inst.ops[1].is(ValueKind::Slot)
                            && let Some(s) = slts.get(inst.ops[1].index)
                            && let Some(c) = cands.get(candidate[s])
                        {
                            if stored_in_d[c] != block.raw() {
                                crate::compat::cpp_try!(vector::push(
                                    stores,
                                    (c.raw(), block.raw()),
                                ));
                            }
                            stored_in_d[c] = block.raw();
                        }
                        i = inst.next;
                    }
                }
                Ok(())
            },
        ));
        let def_first = retained(&mut scratch.def_first, 7);
        let read_first = retained(&mut scratch.read_first, 20);
        let defs = retained(&mut scratch.defs, 8);
        let read_blocks = retained(&mut scratch.read_blocks, 21);
        IndexSpace::with3(
            n,
            num_slots,
            count,
            |blks, slts, cands| -> Result<(), BadAlloc> {
                with_candidate_blocks(cands, blks, stores, def_first, defs, |def_csr| {
                    with_candidate_blocks(cands, blks, reads, read_first, read_blocks, |read_csr| {
                        let handlers = retained(&mut scratch.handlers, 22);
                        let handler_first = retained(&mut scratch.handler_first, 23);
                        let handler_preds = retained(&mut scratch.handler_preds, 24);
                        handlers.clear();
                        {
                            let cfg = &self.c.cfg;
                            let rpo = cfg.rpo.bind(blks);
                            let handler = cfg.handler.bind(blks, blks);
                            for &block in rpo {
                                for &h in handler.row(block) {
                                    crate::compat::cpp_try!(vector::push(
                                        handlers,
                                        (h.raw(), block.raw()),
                                    ));
                                }
                            }
                        }
                        with_candidate_blocks(
                            blks,
                            blks,
                            handlers,
                            handler_first,
                            handler_preds,
                            |handler_pred_csr| {
                                self.dominance_frontiers(
                                    blks,
                                    handler_pred_csr,
                                    retained(&mut scratch.found, 2),
                                    retained(&mut scratch.last, 3),
                                )?;
                                self.place_candidates(
                                    (blks, slts, cands),
                                    (def_csr, read_csr),
                                    handler_pred_csr,
                                    exposed,
                                    PhiBuffers {
                                        live: &mut scratch.live,
                                        defined: &mut scratch.defined,
                                        live_work: &mut scratch.live_work,
                                        placements: &mut scratch.placements,
                                        placed: &mut scratch.placed,
                                        queued: &mut scratch.queued,
                                        work: &mut scratch.work,
                                        wanted: &mut scratch.wanted,
                                        phi_fill: &mut scratch.phi_fill,
                                    },
                                )
                            },
                        )
                    })
                })
            },
        )
    }

    fn place_candidates<'b, 's, 'c>(
        &mut self,
        (blks, slts, cands): (IndexSpace<'b>, IndexSpace<'s>, IndexSpace<'c>),
        (def_csr, read_csr): (BoundCsr<'c, 'b, '_>, BoundCsr<'c, 'b, '_>),
        handler_pred_csr: BoundCsr<'b, 'b, '_>,
        exposed: &[u8],
        scratch: PhiBuffers<'_>,
    ) -> Result<(), BadAlloc> {
        let n = blks.len();
        let live = retained(scratch.live, 25);
        let defined = retained(scratch.defined, 26);
        let live_work = retained(scratch.live_work, 27);
        crate::compat::cpp_try!(vector::assign(live, n, kNoId));
        crate::compat::cpp_try!(vector::assign(defined, n, kNoId));
        let mut live_budget = 8u64.wrapping_mul(
            (self.c.body.instructions.len() as u64)
                .wrapping_add(self.c.cfg.succ.targets().len() as u64)
                .wrapping_add(1),
        );
        let placements = retained(scratch.placements, 10);
        let placed = retained(scratch.placed, 11);
        let queued = retained(scratch.queued, 12);
        let work = retained(scratch.work, 13);
        let wanted = retained(scratch.wanted, 14);
        let valid_slots = slts.validate_slice(&self.slots);
        let (first_new_field, pressure_loops, mut room) =
            self.float_phi_room(blks, slts, valid_slots)?;
        let mut conditional = Vec::new();
        placements.clear();
        crate::compat::cpp_try!(vector::assign(placed, n, kNoId));
        crate::compat::cpp_try!(vector::assign(queued, n, kNoId));
        work.clear();
        wanted.clear();
        {
            let cfg = &self.c.cfg;
            let body = &mut *self.c.body;
            let stats = &mut *self.c.stats;
            let df = self.df.bind(blks, blks);
            let pred = cfg.pred.bind(blks, blks);
            let flags = blks.slice(&cfg.flags);
            let innermost_d = (!pressure_loops.innermost.is_empty())
                .then(|| blks.slice(&pressure_loops.innermost));
            let mut placed_d = blks.slice_mut(placed);
            let mut queued_d = blks.slice_mut(queued);
            let mut defined_d = blks.slice_mut(defined);
            let mut live_d = blks.slice_mut(live);
            let mut live_work_v = blks.bounded_vec(live_work);
            let exposed_d = cands.slice(exposed);
            let slots_d = cands.slice(valid_slots);
            let mut candidate_d = slts.slice_mut(&mut self.candidate);
            for c in cands.iter() {
                if exposed_d[c] == 0 {
                    continue;
                }
                let pruned = crate::compat::cpp_try!(mark_live(
                    c,
                    (def_csr, read_csr),
                    (pred, handler_pred_csr),
                    &mut live_budget,
                    &mut live_d,
                    &mut defined_d,
                    &mut live_work_v,
                ));
                wanted.clear();
                let def_row = def_csr.row(c);
                crate::compat::cpp_try!(vector::reserve(work, def_row.len()));
                let mut work_v = blks.bounded_vec(work);
                let c_raw = c.raw();
                for &block in def_row {
                    queued_d[block] = c_raw;
                    crate::compat::cpp_try!(work_v.push(block));
                }
                let mut rejected = false;
                while !rejected {
                    let Some(block) = work_v.pop() else {
                        break;
                    };
                    for &f in df.row(block) {
                        if placed_d[f] == c_raw || (pruned && live_d[f] != c_raw) {
                            continue;
                        }
                        if flags[f] & (BF_HANDLER | BF_ADDRESS) != 0 {
                            rejected = true;
                            break;
                        }
                        placed_d[f] = c_raw;
                        crate::compat::cpp_try!(vector::push(wanted, (f.raw(), c_raw),));
                        if queued_d[f] != c_raw {
                            queued_d[f] = c_raw;
                            crate::compat::cpp_try!(work_v.push(f));
                        }
                    }
                }
                let slot = slots_d[c];
                let slot_info = slts.slice(&body.slots)[slot];
                conditional.clear();
                if let Some(inner) = innermost_d
                    && slot_info.kind == SlotKind::Field
                    && slot_info.r#type.is_float()
                {
                    for w in wanted.iter() {
                        let Some(wb) = blks.get(w.0) else {
                            continue;
                        };
                        let lp = inner[wb];
                        let Some(lp_info) = pressure_loops.loops.get(lp as usize) else {
                            continue;
                        };
                        if lp_info.header == w.0 {
                            continue;
                        }
                        if slot.raw() < first_new_field
                            || room.get(lp as usize).copied().unwrap_or(0) == 0
                        {
                            rejected = true;
                            break;
                        }
                        if !conditional.contains(&lp) {
                            crate::compat::cpp_try!(vector::push(&mut conditional, lp,));
                        }
                    }
                }
                let mut inputs = 0u64;
                for &w in wanted.iter() {
                    if let Some(wb) = blks.get(w.0) {
                        inputs = inputs.wrapping_add(pred.row_len(wb) as u64);
                    }
                }
                if rejected || self.phi_inputs.wrapping_add(inputs) > self.phi_budget {
                    candidate_d[slot] = kNoId;
                    continue;
                }
                for &lp in &conditional {
                    if let Some(rem) = room.get_mut(lp as usize) {
                        *rem -= 1;
                    }
                }
                self.phi_inputs = self.phi_inputs.wrapping_add(inputs);
                let t = slot_info.r#type;
                for &w in wanted.iter() {
                    let Some(wb) = blks.get(w.0) else {
                        continue;
                    };
                    let mut pairs = Vec::new();
                    for &p in pred.row(wb) {
                        crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(p.raw()),));
                        crate::compat::cpp_try!(vector::push(&mut pairs, Value::none(),));
                    }
                    let mut phi = make_instruction(Opcode::Phi, t);
                    phi.extra_first =
                        crate::compat::cpp_try!(append_operands(body, &pairs, pairs.len() as u32,));
                    phi.extra_count = pairs.len() as u32;
                    let id = crate::compat::cpp_try!(append_instruction(body, phi));
                    let result = crate::compat::cpp_try!(append_temp(body, t, id));
                    if let Some(inst) = body.instructions.get_mut(id as usize) {
                        inst.result = result;
                    }
                    crate::compat::cpp_try!(vector::push(placements, (w.0, (c_raw, id)),));
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        stats.phis_inserted = stats.phis_inserted.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        stats.phis_inserted.pre_increment();
                    }
                }
            }
        }
        self.publish_phis(blks, n, placements, scratch.phi_fill)
    }

    fn publish_phis(
        &mut self,
        blks: IndexSpace<'_>,
        n: usize,
        placements: &[(BlockId, (u32, InstId))],
        phi_fill: &mut Option<Vec<u32>>,
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::assign(&mut self.phi_first, n.wrapping_add(1), 0,));
        if let Some(tail) = self.phi_first.get_mut(1..) {
            let mut counts = blks.slice_mut(tail);
            for &p in placements {
                if let Some(b) = blks.get(p.0) {
                    let c = &mut counts[b];
                    *c = c.wrapping_add(1);
                }
            }
        }
        let mut prefix = 0u32;
        for entry in self.phi_first.iter_mut().skip(1) {
            prefix = entry.wrapping_add(prefix);
            *entry = prefix;
        }
        crate::compat::cpp_try!(vector::resize(&mut self.phis, placements.len(), (0, 0),));
        let fill = retained(phi_fill, 15);
        crate::compat::cpp_try!(sequence::assign(
            fill,
            self.phi_first.get(..n).unwrap_or(&[]),
        ));
        {
            let mut fill_d = blks.slice_mut(fill);
            let phis_slice = self.phis.as_mut_slice();
            for &p in placements {
                if let Some(b) = blks.get(p.0) {
                    let at = fill_d[b];
                    fill_d[b] = at.wrapping_add(1);
                    if let Some(dst) = phis_slice.get_mut(at as usize) {
                        *dst = p.1;
                    }
                }
            }
        }
        Ok(())
    }

    fn float_phi_room<'s>(
        &self,
        blks: IndexSpace<'_>,
        slts: IndexSpace<'s>,
        valid_slots: &[ValidIdx<'s>],
    ) -> Result<(u32, LoopForest, Vec<u32>), BadAlloc> {
        let mut floating_fields = 0u32;
        {
            let accessed_d = slts.slice(&self.accessed);
            let slot_defs = slts.slice(&self.c.body.slots);
            for &s in valid_slots {
                floating_fields = floating_fields.wrapping_add(u32::from(
                    accessed_d[s] != 0
                        && slot_defs[s].kind == SlotKind::Field
                        && slot_defs[s].r#type.is_float(),
                ));
            }
        }
        let first_new_field = self.c.conditional_float_fields_from;
        let mut pressure_loops = LoopForest::default();
        if self.c.level >= 2 && floating_fields > kConditionalFloatFieldCap {
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut pressure_loops,));
        }
        let mut room = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut room,
            if first_new_field != kNoId {
                pressure_loops.loops.len()
            } else {
                0
            },
            conditional_float_field_room(&self.c.costs),
        ));
        if !room.is_empty() {
            let body = &*self.c.body;
            let blocks_d = blks.slice(&body.blocks);
            let instructions = &body.instructions;
            for (lp, remaining) in pressure_loops.loops.iter().zip(room.iter_mut()) {
                if let Some(hdr) = blks.get(lp.header) {
                    let mut i = blocks_d[hdr].first;
                    while let Some(inst) = instructions.get(i as usize) {
                        if inst.op != Opcode::Phi {
                            break;
                        }
                        if inst.r#type.is_float() && *remaining != 0 {
                            *remaining -= 1;
                        }
                        i = inst.next;
                    }
                }
            }
        }

        Ok((first_new_field, pressure_loops, room))
    }

    #[inline(never)]
    fn rename(&mut self, scratch: &mut Scratch) -> Result<(), BadAlloc> {
        let n = self.c.cfg.block_count as usize;
        crate::compat::cpp_try!(vector::assign(
            &mut self.succ_slot,
            self.c.cfg.succ.targets().len(),
            0,
        ));
        let fill = retained(&mut scratch.rename_fill, 16);
        crate::compat::cpp_try!(sequence::assign(
            fill,
            self.c.cfg.pred.offsets().get(..n).unwrap_or(&[]),
        ));
        IndexSpace::with(n, |blks| {
            let cfg = &self.c.cfg;
            cfg.succ.bind_edges(blks, blks, |edges, succ| {
                let mut fill_d = blks.slice_mut(fill);
                let mut succ_slot_d = edges.slice_mut(&mut self.succ_slot);
                for block in blks.iter() {
                    for e in succ.row_edges(block) {
                        let s = succ.target(e);
                        let at = fill_d[s];
                        fill_d[s] = at.wrapping_add(1);
                        succ_slot_d[e] = at;
                    }
                }
            });
        });
        assert!(self.phi_first.len() > n, "placed phis cover every block");
        crate::compat::cpp_try!(vector::assign(
            &mut self.current,
            self.slots.len(),
            Value::none(),
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.repl,
            self.c.body.temps.len(),
            Value::none(),
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.remove,
            self.c.body.instructions.len(),
            0,
        ));
        self.undo.clear();
        crate::compat::cpp_try!(self.c.ensure_dom());
        let stack = retained(&mut scratch.stack, 17);
        let marks = retained(&mut scratch.marks, 18);
        stack.clear();
        marks.clear();
        let num_slots = self.c.body.slots.len();
        let num_cands = self.slots.len();
        let cfg = &self.c.cfg;
        let body = &mut *self.c.body;
        let phi_first = &self.phi_first;
        let phis: &[(u32, InstId)] = &self.phis;
        let succ_slot = &self.succ_slot;
        let slots = &self.slots;
        let candidate = &self.candidate;
        let keep_handler_slot = &self.keep_handler_slot;
        let reached_from_handler = &self.reached_from_handler;
        let current = &mut self.current;
        let undo = &mut self.undo;
        let unwritten = &mut self.unwritten;
        let repl = &mut self.repl;
        let remove = &mut self.remove;
        IndexSpace::with3(
            n,
            num_slots,
            num_cands,
            |blks, slts, cands| -> Result<(), BadAlloc> {
                cfg.succ
                    .bind_edges(blks, blks, |edges, succ| -> Result<(), BadAlloc> {
                        let pred = cfg.pred.bind(blks, blks);
                        let tree = cfg.tree.csr.bind(blks, blks);
                        let rpo = cfg.rpo.bind(blks);
                        let succ_slot_d = edges.slice(succ_slot);
                        let (Some(pf_begin), Some(pf_end)) =
                            (phi_first.get(..n), phi_first.get(1..=n))
                        else {
                            return Ok(());
                        };
                        let phi_begin = blks.slice(pf_begin);
                        let phi_end = blks.slice(pf_end);
                        let valid_slots = cands.slice(slts.validate_slice(slots));
                        let candidate_d = slts.slice(candidate);
                        let keep_handler = (!keep_handler_slot.is_empty()).then(|| {
                            (
                                slts.slice(keep_handler_slot),
                                blks.slice(reached_from_handler),
                            )
                        });
                        let mut ctx = RenameContext {
                            blks,
                            slts,
                            cands,
                            body,
                            succ,
                            pred,
                            succ_slot: succ_slot_d,
                            phi_begin,
                            phi_end,
                            phis,
                            valid_slots,
                            candidate: candidate_d,
                            keep_handler,
                            current: cands.slice_mut(current),
                            undo,
                            unwritten,
                            repl,
                            remove,
                        };
                        let Some(&entry) = rpo.first() else {
                            return Ok(());
                        };
                        let mut stack = crate::compat::cpp_try!(
                            blks.bounded_pair_vec_with_one(stack, entry, 0u32)
                        );
                        crate::compat::cpp_try!(vector::push(marks, ctx.undo.len()));
                        crate::compat::cpp_try!(ctx.rename_block(entry));
                        while let Some((b, cursor)) = stack.last_mut() {
                            let k = *cursor;
                            *cursor = k.wrapping_add(1);
                            let children = tree.row(b);
                            if let Some(&child) = children.get(k as usize) {
                                crate::compat::cpp_try!(stack.push(child, 0));
                                crate::compat::cpp_try!(vector::push(marks, ctx.undo.len()));
                                crate::compat::cpp_try!(ctx.rename_block(child));
                                continue;
                            }
                            if let Some(mark) = marks.pop() {
                                if let Some(tail) = ctx.undo.get(mark..) {
                                    for &(cand_raw, prev_val) in tail.iter().rev() {
                                        if let Some(c) = cands.get(cand_raw) {
                                            ctx.current[c] = prev_val;
                                        }
                                    }
                                }
                                ctx.undo.truncate(mark);
                            }
                            stack.pop();
                        }
                        Ok(())
                    })
            },
        )
    }
    fn insert_phis(&mut self) -> Result<(), BadAlloc> {
        if self.phis.is_empty() {
            return Ok(());
        }
        let b = &mut *self.c.body;
        let num_slots = b.slots.len();
        let num_cands = self.slots.len();
        IndexSpace::with2(
            num_slots,
            num_cands,
            |slts, cands| -> Result<(), BadAlloc> {
                let valid_slots = cands.slice(slts.validate_slice(&self.slots));
                let candidate_d = slts.slice(&self.candidate);
                for (block, span) in self.phi_first.windows(2).enumerate() {
                    let b0 = span[0] as usize;
                    let b1 = span[1] as usize;
                    if b0 == b1 {
                        continue;
                    }
                    let Some(block_phis) = self.phis.get(b0..b1) else {
                        continue;
                    };
                    for &(cand_raw, phi_id) in block_phis {
                        let Some(c) = cands.get(cand_raw) else {
                            continue;
                        };
                        if candidate_d[valid_slots[c]] == kNoId {
                            continue;
                        }
                        insert_after(b, block as u32, kNoId, phi_id);
                    }
                }
                Ok(())
            },
        )
    }
    /// The phis with a path on which a slot was never written. A load that was
    /// moved up to such a path, and found nothing, leaves the input open too.
    fn open_phis(&mut self) -> Result<Vec<InstId>, BadAlloc> {
        let mut open = Vec::new();
        vector::reserve(&mut open, self.phis.len())?;
        for &(_, phi) in &self.phis {
            vector::push(&mut open, phi)?;
        }
        if self.unwritten.is_empty() || self.c.level < 2 {
            return Ok(open);
        }
        self.unwritten.sort_unstable();
        let b = &mut *self.c.body;
        for &block in &b.layout {
            let mut i = b.blocks[block as usize].first;
            while let Some(phi) = b.instructions.get(i as usize)
                && phi.op == Opcode::Phi
            {
                let inputs = phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize;
                let mut found = false;
                for value in b.operands[inputs].iter_mut().skip(1).step_by(2) {
                    if value.is(ValueKind::Temp)
                        && self.unwritten.binary_search(&value.index).is_ok()
                    {
                        *value = Value::none();
                        found = true;
                    }
                }
                if found {
                    vector::push(&mut open, i)?;
                }
                i = phi.next;
            }
        }
        Ok(open)
    }
    /// Gives the paths on which a slot was never written a value. Any will do.
    ///
    /// Where the other paths all bring the same one and it exists on this path
    /// too, there is nothing left to choose: the payload of an option is the
    /// number it was made from, also where the option is none. Below O2 the
    /// path always gets zero.
    ///
    /// A handler is dominated by the block whose call threw, but the values
    /// made after that call do not exist in it.
    fn fill_unwritten(&mut self) -> Result<(), BadAlloc> {
        let mut block_of = Vec::new();
        let mut from_handler = Vec::new();
        for phi_id in self.open_phis()? {
            let b = &mut *self.c.body;
            let Some(&phi) = b.instructions.get(phi_id as usize) else {
                continue;
            };
            let inputs = phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize;
            let row = b.operands.get(inputs.clone()).unwrap_or(&[]);
            if !row.chunks(2).any(|input| input[1].is(ValueKind::None)) {
                continue;
            }
            let itself = Value::temp(phi.result);
            let mut only = Value::none();
            let mut agreed = self.c.level >= 2;
            for input in row.chunks(2) {
                let value = replaced(&self.repl, input[1]);
                if !value.is(ValueKind::None) && value != itself {
                    agreed &= only.is(ValueKind::None) || value == only;
                    only = value;
                }
            }
            let def = if agreed && only.is(ValueKind::Temp) {
                b.temps[only.index as usize].def
            } else {
                kNoId
            };
            if def != kNoId && block_of.is_empty() {
                find_handler_reached(&self.c.cfg, &mut from_handler)?;
                vector::assign(&mut block_of, b.instructions.len(), kNoId)?;
                for &block in &b.layout {
                    let mut i = b.blocks[block as usize].first;
                    while let Some(inst) = b.instructions.get(i as usize) {
                        block_of[i as usize] = block;
                        i = inst.next;
                    }
                }
            }
            let home = block_of.get(def as usize).copied();
            for at in inputs.skip(1).step_by(2) {
                if !b.operands[at].is(ValueKind::None) {
                    continue;
                }
                let from = b.operands[at - 1].index;
                let exists = home.map_or(def == kNoId, |home| {
                    home != kNoId
                        && from_handler[from as usize] == 0
                        && self.c.cfg.reachable(from)
                        && self.c.cfg.dominates(home, from)
                });
                b.operands[at] = if agreed && exists && !only.is(ValueKind::None) {
                    only
                } else {
                    zero_of(b, phi.r#type)?
                };
            }
        }
        Ok(())
    }
    #[inline(never)]
    fn finish(&mut self) -> Result<(), BadAlloc> {
        self.insert_phis()?;
        self.fill_unwritten()?;
        let b = &mut *self.c.body;
        let repl: &[Value] = &self.repl;
        let remove: &[u8] = &self.remove;
        IndexSpace::with2(b.blocks.len(), b.instructions.len(), |blks, insts| {
            let mut blocks = blks.slice_mut(&mut b.blocks);
            let mut instructions = insts.slice_mut(&mut b.instructions);
            let operands = &mut b.operands;
            let remove_d = insts.slice(remove);
            for &raw_block in &b.layout {
                let Some(block) = blks.get(raw_block) else {
                    debug_assert!((raw_block as usize) < blks.len());
                    continue;
                };
                let mut prev = OptIdx::NONE;
                let mut i = blocks[block].first;
                while let Some(idx) = insts.next_link(i) {
                    let next = instructions[idx].next;
                    if remove_d[idx] != 0 {
                        unlink_after_dense(&mut blocks, &mut instructions, block, prev, idx);
                        i = next;
                        continue;
                    }
                    let inst = &mut instructions[idx];
                    let _ = for_each_operand_mut(
                        operands,
                        inst,
                        #[inline(always)]
                        |v| -> Result<(), std::convert::Infallible> {
                            // resolve returns every operand but a replaced
                            // temp as it is: test its first step in place so
                            // only a changed operand is copied and stored.
                            if v.is(ValueKind::Temp)
                                && let Some(&r) = repl.get(v.index as usize)
                                && !r.is(ValueKind::None)
                            {
                                *v = replaced(repl, r);
                            }
                            Ok(())
                        },
                    );
                    prev = idx.opt();
                    i = next;
                }
            }
        });
        Ok(())
    }
    fn run(&mut self, scratch: &mut Scratch) -> Result<bool, BadAlloc> {
        if self.body().slots.is_empty() {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.c.ensure_cfg());
        if self.c.cfg.rpo.is_empty() {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.classify(scratch));
        if self.slots.is_empty() {
            return Ok(false);
        }
        if !self.any_accessed() {
            add_promoted(self.c.stats, self.slots.len() as u64);
            self.kept_body = true;
            return Ok(true);
        }
        crate::compat::cpp_try!(self.place_phis(scratch));
        let (kept, any_acc) = IndexSpace::with(self.c.body.slots.len(), |slts| {
            let candidate = slts.slice(&self.candidate);
            let accessed = slts.slice(&self.accessed);
            let mut kept = 0u32;
            let mut any_acc = false;
            for &s in &self.slots {
                if let Some(s) = slts.get(s)
                    && candidate[s] != kNoId
                {
                    kept = kept.wrapping_add(1);
                    any_acc |= accessed[s] != 0;
                }
            }
            (kept, any_acc)
        });
        if kept == 0 {
            return Ok(false);
        }
        if !any_acc {
            add_promoted(self.c.stats, kept as u64);
            self.kept_body = true;
            return Ok(true);
        }
        crate::compat::cpp_try!(self.rename(scratch));
        crate::compat::cpp_try!(self.finish());
        add_promoted(self.c.stats, kept as u64);
        Ok(true)
    }
}
// C++ destroys pass and pool vectors in their respective reverse member order:
// the pass by its field order above, the pool here.
impl Drop for Pool {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.accessed));
        drop(std::mem::take(&mut self.remove));
        drop(std::mem::take(&mut self.undo));
        drop(std::mem::take(&mut self.repl));
        drop(std::mem::take(&mut self.current));
        drop(std::mem::take(&mut self.phis));
        drop(std::mem::take(&mut self.slots));
        drop(std::mem::take(&mut self.phi_first));
        drop(std::mem::take(&mut self.succ_slot));
        drop(std::mem::take(&mut self.df));
        drop(std::mem::take(&mut self.candidate));
    }
}
// Independent source-local static objects: initialize/register each at its
// declaration's first execution, retain partial state after BadAlloc, and free
// in host reverse-registration order. The lock serializes the nonrecursive pass;
// it does not combine the objects' initialization/destruction boundaries.
#[derive(Default)]
struct Scratch {
    pool: Option<Pool>,
    ok: Option<Vec<u8>>,
    found: Option<Vec<(BlockId, BlockId)>>,
    last: Option<Vec<BlockId>>,
    stores: Option<Vec<(u32, BlockId)>>,
    exposed: Option<Vec<u8>>,
    stored_in: Option<Vec<u32>>,
    def_first: Option<Vec<u32>>,
    defs: Option<Vec<BlockId>>,
    placements: Option<Vec<(BlockId, (u32, InstId))>>,
    placed: Option<Vec<u32>>,
    queued: Option<Vec<u32>>,
    work: Option<Vec<BlockId>>,
    wanted: Option<Vec<(BlockId, u32)>>,
    phi_fill: Option<Vec<u32>>,
    rename_fill: Option<Vec<u32>>,
    stack: Option<Vec<(BlockId, u32)>>,
    marks: Option<Vec<usize>>,
    reads: Option<Vec<(u32, BlockId)>>,
    read_first: Option<Vec<u32>>,
    read_blocks: Option<Vec<BlockId>>,
    handlers: Option<Vec<(u32, BlockId)>>,
    handler_first: Option<Vec<u32>>,
    handler_preds: Option<Vec<BlockId>>,
    live: Option<Vec<u32>>,
    defined: Option<Vec<u32>>,
    live_work: Option<Vec<BlockId>>,
}
thread_local! {
    static SCRATCH: std::cell::RefCell<std::mem::ManuallyDrop<Scratch>> =
        const {
            std::cell::RefCell::new(std::mem::ManuallyDrop::new(Scratch {
                pool: None,
                ok: None,
                found: None,
                last: None,
                stores: None,
                exposed: None,
                stored_in: None,
                def_first: None,
                defs: None,
                placements: None,
                placed: None,
                queued: None,
                work: None,
                wanted: None,
                phi_fill: None,
                rename_fill: None,
                stack: None,
                marks: None,
                reads: None,
                read_first: None,
                read_blocks: None,
                handlers: None,
                handler_first: None,
                handler_preds: None,
                live: None,
                defined: None,
                live_work: None,
            }))
        };
}
#[cold]
#[inline(never)]
fn init_retained<T: Default>(owner: &mut Option<T>, tag: usize) -> &mut T {
    *owner = Some(T::default());
    static_destructors::register(drop_scratch, tag);
    owner.as_mut().unwrap()
}
#[inline(always)]
fn retained<T: Default>(owner: &mut Option<T>, tag: usize) -> &mut T {
    match owner {
        Some(val) => val,
        None => init_retained(owner, tag),
    }
}
// Host teardown follows every compiler user; each registered tag owns exactly
// one initialized option and no compiler borrow survives the callback.
extern "C" fn drop_scratch(tag: *mut std::ffi::c_void) {
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        match tag as usize {
            0 => drop(s.pool.take()),
            1 => drop(s.ok.take()),
            2 => drop(s.found.take()),
            3 => drop(s.last.take()),
            4 => drop(s.stores.take()),
            5 => drop(s.exposed.take()),
            6 => drop(s.stored_in.take()),
            7 => drop(s.def_first.take()),
            8 => drop(s.defs.take()),
            10 => drop(s.placements.take()),
            11 => drop(s.placed.take()),
            12 => drop(s.queued.take()),
            13 => drop(s.work.take()),
            14 => drop(s.wanted.take()),
            15 => drop(s.phi_fill.take()),
            16 => drop(s.rename_fill.take()),
            17 => drop(s.stack.take()),
            18 => drop(s.marks.take()),
            19 => drop(s.reads.take()),
            20 => drop(s.read_first.take()),
            21 => drop(s.read_blocks.take()),
            22 => drop(s.handlers.take()),
            23 => drop(s.handler_first.take()),
            24 => drop(s.handler_preds.take()),
            25 => drop(s.live.take()),
            26 => drop(s.defined.take()),
            27 => drop(s.live_work.take()),
            _ => unreachable!(),
        }
    });
}
fn add_promoted(stats: &mut super::optimizer_h::OptimizerStats, n: u64) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.slots_promoted = stats.slots_promoted.wrapping_add(n);
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.slots_promoted.add_value(n);
    }
}
pub static PROMOTE_SLOTS: PassFunction = PassFunction { run: promote_slots };
pub static PROMOTE_LATE_FLOAT_FIELDS: PassFunction = PassFunction {
    run: promote_late_float_fields,
};

fn promote_with_policy(context: &mut FunctionContext, pass: Pass) -> Result<bool, BadAlloc> {
    SCRATCH.with(|cell| {
        let mut scratch = cell.borrow_mut();
        retained(&mut scratch.pool, 0);
        if context.body.slots.is_empty() {
            return Ok(false);
        }
        let mut promotion = SlotPromotion::new(context);
        if let Some(pool) = scratch.pool.as_mut() {
            promotion.exchange(pool);
        }
        let ran = crate::compat::cpp_try!(promotion.run(&mut scratch));
        if let Some(pool) = scratch.pool.as_mut() {
            promotion.exchange(pool);
        }
        if !ran {
            return Ok(false);
        }
        // The context is reached through the pass, which lives (with its own
        // vectors) to the end of the scope, as in the source.
        let settled =
            promotion.kept_body() && promotion.c.running.is_some_and(|p| std::ptr::eq(p, pass));
        if settled && promotion.c.ordered_version == promotion.c.version {
            promotion.c.kept_body = Some(pass);
            return Ok(true);
        }
        if !crate::compat::cpp_try!(super::cfg_cleanup_cpp::restore_definition_order(
            promotion.c
        )) && promotion.kept_body()
        {
            promotion.c.kept_body = Some(pass);
            if settled {
                promotion.c.ordered_version = promotion.c.version;
            }
        }
        Ok(true)
    })
}

pub fn promote_slots(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    promote_with_policy(context, &PROMOTE_SLOTS)
}

pub fn promote_late_float_fields(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut fields = 0u32;
    for slot in &context.body.slots {
        fields = fields.wrapping_add(u32::from(
            slot.kind == SlotKind::Field && slot.r#type.is_float(),
        ));
    }
    if fields <= kConditionalFloatFieldCap {
        return Ok(false);
    }
    let saved = context.conditional_float_fields_from;
    context.conditional_float_fields_from = 0;
    let changed = promote_with_policy(context, &PROMOTE_LATE_FLOAT_FIELDS)?;
    context.conditional_float_fields_from = saved;
    Ok(changed)
}

#[path = "slot_promotion/final_address.rs"]
mod final_address;
pub use final_address::{SPLIT_FINAL_ADDRESSES, has_final_address_candidate};

#[path = "slot_promotion/sharing.rs"]
mod sharing;
pub use sharing::{SHARE_NONESCAPING_SLOTS, share_nonescaping_slots};
