//! Translation of dev/src/opt/loop_lane_packing.cpp.
use super::function_ir_h::*;
use super::loops_cpp::locate_steps;
use super::loops_h::Located;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, LoopTrialBody};
use super::vector_lanes_h::{kMinLoopF64Phis, lane_operation, make_lane_instruction};
use crate::compat::{BadAlloc, vector};

type Pair = [Value; 2];
const kF64: Type = Type(TypeKind::F64.0 as u64);
const kVec: Type = Type(TypeKind::V128.0 as u64);
const kMaxLoopInstructions: usize = 512;
const kMaxExitInstructions: usize = 256;
const kMaxPackedNodes: usize = 192;
const kMaxPlanDepth: u32 = 36;
const kMaxFunctionInstructions: usize = 4096;

#[derive(Clone, Copy)]
#[repr(C)]
struct Packed {
    lanes: Pair,
    left: Pair,
    right: Pair,
    op: VectorOp,
    packed: Value,
    phi: bool,
    emitting: bool,
}

// Select the original member vector without borrowing that member through
// recursive calls on the pass.
#[derive(Clone, Copy)]
enum Into {
    Hot,
    Cold,
    Init,
}

struct Recurrence<'a> {
    cfg: &'a Cfg,
    body: &'a mut FunctionBody,
    r#loop: BlockId,
    pre: BlockId,
    exit: BlockId,
    owners: Vec<i32>,
    horizontal: Vec<i32>,
    backedge: Vec<InstId>,
    loop_defs: Vec<InstId>,
    emission: Vec<u8>,
    scalar_phis: Vec<InstId>,
    new_phis: Vec<InstId>,
    hot: Vec<InstId>,
    cold: Vec<InstId>,
    init: Vec<InstId>,
    updates: Vec<Pair>,
    nodes: Vec<Packed>,
    gathers: Vec<(Pair, Value)>,
    originals: usize,
    valid: bool,
}

impl<'a> Recurrence<'a> {
    fn new(
        c: &'a mut LoopTrialBody<'_>,
        r#loop: BlockId,
        pre: BlockId,
        exit: BlockId,
    ) -> Result<Self, BadAlloc> {
        let (cfg, body) = c.cfg_and_body()?;
        let count = body.temps.len();
        let mut owners = Vec::new();
        vector::assign(&mut owners, count, -1)?;
        let mut horizontal = Vec::new();
        vector::assign(&mut horizontal, count, -1)?;
        let mut backedge = Vec::new();
        vector::assign(&mut backedge, count, kNoId)?;
        let mut loop_defs = Vec::new();
        vector::assign(&mut loop_defs, count, kNoId)?;
        let mut emission = Vec::new();
        vector::assign(&mut emission, count, 0)?;
        Ok(Self {
            cfg,
            body,
            r#loop,
            pre,
            exit,
            owners,
            horizontal,
            backedge,
            loop_defs,
            emission,
            scalar_phis: Vec::new(),
            new_phis: Vec::new(),
            hot: Vec::new(),
            cold: Vec::new(),
            init: Vec::new(),
            updates: Vec::new(),
            nodes: Vec::new(),
            gathers: Vec::new(),
            originals: 0,
            valid: true,
        })
    }
}

