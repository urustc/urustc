use super::cfg_cleanup_cpp::restore_definition_order;
use super::function_ir_h::*;
use super::loops_cpp::{
    address_object, claim_loop, find_loops, in_loop, locate, loop_claimed, make_loop_preheader,
    read_before_loop, same_place,
};
use super::loops_h::{Located, LoopForest};
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::{FunctionBody, Slot, SymbolKind};
use super::lowir_types_h::*;
use super::passes_h::ContextBody;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

const kLoopAccesses: usize = 256;
const kLoopLocations: usize = 4;

#[repr(C)]
struct Access {
    inst: InstId,
    at: Located,
    object: Value,
    r#type: Type,
    store: bool,
    typed: bool,
}
#[repr(C)]
struct Location {
    at: Located,
    r#type: Type,
    typed: bool,
}

// The pass borrows its context for its whole life and reaches the body, the
// graph and the instruction-block map through it, as the source's reference
// members do.
struct StoreMotion<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    forest: LoopForest,
    accesses: Vec<Access>,
    calls: Vec<InstId>,
    locations: Vec<Location>,
    loads_only: bool,
    noalias_params: NoaliasParams,
}
impl<'ctx> ContextBody<'ctx> for StoreMotion<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}
impl<'a, 'ctx> StoreMotion<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        let noalias_params = noalias_param_mask(context.program(), context.symbol);
        Self {
            c: context,
            forest: LoopForest::default(),
            accesses: Vec::new(),
            calls: Vec::new(),
            locations: Vec::new(),
            loads_only: false,
            noalias_params,
        }
    }
}

fn named(object: Value) -> bool {
    object.is(ValueKind::Slot) || object.is(ValueKind::Symbol)
}

impl<'a, 'ctx> StoreMotion<'a, 'ctx> {
    fn invariant(&self, r#loop: u32, v: Value) -> bool {
        let body = self.body();
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return true;
        }
        let def = body.temps[v.index as usize].def;
        def != kNoId
            && self.c.block_of[def as usize] != kNoId
            && !in_loop(&self.forest, r#loop, self.c.block_of[def as usize])
    }
}

fn may_overlap(a: &Access, b: &Access) -> bool {
    if a.at.root == b.at.root {
        return !a.at.known
            || !b.at.known
            || (a.at.offset < b.at.offset.wrapping_add(storage_bytes(b.r#type) as i64)
                && b.at.offset < a.at.offset.wrapping_add(storage_bytes(a.r#type) as i64));
    }
    if !(a.object == b.object) && named(a.object) && named(b.object) {
        return false;
    }
    !(a.typed && b.typed && typed_types_apart(a.r#type, b.r#type))
}

impl<'a, 'ctx> StoreMotion<'a, 'ctx> {
    fn overlap(&self, a: &Access, b: &Access) -> bool {
        if !may_overlap(a, b) || allocation_apart(self.c.program(), self.body(), a.object, b.object)
        {
            return false;
        }
        if self.noalias_params.any()
            && ((a.store
                && noalias_parameter_apart_fast(
                    self.c.program(),
                    self.c.symbol,
                    self.body(),
                    self.noalias_params,
                    a.object,
                    b.object,
                    b.store,
                ))
                || (b.store
                    && noalias_parameter_apart_fast(
                        self.c.program(),
                        self.c.symbol,
                        self.body(),
                        self.noalias_params,
                        b.object,
                        a.object,
                        a.store,
                    )))
        {
            return false;
        }
        true
    }

    fn place(&self, r#loop: u32, mut address: Value, located: &Located) -> Located {
        if located.known {
            return Located {
                root: located.root,
                offset: located.offset,
                known: located.known,
            };
        }
        let mut out = Located {
            root: Value::none(),
            offset: 0,
            known: true,
        };
        let body = self.body();
        for _step in 0..8 {
            if !address.is(ValueKind::Temp)
                || address.index < body.parameter_count
                || body.temps[address.index as usize].def == kNoId
            {
                break;
            }
            let def = &body.instructions[body.temps[address.index as usize].def as usize];
            if def.op != Opcode::Index
                || !def.ops[1].is(ValueKind::Integer)
                || self.invariant(r#loop, address)
            {
                break;
            }
            out.offset = out.offset.wrapping_add(
                (body.literals[def.ops[1].index as usize].low as i64)
                    .wrapping_mul(storage_bytes(def.r#type) as i64),
            );
            address = def.ops[0];
        }
        if !self.invariant(r#loop, address) {
            return Located {
                root: located.root,
                offset: located.offset,
                known: located.known,
            };
        }
        out.root = address;
        out
    }

    fn read_accesses(&mut self, r#loop: u32) -> Result<bool, BadAlloc> {
        self.accesses.clear();
        self.calls.clear();
        let body = &*self.c.body;
        for &b in &self.forest.loops[r#loop as usize].blocks {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Load || inst.op == Opcode::Store {
                    if inst.flags & IF_VOLATILE.0 != 0 || self.accesses.len() == kLoopAccesses {
                        return Ok(false);
                    }
                    let address = inst.ops[if inst.op == Opcode::Load { 0 } else { 1 }];
                    let located = locate(body, address);
                    let walked = if named(located.root) {
                        located.root
                    } else {
                        crate::compat::cpp_try!(address_object(body, located.root))
                    };
                    let object = if walked.is(ValueKind::None) {
                        located.root
                    } else {
                        walked
                    };
                    let access = Access {
                        inst: i,
                        at: self.place(r#loop, address, &located),
                        object,
                        r#type: inst.r#type,
                        store: inst.op == Opcode::Store,
                        typed: inst.flags & IF_TYPED.0 != 0,
                    };
                    crate::compat::cpp_try!(vector::push(&mut self.accesses, access));
                } else if inst.op == Opcode::Call && self.calls.len() < kLoopAccesses {
                    crate::compat::cpp_try!(vector::push(&mut self.calls, i));
                } else if !is_pure(inst)
                    && inst.op != Opcode::Jump
                    && inst.op != Opcode::Branch
                    && inst.op != Opcode::Switch
                {
                    return Ok(false);
                }
                i = body.instructions[i as usize].next;
            }
        }
        Ok(true)
    }

    fn each_pass(&self, r#loop: u32, exiting: &[BlockId], location: &Access, stores: bool) -> bool {
        for a in &self.accesses {
            if (stores && !a.store) || !same_place(&a.at, a.r#type, &location.at, location.r#type) {
                continue;
            }
            let b = self.c.block_of[a.inst as usize];
            let mut all = true;
            for &e in exiting {
                all = all && self.c.cfg.dominates(b, e);
            }
            for &latch in &self.forest.loops[r#loop as usize].latches {
                all = all && self.c.cfg.dominates(b, latch);
            }
            if all {
                return true;
            }
        }
        false
    }

    fn exiting_blocks(&self, r#loop: u32) -> Result<Vec<BlockId>, BadAlloc> {
        let mut exiting = Vec::new();
        let cfg = &self.c.cfg;
        for &b in &self.forest.loops[r#loop as usize].blocks {
            for k in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b.wrapping_add(1) as usize]
            {
                if !in_loop(&self.forest, r#loop, cfg.succ.targets()[k as usize]) {
                    crate::compat::cpp_try!(vector::push(&mut exiting, b));
                    break;
                }
            }
        }
        Ok(exiting)
    }

    fn readable(
        &self,
        r#loop: u32,
        exiting: &[BlockId],
        location: &Access,
    ) -> Result<bool, BadAlloc> {
        let root = location.at.root;
        if root.is(ValueKind::Slot)
            || (root.is(ValueKind::Symbol)
                && self.c.program().symbols[root.index as usize].kind
                    == SymbolKind::GlobalDefinition
                && location.at.offset >= 0)
        {
            return Ok(true);
        }
        Ok(crate::compat::cpp_try!(read_before_loop(
            self.body(),
            &self.c.cfg,
            &self.forest,
            r#loop,
            &location.at,
            location.r#type,
        )) || (self.calls.is_empty() && self.each_pass(r#loop, exiting, location, false)))
    }

    // How many vectors the loop can keep in registers beside the floating
    // values it already keeps, in phis or in the slots of earlier rounds:
    // half of the registers are for the values within a round.
    fn vector_room(&self, r#loop: u32) -> usize {
        let body = self.body();
        let floating = |t: Type| t.is_float() || t.is_vector();
        let mut room = usize::from(self.c.costs.floating_registers) / 2;
        for (k, a) in self.accesses.iter().enumerate() {
            let slot = a.at.root;
            if floating(a.r#type)
                && slot.is(ValueKind::Slot)
                && body.slots[slot.index as usize].kind == SlotKind::Demote
                && !self.accesses[..k].iter().any(|b| b.at.root == slot)
            {
                room = room.saturating_sub(1);
            }
        }
        let header = self.forest.loops[r#loop as usize].header;
        let mut i = body.blocks[header as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = &body.instructions[i as usize];
            if floating(phi.r#type) {
                room = room.saturating_sub(1);
            }
            i = phi.next;
        }
        room
    }

    fn find_locations(&mut self, r#loop: u32) -> Result<(), BadAlloc> {
        self.locations.clear();
        let mut vectors = None;
        let exiting = crate::compat::cpp_try!(self.exiting_blocks(r#loop));
        for s in &self.accesses {
            let kind = s.r#type.kind();
            if !s.store
                || !self.invariant(r#loop, s.at.root)
                || self.locations.len() == kLoopLocations
                || s.r#type.is_object()
                || kind == TypeKind::F80
                || kind == TypeKind::I128
            {
                continue;
            }
            if s.at.root.is(ValueKind::Slot)
                && self.body().slots[s.at.root.index as usize].kind == SlotKind::Demote
            {
                continue;
            }
            let mut seen = false;
            for l in &self.locations {
                seen = seen || same_place(&l.at, l.r#type, &s.at, s.r#type);
            }
            if seen {
                continue;
            }
            let mut alone = true;
            let mut typed = true;
            for a in &self.accesses {
                if same_place(&a.at, a.r#type, &s.at, s.r#type) {
                    typed = typed && (a.typed || !a.store);
                } else {
                    alone = alone && !self.overlap(a, s);
                }
            }
            if alone && self.each_pass(r#loop, &exiting, s, true) {
                if s.r#type.is_vector() {
                    let room = vectors.get_or_insert_with(|| self.vector_room(r#loop));
                    if *room == 0 {
                        continue;
                    }
                    *room -= 1;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut self.locations,
                    Location {
                        at: Located {
                            root: s.at.root,
                            offset: s.at.offset,
                            known: s.at.known,
                        },
                        r#type: s.r#type,
                        typed,
                    },
                ));
            }
        }
        Ok(())
    }

    fn copied_in(&self, load: InstId) -> bool {
        let body = self.body();
        let inst = &body.instructions[load as usize];
        if inst.next == kNoId {
            return false;
        }
        let next = &body.instructions[inst.next as usize];
        next.op == Opcode::Store
            && next.ops[0] == Value::temp(inst.result)
            && next.ops[1].is(ValueKind::Slot)
            && body.slots[next.ops[1].index as usize].kind == SlotKind::Demote
    }

    fn side_calls(&self, r#loop: u32) -> bool {
        for &call in &self.calls {
            let b = self.c.block_of[call as usize];
            let mut every = true;
            for &latch in &self.forest.loops[r#loop as usize].latches {
                every = every && self.c.cfg.dominates(b, latch);
            }
            if every {
                return false;
            }
        }
        true
    }

    fn find_loaded_locations(&mut self, r#loop: u32) -> Result<(), BadAlloc> {
        self.locations.clear();
        if !self.side_calls(r#loop) {
            return Ok(());
        }
        let exiting = crate::compat::cpp_try!(self.exiting_blocks(r#loop));
        for l in &self.accesses {
            let kind = l.r#type.kind();
            // The short circuit reads the slot table only for a Slot root.
            if l.store
                || !self.invariant(r#loop, l.at.root)
                || !l.at.known
                || self.locations.len() == kLoopLocations
                || l.r#type.is_object()
                || l.r#type.is_vector()
                || kind == TypeKind::F80
                || kind == TypeKind::I128
                || (l.at.root.is(ValueKind::Slot)
                    && self.body().slots[l.at.root.index as usize].kind == SlotKind::Demote)
            {
                continue;
            }
            let mut seen = false;
            for m in &self.locations {
                seen = seen || same_place(&m.at, m.r#type, &l.at, l.r#type);
            }
            let mut alone = !seen;
            let mut typed = true;
            let mut read = false;
            for a in &self.accesses {
                if same_place(&a.at, a.r#type, &l.at, l.r#type) {
                    typed = typed && a.typed;
                    read = read || (!a.store && !self.copied_in(a.inst));
                } else {
                    alone = alone && !(a.store && self.overlap(a, l));
                }
            }
            if alone
                && read
                && crate::compat::cpp_try!(self.readable(r#loop, &exiting, l))
                && !(self.calls.is_empty() && l.at.root.is(ValueKind::Slot))
            {
                crate::compat::cpp_try!(vector::push(
                    &mut self.locations,
                    Location {
                        at: Located {
                            root: l.at.root,
                            offset: l.at.offset,
                            known: l.at.known,
                        },
                        r#type: l.r#type,
                        typed,
                    },
                ));
            }
        }
        Ok(())
    }

    fn exit_blocks(&mut self, r#loop: u32) -> Result<Vec<BlockId>, BadAlloc> {
        let mut exits = Vec::new();
        let mut blocks = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(
            &mut blocks,
            &self.forest.loops[r#loop as usize].blocks,
        ));
        let forest = &self.forest;
        for b in blocks {
            let mut targets = Vec::new();
            let body = &mut *self.c.body;
            let last = body.blocks[b as usize].last;
            let term = &body.instructions[last as usize];
            crate::compat::cpp_try!(for_each_successor_const(
                body,
                term,
                |t| -> Result<(), BadAlloc> {
                    if !in_loop(forest, r#loop, t) && !targets.contains(&t) {
                        crate::compat::cpp_try!(vector::push(&mut targets, t));
                    }
                    Ok(())
                }
            ));
            for target in targets {
                let exit = crate::compat::cpp_try!(append_block(body, BlockKind::LoopExit,));
                let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
                jump.ops[0] = Value::block(target);
                let id = append_instruction(body, jump);
                let id = crate::compat::cpp_try!(id);
                insert_after(body, exit, kNoId, id);
                let at = body
                    .layout
                    .iter()
                    .position(|&b| b == target)
                    .unwrap_or(body.layout.len());
                crate::compat::cpp_try!(vector::reserve_one(&mut body.layout));
                body.layout.insert(at, exit);
                let last = body.blocks[b as usize].last;
                redirect_successors(body, last, target, exit);
                rename_phi_incoming(body, target, b, exit);
                crate::compat::cpp_try!(vector::push(&mut exits, exit));
            }
        }
        Ok(exits)
    }

    fn address_of(
        &mut self,
        location: &Location,
        block: BlockId,
        tail: &mut InstId,
    ) -> Result<Value, BadAlloc> {
        let body = self.body_mut();
        let mut emit = move |body: &mut FunctionBody,
                             inst: Instruction,
                             r#type: Type|
              -> Result<Value, BadAlloc> {
            let id = append_instruction(body, inst);
            let id = crate::compat::cpp_try!(id);
            let result = crate::compat::cpp_try!(append_temp(body, r#type, id));
            body.instructions[id as usize].result = result;
            insert_after(body, block, *tail, id);
            *tail = id;
            Ok(Value::temp(result))
        };
        let pointer = body.pointer_type();
        let mut base = location.at.root;
        if base.is(ValueKind::Slot) {
            let mut addr = make_instruction(Opcode::Addr, pointer);
            addr.ops[0] = base;
            base = crate::compat::cpp_try!(emit(body, addr, pointer));
        }
        if location.at.offset == 0 {
            return Ok(base);
        }
        let mut step = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        step.ops[0] = base;
        step.ops[1] =
            crate::compat::cpp_try!(integer_value(body, integer_literal(location.at.offset),));
        emit(body, step, pointer)
    }

    fn move_location(
        &mut self,
        r#loop: u32,
        location: &Location,
        exits: &[BlockId],
    ) -> Result<(), BadAlloc> {
        let body = &mut *self.c.body;
        let slot = body.slots.len() as SlotId;
        crate::compat::cpp_try!(vector::push(
            &mut body.slots,
            Slot {
                name: 0,
                kind: SlotKind::Demote,
                index: 0,
                reserved: 0,
                r#type: location.r#type,
            },
        ));
        for a in &self.accesses {
            if same_place(&a.at, a.r#type, &location.at, location.r#type) {
                let inst = &mut body.instructions[a.inst as usize];
                inst.ops[if a.store { 1 } else { 0 }] = Value::slot(slot);
                inst.flags &= !IF_TYPED.0;
            }
        }
        let pre = self.forest.loops[r#loop as usize].preheader;
        let mut tail = previous_in_block(body, pre, body.blocks[pre as usize].last);
        let mut load = make_instruction(Opcode::Load, location.r#type);
        load.ops[0] = crate::compat::cpp_try!(self.address_of(location, pre, &mut tail));
        let body = self.body_mut();
        let loaded = append_instruction(body, load);
        let loaded = crate::compat::cpp_try!(loaded);
        let value = crate::compat::cpp_try!(append_temp(body, location.r#type, loaded));
        body.instructions[loaded as usize].result = value;
        insert_after(body, pre, tail, loaded);
        let mut entry = make_instruction(Opcode::Store, location.r#type);
        entry.ops[0] = Value::temp(value);
        entry.ops[1] = Value::slot(slot);
        let id = append_instruction(body, entry);
        let id = crate::compat::cpp_try!(id);
        insert_after(body, pre, loaded, id);
        for &exit in exits {
            tail = kNoId;
            let body = self.body_mut();
            let mut out = make_instruction(Opcode::Load, location.r#type);
            out.ops[0] = Value::slot(slot);
            let read = append_instruction(body, out);
            let read = crate::compat::cpp_try!(read);
            let held = crate::compat::cpp_try!(append_temp(body, location.r#type, read,));
            body.instructions[read as usize].result = held;
            insert_after(body, exit, tail, read);
            tail = read;
            let mut store = make_instruction(Opcode::Store, location.r#type);
            store.ops[0] = Value::temp(held);
            store.ops[1] = crate::compat::cpp_try!(self.address_of(location, exit, &mut tail));
            if location.typed {
                store.flags |= IF_TYPED.0;
            }
            let body = self.body_mut();
            let id = append_instruction(body, store);
            let id = crate::compat::cpp_try!(id);
            insert_after(body, exit, tail, id);
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.stores_sunk = self.c.stats.stores_sunk.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.stores_sunk.pre_increment();
        }
        Ok(())
    }

    fn read_location(&mut self, r#loop: u32, location: &Location) -> Result<(), BadAlloc> {
        let body = &mut *self.c.body;
        let slot = body.slots.len() as SlotId;
        crate::compat::cpp_try!(vector::push(
            &mut body.slots,
            Slot {
                name: 0,
                kind: SlotKind::Demote,
                index: 0,
                reserved: 0,
                r#type: location.r#type,
            },
        ));
        let copy_in =
            move |this: &mut Self, block: BlockId, tail: &mut InstId| -> Result<(), BadAlloc> {
                let mut load = make_instruction(Opcode::Load, location.r#type);
                load.ops[0] = crate::compat::cpp_try!(this.address_of(location, block, tail));
                if location.typed {
                    load.flags |= IF_TYPED.0;
                }
                let body = this.body_mut();
                let loaded = append_instruction(body, load);
                let loaded = crate::compat::cpp_try!(loaded);
                let value = crate::compat::cpp_try!(append_temp(body, location.r#type, loaded,));
                body.instructions[loaded as usize].result = value;
                insert_after(body, block, *tail, loaded);
                let mut keep = make_instruction(Opcode::Store, location.r#type);
                keep.ops[0] = Value::temp(value);
                keep.ops[1] = Value::slot(slot);
                let kept = append_instruction(body, keep);
                let kept = crate::compat::cpp_try!(kept);
                insert_after(body, block, loaded, kept);
                *tail = kept;
                Ok(())
            };
        for a in &self.accesses {
            if !same_place(&a.at, a.r#type, &location.at, location.r#type) {
                continue;
            }
            if !a.store {
                body.instructions[a.inst as usize].ops[0] = Value::slot(slot);
                body.instructions[a.inst as usize].flags &= !IF_TYPED.0;
                continue;
            }
            let mut keep = make_instruction(Opcode::Store, location.r#type);
            keep.ops[0] = body.instructions[a.inst as usize].ops[0];
            keep.ops[1] = Value::slot(slot);
            let id = append_instruction(body, keep);
            let id = crate::compat::cpp_try!(id);
            insert_after(body, self.c.block_of[a.inst as usize], a.inst, id);
        }
        for index in 0..self.calls.len() {
            let call = self.calls[index];
            let mut tail = call;
            let block = self.c.block_of[call as usize];
            crate::compat::cpp_try!(copy_in(self, block, &mut tail,));
        }
        let pre = self.forest.loops[r#loop as usize].preheader;
        let body = self.body();
        let mut tail = previous_in_block(body, pre, body.blocks[pre as usize].last);
        crate::compat::cpp_try!(copy_in(self, pre, &mut tail));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.loads_reused = self.c.stats.loads_reused.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.loads_reused.pre_increment();
        }
        Ok(())
    }

    fn promote(&mut self, r#loop: u32) -> Result<(), BadAlloc> {
        if self.loads_only {
            for index in 0..self.locations.len() {
                let l = &self.locations[index];
                let location = Location {
                    at: Located {
                        root: l.at.root,
                        offset: l.at.offset,
                        known: l.at.known,
                    },
                    r#type: l.r#type,
                    typed: l.typed,
                };
                crate::compat::cpp_try!(self.read_location(r#loop, &location));
            }
            return Ok(());
        }
        let exits = crate::compat::cpp_try!(self.exit_blocks(r#loop));
        for index in 0..self.locations.len() {
            let l = &self.locations[index];
            let location = Location {
                at: Located {
                    root: l.at.root,
                    offset: l.at.offset,
                    known: l.at.known,
                },
                r#type: l.r#type,
                typed: l.typed,
            };
            crate::compat::cpp_try!(self.move_location(r#loop, &location, &exits));
        }
        Ok(())
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.c.ensure_cfg());
        crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
        if self.forest.loops.is_empty() {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.c.entry_block_of(Some(&PROMOTE_LOOP_MEMORY), true));
        let mut changed = false;
        let mut touched = Vec::new();
        for _round in 0..16 {
            crate::compat::cpp_try!(vector::assign(&mut touched, self.body().blocks.len(), 0,));
            let mut one = false;
            let mut r#loop = self.forest.loops.len() as u32;
            while r#loop != 0 {
                r#loop = r#loop.wrapping_sub(1);
                if crate::compat::cpp_try!(loop_claimed(
                    &self.c.cfg,
                    &self.forest.loops[r#loop as usize],
                    &touched
                )) || !crate::compat::cpp_try!(self.read_accesses(r#loop))
                {
                    continue;
                }
                self.locations.clear();
                self.loads_only = !self.calls.is_empty();
                if !self.loads_only {
                    crate::compat::cpp_try!(self.find_locations(r#loop));
                }
                if self.locations.is_empty() {
                    self.loads_only = true;
                    crate::compat::cpp_try!(self.find_loaded_locations(r#loop));
                }
                if self.locations.is_empty()
                    || !crate::compat::cpp_try!(claim_loop(
                        &self.c.cfg,
                        &self.forest.loops[r#loop as usize],
                        &mut touched,
                    ))
                {
                    continue;
                }
                if self.forest.loops[r#loop as usize].preheader == kNoId {
                    one = crate::compat::cpp_try!(make_loop_preheader(
                        &mut self.c.body,
                        &self.c.cfg,
                        &self.forest,
                        r#loop,
                    )) || one;
                } else {
                    crate::compat::cpp_try!(self.promote(r#loop));
                    one = true;
                }
            }
            if !one {
                break;
            }
            changed = true;
            self.c.invalidate_cfg();
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            crate::compat::cpp_try!(map_instruction_blocks(&self.c.body, &mut self.c.block_of,));
            self.c.invalidate_block_of();
        }
        Ok(changed)
    }
}
impl Drop for StoreMotion<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.locations));
        drop(std::mem::take(&mut self.calls));
        drop(std::mem::take(&mut self.accesses));
        drop(std::mem::take(&mut self.forest));
    }
}

pub static PROMOTE_LOOP_MEMORY: PassFunction = PassFunction {
    run: promote_loop_memory,
};

pub fn promote_loop_memory(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = StoreMotion::new(context);
    if !crate::compat::cpp_try!(pass.run()) {
        return Ok(false);
    }
    // An exit placed before its target can precede the outer header that
    // defines the address of its stores. The pass, and its scratch, lives
    // until the end of the scope, as in the source.
    crate::compat::cpp_try!(restore_definition_order(pass.c));
    Ok(true)
}