impl Recurrence<'_> {
    fn owner(&self, value: Value) -> i32 {
        if value.is(ValueKind::Temp) && (value.index as usize) < self.owners.len() {
            self.owners[value.index as usize]
        } else {
            -1
        }
    }

    fn r#match(&self, v: Pair) -> i32 {
        let n = self.owner(v[0]);
        if n >= 0 && self.nodes[n as usize].lanes == v {
            n
        } else {
            -1
        }
    }

    fn input(&self, phi: InstId, edge: BlockId) -> Value {
        let inst = &self.body.instructions[phi as usize];
        for k in (0..inst.extra_count).step_by(2) {
            let at = (inst.extra_first + k) as usize;
            if self.body.operands[at].index == edge {
                return self.body.operands[at + 1];
            }
        }
        Value::none()
    }

    fn binary(&self, v: Value) -> Option<Instruction> {
        if !v.is(ValueKind::Temp) || self.loop_defs[v.index as usize] == kNoId {
            return None;
        }
        let inst = self.body.instructions[self.loop_defs[v.index as usize] as usize];
        (inst.op == Opcode::Binary && inst.r#type == kF64).then_some(inst)
    }

    fn collect(&mut self) -> Result<bool, BadAlloc> {
        let mut floating_phis = 0;
        let mut i = self.body.blocks[self.r#loop as usize].first;
        while i != self.body.blocks[self.r#loop as usize].last {
            let phi = i;
            let inst = self.body.instructions[i as usize];
            i = inst.next;
            self.originals += 1;
            if self.originals > kMaxLoopInstructions
                || !is_pure(&inst)
                || inst.result == kNoId
                || (inst.op != Opcode::Phi && inst.extra_count != 0)
            {
                return Ok(false);
            }
            let operation = inst.sub;
            if inst.op == Opcode::Binary
                && inst.r#type.is_integer()
                && (BinaryOp::Div.0..=BinaryOp::UMod.0).contains(&operation)
            {
                return Ok(false);
            }
            self.loop_defs[inst.result as usize] = phi;
            if inst.op != Opcode::Phi {
                continue;
            }
            vector::push(&mut self.scalar_phis, phi)?;
            if inst.r#type != kF64 || inst.extra_count != 4 {
                continue;
            }
            let next = self.input(phi, self.r#loop);
            if !next.is(ValueKind::Temp) {
                continue;
            }
            let predecessor = &mut self.backedge[next.index as usize];
            *predecessor = if *predecessor == kNoId {
                phi
            } else {
                kNoId - 1
            };
            floating_phis += 1;
        }
        Ok(floating_phis >= kMinLoopF64Phis)
    }

    fn seed(&mut self, updates: Pair) -> Result<(), BadAlloc> {
        let a = self.binary(updates[0]);
        let b = self.binary(updates[1]);
        let (Some(a), Some(b)) = (a, b) else {
            return Ok(());
        };
        let mut op = VectorOp::Pzero;
        if a.sub != b.sub || a.result == b.result || !lane_operation(BinaryOp(a.sub), kF64, &mut op)
        {
            return Ok(());
        }
        let p = self.backedge[a.result as usize];
        let q = self.backedge[b.result as usize];
        if p >= kNoId - 1 || q >= kNoId - 1 {
            return Ok(());
        }
        let phis = [
            Value::temp(self.body.instructions[p as usize].result),
            Value::temp(self.body.instructions[q as usize].result),
        ];
        if self.owner(phis[0]) >= 0 || self.owner(phis[1]) >= 0 {
            return Ok(());
        }
        for v in phis {
            self.owners[v.index as usize] = self.nodes.len() as i32;
        }
        let node = Packed {
            lanes: phis,
            left: [Value::none(); 2],
            right: [Value::none(); 2],
            op: VectorOp::Pzero,
            packed: Value::none(),
            phi: true,
            emitting: false,
        };
        vector::push(&mut self.nodes, node)?;
        vector::push(&mut self.updates, updates)
    }

    fn find_pairs(&mut self) -> Result<(), BadAlloc> {
        #[repr(C)]
        struct Store {
            value: Value,
            address: Located,
        }
        let mut run: Vec<Store> = Vec::new();
        let mut direction = 0;
        let flush = |this: &mut Self, run: &mut Vec<Store>, direction: &mut i32| {
            if *direction < 0 {
                run.reverse();
            }
            for n in (0..run.len().saturating_sub(1)).step_by(2) {
                this.seed([run[n].value, run[n + 1].value])?;
            }
            run.clear();
            *direction = 0;
            Ok(())
        };
        let mut count = 0;
        let mut i = self.body.blocks[self.exit as usize].first;
        while i != kNoId {
            count += 1;
            if count > kMaxExitInstructions {
                break;
            }
            let inst = self.body.instructions[i as usize];
            i = inst.next;
            if inst.op != Opcode::Store || inst.r#type != kF64 || inst.flags & IF_VOLATILE.0 != 0 {
                continue;
            }
            let at = locate_steps(self.body, inst.ops[1]);
            if !at.known {
                flush(self, &mut run, &mut direction)?;
                continue;
            }
            if let Some(previous) = run.last() {
                let last = previous.address;
                let difference = (at.offset as u64).wrapping_sub(last.offset as u64);
                let next = if last.root != at.root {
                    0
                } else if difference == 8 {
                    1
                } else if difference == (-8i64) as u64 {
                    -1
                } else {
                    0
                };
                if next == 0 || (direction != 0 && direction != next) {
                    flush(self, &mut run, &mut direction)?;
                } else {
                    direction = next;
                }
            }
            vector::push(
                &mut run,
                Store {
                    value: inst.ops[0],
                    address: at,
                },
            )?;
        }
        flush(self, &mut run, &mut direction)
    }

    fn plan(&mut self, values: Pair, depth: u32) -> Result<(), BadAlloc> {
        if depth == kMaxPlanDepth
            || self.nodes.len() >= kMaxPackedNodes
            || values[0] == values[1]
            || self.owner(values[0]) >= 0
            || self.owner(values[1]) >= 0
        {
            return Ok(());
        }
        let a = self.binary(values[0]);
        let b = self.binary(values[1]);
        let (Some(a), Some(b)) = (a, b) else {
            return Ok(());
        };
        let mut op = VectorOp::Pzero;
        if a.sub != b.sub || !lane_operation(BinaryOp(a.sub), kF64, &mut op) {
            return Ok(());
        }
        let n = Packed {
            lanes: values,
            left: [a.ops[0], b.ops[0]],
            right: [a.ops[1], b.ops[1]],
            op,
            packed: Value::none(),
            phi: false,
            emitting: false,
        };
        for v in values {
            self.owners[v.index as usize] = self.nodes.len() as i32;
        }
        vector::push(&mut self.nodes, n)?;
        self.plan(n.left, depth + 1)?;
        self.plan(n.right, depth + 1)
    }

    fn reductions(&mut self) -> Result<(), BadAlloc> {
        let mut i = self.body.blocks[self.r#loop as usize].first;
        while i != self.body.blocks[self.r#loop as usize].last {
            let sum = self.body.instructions[i as usize];
            i = sum.next;
            if sum.op != Opcode::Binary || sum.r#type != kF64 || sum.sub != BinaryOp::Add.0 {
                continue;
            }
            let a = self.binary(sum.ops[0]);
            let b = self.binary(sum.ops[1]);
            let (Some(a), Some(b)) = (a, b) else { continue };
            if a.sub != BinaryOp::Mul.0
                || b.sub != a.sub
                || a.ops[0] != a.ops[1]
                || b.ops[0] != b.ops[1]
                || self.r#match([a.ops[0], b.ops[0]]) < 0
            {
                continue;
            }
            let lanes = [sum.ops[0], sum.ops[1]];
            self.plan(lanes, 0)?;
            self.horizontal[sum.result as usize] = self.r#match(lanes);
        }
        Ok(())
    }

    fn emit(
        &mut self,
        into: Into,
        op: VectorOp,
        (a, b): (Value, Value),
        immediate: i32,
        mut result: TempId,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_lane_instruction(self.body, op, a, b, immediate)?;
        inst.location = location;
        let id = append_instruction(self.body, inst)?;
        if result == kNoId {
            result = append_temp(self.body, inst.r#type, id)?;
        } else {
            self.body.temps[result as usize].def = id;
        }
        self.body.instructions[id as usize].result = result;
        let into = match into {
            Into::Hot => &mut self.hot,
            Into::Cold => &mut self.cold,
            Into::Init => &mut self.init,
        };
        vector::push(into, id)?;
        Ok(Value::temp(result))
    }

    fn gather(&mut self, v: Pair, into: Into) -> Result<Value, BadAlloc> {
        let a = phi_input(self.body, kF64, v[0])?;
        let a = self.emit(into, VectorOp::Fromf64, (a, Value::none()), -1, kNoId, 0)?;
        if v[0] == v[1] {
            return self.emit(into, VectorOp::Pshufd, (a, Value::none()), 0x44, kNoId, 0);
        }
        let b = phi_input(self.body, kF64, v[1])?;
        let b = self.emit(into, VectorOp::Fromf64, (b, Value::none()), -1, kNoId, 0)?;
        self.emit(into, VectorOp::Unpcklpd, (a, b), -1, kNoId, 0)
    }

    fn vector(&mut self, v: Pair) -> Result<Value, BadAlloc> {
        let index = self.r#match(v);
        if index >= 0 {
            let index = index as usize;
            let n = self.nodes[index];
            if !n.packed.is(ValueKind::None) {
                return Ok(n.packed);
            }
            if n.phi || n.emitting {
                self.valid = false;
                return Ok(Value::none());
            }
            self.nodes[index].emitting = true;
            let a = self.vector(n.left)?;
            let b = self.vector(n.right)?;
            self.nodes[index].emitting = false;
            let location =
                self.body.instructions[self.loop_defs[n.lanes[0].index as usize] as usize].location;
            let packed = self.emit(Into::Hot, n.op, (a, b), -1, kNoId, location)?;
            self.nodes[index].packed = packed;
            return Ok(packed);
        }
        for &(lanes, packed) in &self.gathers {
            if lanes == v {
                return Ok(packed);
            }
        }
        let mut local = false;
        for lane in v {
            local |= lane.is(ValueKind::Temp) && self.loop_defs[lane.index as usize] != kNoId;
            self.scalar(lane)?;
        }
        let packed = self.gather(v, if local { Into::Hot } else { Into::Init })?;
        vector::push(&mut self.gathers, (v, packed))?;
        Ok(packed)
    }

    fn extract(&mut self, v: Value, into: Into) -> Result<(), BadAlloc> {
        let n = self.nodes[self.owner(v) as usize];
        let mut packed = self.vector(n.lanes)?;
        let location = self.body.instructions[self.loop_defs[v.index as usize] as usize].location;
        if v == n.lanes[1] {
            packed = self.emit(
                into,
                VectorOp::Unpckhpd,
                (packed, packed),
                -1,
                kNoId,
                location,
            )?;
        }
        self.emit(
            into,
            VectorOp::Tof64,
            (packed, Value::none()),
            -1,
            v.index,
            location,
        )?;
        Ok(())
    }

    fn scalar(&mut self, v: Value) -> Result<(), BadAlloc> {
        let index = v.index as usize;
        if !v.is(ValueKind::Temp) || index >= self.loop_defs.len() || self.loop_defs[index] == kNoId
        {
            return Ok(());
        }
        let state = self.emission[index];
        if state == 1 {
            self.valid = false;
            return Ok(());
        }
        if state != 0 {
            return Ok(());
        }
        self.emission[index] = 1;
        let h = self.horizontal[index];
        if h >= 0 {
            let location = self.body.instructions[self.loop_defs[index] as usize].location;
            let pair = self.vector(self.nodes[h as usize].lanes)?;
            let swap = self.emit(
                Into::Hot,
                VectorOp::Pshufd,
                (pair, Value::none()),
                0x4e,
                kNoId,
                location,
            )?;
            let sum = self.emit(
                Into::Hot,
                VectorOp::Addpd,
                (pair, swap),
                -1,
                kNoId,
                location,
            )?;
            self.emit(
                Into::Hot,
                VectorOp::Tof64,
                (sum, Value::none()),
                -1,
                v.index,
                location,
            )?;
        } else if self.owner(v) >= 0 {
            self.extract(v, Into::Hot)?;
        } else {
            let id = self.loop_defs[index];
            let inst = self.body.instructions[id as usize];
            if inst.op != Opcode::Phi {
                for operand in inst.ops {
                    self.scalar(operand)?;
                }
                vector::push(&mut self.hot, id)?;
            }
        }
        self.emission[index] = 2;
        Ok(())
    }

    fn emit_phis(&mut self) -> Result<(), BadAlloc> {
        for n in 0..self.updates.len() {
            let inst = make_instruction(Opcode::Phi, kVec);
            let id = append_instruction(self.body, inst)?;
            let out = append_temp(self.body, kVec, id)?;
            self.body.instructions[id as usize].result = out;
            self.nodes[n].packed = Value::temp(out);
            vector::push(&mut self.new_phis, id)?;
        }
        for n in 0..self.scalar_phis.len() {
            let p = self.scalar_phis[n];
            if self.owner(Value::temp(self.body.instructions[p as usize].result)) < 0 {
                self.scalar(self.input(p, self.r#loop))?;
            }
        }
        for n in 0..self.updates.len() {
            let lanes = self.nodes[n].lanes;
            let initial = [
                self.input(self.loop_defs[lanes[0].index as usize], self.pre),
                self.input(self.loop_defs[lanes[1].index as usize], self.pre),
            ];
            let start = self.gather(initial, Into::Init)?;
            let step = self.vector(self.updates[n])?;
            let inst = &mut self.body.instructions[self.new_phis[n] as usize];
            inst.extra_first = self.body.operands.len() as u32;
            inst.extra_count = 4;
            vector::insert_copy(
                &mut self.body.operands,
                &[
                    Value::block(self.r#loop),
                    step,
                    Value::block(self.pre),
                    start,
                ],
            )?;
        }
        Ok(())
    }

    fn project_exit_values(&mut self) -> Result<(), BadAlloc> {
        let mut escaping = Vec::new();
        for k in 0..self.body.layout.len() {
            let b = self.body.layout[k];
            if b == self.r#loop {
                continue;
            }
            let mut i = self.body.blocks[b as usize].first;
            while i != kNoId {
                let inst = self.body.instructions[i as usize];
                let mut r#use = |this: &mut Self, v: Value, at: BlockId| {
                    let index = v.index as usize;
                    if !v.is(ValueKind::Temp)
                        || index >= this.loop_defs.len()
                        || this.loop_defs[index] == kNoId
                    {
                        return Ok(());
                    }
                    if !this.cfg.reachable(at) || !this.cfg.dominates(this.exit, at) {
                        this.valid = false;
                    } else if this.owner(v) < 0 {
                        this.scalar(v)?;
                    } else if this.emission[index] == 0 {
                        this.vector(this.nodes[this.owner(v) as usize].lanes)?;
                        vector::push(&mut escaping, v)?;
                    }
                    Ok(())
                };
                // Copy one operand at each visit so vector demand can take
                // the exclusive body while leaving the original traversal live.
                if inst.op == Opcode::Phi {
                    for n in (0..inst.extra_count).step_by(2) {
                        let at = (inst.extra_first + n) as usize;
                        let edge = self.body.operands[at].index;
                        let v = self.body.operands[at + 1];
                        r#use(self, v, edge)?;
                    }
                } else {
                    for v in inst.ops {
                        r#use(self, v, b)?;
                    }
                    for n in 0..inst.extra_count {
                        let v = self.body.operands[(inst.extra_first + n) as usize];
                        r#use(self, v, b)?;
                    }
                }
                i = self.body.instructions[i as usize].next;
            }
        }
        for &v in &escaping {
            if self.emission[v.index as usize] == 0 {
                self.extract(v, Into::Cold)?;
                self.emission[v.index as usize] = 2;
            }
        }
        Ok(())
    }

    fn link(&mut self) {
        let mut tail = kNoId;
        for &p in &self.scalar_phis {
            if self.owner(Value::temp(self.body.instructions[p as usize].result)) < 0 {
                if tail == kNoId {
                    self.body.blocks[self.r#loop as usize].first = p;
                } else {
                    self.body.instructions[tail as usize].next = p;
                }
                tail = p;
            }
        }
        for list in [&self.new_phis, &self.hot] {
            for &i in list {
                if tail == kNoId {
                    self.body.blocks[self.r#loop as usize].first = i;
                } else {
                    self.body.instructions[tail as usize].next = i;
                }
                tail = i;
            }
        }
        self.body.instructions[tail as usize].next = self.body.blocks[self.r#loop as usize].last;
        tail = kNoId;
        let mut i = self.body.blocks[self.pre as usize].first;
        while i != self.body.blocks[self.pre as usize].last {
            tail = i;
            i = self.body.instructions[i as usize].next;
        }
        for &i in &self.init {
            insert_after(self.body, self.pre, tail, i);
            tail = i;
        }
        tail = kNoId;
        for &i in &self.cold {
            insert_after(self.body, self.exit, tail, i);
            tail = i;
        }
    }

    fn rewrite(&mut self) -> Result<bool, BadAlloc> {
        if !self.collect()? {
            return Ok(false);
        }
        self.find_pairs()?;
        if self.updates.len() < 4 {
            return Ok(false);
        }
        for n in 0..self.updates.len() {
            self.plan(self.updates[n], 0)?;
        }
        if self.nodes.len() < self.updates.len() * 2 + 6 {
            return Ok(false);
        }
        self.reductions()?;
        self.emit_phis()?;
        let term = self.body.instructions[self.body.blocks[self.r#loop as usize].last as usize];
        for v in term.ops {
            self.scalar(v)?;
        }
        self.project_exit_values()?;
        if !self.valid || self.hot.len() + self.new_phis.len() >= self.originals {
            return Ok(false);
        }
        self.link();
        Ok(true)
    }
}

impl Drop for Recurrence<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.gathers));
        drop(std::mem::take(&mut self.nodes));
        drop(std::mem::take(&mut self.updates));
        drop(std::mem::take(&mut self.init));
        drop(std::mem::take(&mut self.cold));
        drop(std::mem::take(&mut self.hot));
        drop(std::mem::take(&mut self.new_phis));
        drop(std::mem::take(&mut self.scalar_phis));
        drop(std::mem::take(&mut self.emission));
        drop(std::mem::take(&mut self.loop_defs));
        drop(std::mem::take(&mut self.backedge));
        drop(std::mem::take(&mut self.horizontal));
        drop(std::mem::take(&mut self.owners));
    }
}

pub fn pack_loop_lanes(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    {
        if context.body.instructions.len() > kMaxFunctionInstructions || !context.no_eh() {
            return Ok(false);
        }
        let (cfg, body, mut trial, mut versions) = context.ensure_cfg_and_loop_trial()?;
        for &b in &cfg.rpo {
            let source = &*body;
            let last = source.blocks[b as usize].last;
            if last == kNoId
                || source.instructions[last as usize].op != Opcode::Branch
                || cfg.pred_count(b) != 2
                || cfg.succ_count(b) != 2
            {
                continue;
            }
            let pred = cfg.pred.row_slice(b);
            let succ = cfg.succ.row_slice(b);
            if pred[0] != b && pred[1] != b {
                continue;
            }
            let pre = pred[usize::from(pred[0] == b)];
            let exit = succ[usize::from(succ[0] == b)];
            let first = source.blocks[exit as usize].first;
            if cfg.pred_count(exit) != 1
                || first == kNoId
                || source.instructions[first as usize].op == Opcode::Phi
            {
                continue;
            }
            let mut phis = 0;
            let mut i = source.blocks[b as usize].first;
            while i != kNoId {
                let inst = &source.instructions[i as usize];
                if inst.op != Opcode::Phi {
                    break;
                }
                phis += u32::from(inst.r#type == kF64);
                i = inst.next;
            }
            if phis < kMinLoopF64Phis {
                continue;
            }
            let mut copy = FunctionBody::default();
            copy.parameter_count = source.parameter_count;
            copy.construction_state = source.construction_state;
            copy.pointer_bytes = source.pointer_bytes;
            vector::assign_copy(&mut copy.temps, &source.temps)?;
            vector::assign_copy(&mut copy.slots, &source.slots)?;
            vector::assign_copy(&mut copy.blocks, &source.blocks)?;
            vector::assign_copy(&mut copy.layout, &source.layout)?;
            vector::assign_copy(&mut copy.instructions, &source.instructions)?;
            vector::assign_copy(&mut copy.operands, &source.operands)?;
            vector::assign_copy(&mut copy.literals, &source.literals)?;
            vector::assign_copy(&mut copy.locations, &source.locations)?;
            vector::assign_copy(&mut copy.argument_facts, &source.argument_facts)?;
            vector::assign_copy(&mut copy.code_labels, &source.code_labels)?;
            let mut trial = trial.for_body(&mut copy);
            let mut change = Recurrence::new(&mut trial, b, pre, exit)?;
            if change.rewrite()? {
                // Move the trial's vectors through its exclusive borrow. Keep
                // the pass alive until return and replace the destination
                // fields in the source's implicit move-assignment order.
                let destination = &mut *body;
                let copy = &mut *change.body;
                destination.parameter_count = copy.parameter_count;
                destination.construction_state = copy.construction_state;
                destination.pointer_bytes = copy.pointer_bytes;
                destination.temps = std::mem::take(&mut copy.temps);
                destination.slots = std::mem::take(&mut copy.slots);
                destination.blocks = std::mem::take(&mut copy.blocks);
                destination.layout = std::mem::take(&mut copy.layout);
                destination.instructions = std::mem::take(&mut copy.instructions);
                destination.operands = std::mem::take(&mut copy.operands);
                destination.literals = std::mem::take(&mut copy.literals);
                destination.locations = std::mem::take(&mut copy.locations);
                destination.argument_facts = std::mem::take(&mut copy.argument_facts);
                destination.code_labels = std::mem::take(&mut copy.code_labels);
                versions.invalidate();
                return Ok(true);
            }
        }
        Ok(false)
    }
}
