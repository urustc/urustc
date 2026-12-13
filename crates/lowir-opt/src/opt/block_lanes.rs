//! Translation of dev/src/opt/block_lanes.cpp.
use super::function_ir_h::*;
use super::loops_cpp::{locate_steps, strided_address, strided_apart};
use super::loops_h::Located;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_model_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::{literal_constant, normalize_integer, same_constant};
use super::vector_lanes_h::{
    kMinLoopF64Phis, lane_bytes, lane_operation, make_lane_instruction, pack_loop_lanes,
};
use crate::compat::{BadAlloc, sort, vector};

const kBlockStores: usize = 64;
const kMaxNodes: usize = 24;
const kMaxDepth: u32 = 8;
const kMaxLanes: usize = 4;
const kSumLinks: u32 = 64;
const kKeptVectors: usize = 4;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NodeKind {
    Gather,
    Splat,
    Loaded,
    Operation,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Node {
    kind: NodeKind,
    op: VectorOp,
    immediate: i32,
    lanes: [Value; kMaxLanes],
    left: i32,
    right: i32,
    made: Value,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Stored {
    id: InstId,
    at: Located,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Kept {
    phi: TempId,
    entry: BlockId,
    exit: BlockId,
    identity: Value,
    next: [Value; kKeptVectors],
    count: u32,
    fed: u32,
    joined: Value,
    fold: [InstId; 2],
}

fn reduction_lanes(op: BinaryOp, out: &mut VectorOp) -> bool {
    *out = match op {
        BinaryOp::Add => VectorOp::Paddd,
        BinaryOp::And => VectorOp::Pand,
        BinaryOp::Or => VectorOp::Por,
        BinaryOp::Xor => VectorOp::Pxor,
        _ => return false,
    };
    true
}

struct BlockLanes<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    position: Vec<u32>,
    uses: Vec<u32>,
    escaped: Vec<u8>,
    nodes: Vec<Node>,
    kept: Vec<Kept>,
    ops: Vec<InstId>,
    shared: usize,
    lanes: u32,
    lane_type: Type,
    block: BlockId,
    tail: InstId,
}
impl<'a, 'ctx> BlockLanes<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            position: Vec::new(),
            uses: Vec::new(),
            escaped: Vec::new(),
            nodes: Vec::new(),
            kept: Vec::new(),
            ops: Vec::new(),
            shared: 0,
            lanes: 2,
            lane_type: Type::scalar(TypeKind::F64),
            block: kNoId,
            tail: kNoId,
        }
    }
    /// The lent body, read through the context's loan.
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.c.body
    }
}
impl BlockLanes<'_, '_> {
    fn pure(&self, inst: &Instruction) -> bool {
        matches!(
            inst.op,
            Opcode::Binary
                | Opcode::Unary
                | Opcode::Convert
                | Opcode::Compare
                | Opcode::Index
                | Opcode::Addr
                | Opcode::Copy
                | Opcode::Select
                | Opcode::Vector
        )
    }
    fn apart(
        &self,
        store: &Instruction,
        address: Value,
        at: &Located,
        bytes: u64,
        r#type: Type,
        typed: bool,
    ) -> Result<bool, BadAlloc> {
        {
            let body = self.body();
            let there = locate_steps(body, store.ops[1]);
            let size = storage_bytes(store.r#type);
            let named_a = there.root.is(ValueKind::Slot) || there.root.is(ValueKind::Symbol);
            let named_b = at.root.is(ValueKind::Slot) || at.root.is(ValueKind::Symbol);
            if there.root == at.root {
                return Ok(there.known
                    && at.known
                    && (there.offset >= at.offset.wrapping_add(bytes as i64)
                        || at.offset >= there.offset.wrapping_add(size as i64)));
            }
            if named_a && named_b {
                return Ok(true);
            }
            if (there.root.is(ValueKind::Slot) && self.escaped[there.root.index as usize] == 0)
                || (at.root.is(ValueKind::Slot) && self.escaped[at.root.index as usize] == 0)
            {
                return Ok(true);
            }
            if store.flags & IF_TYPED.0 != 0 && typed && typed_types_apart(store.r#type, r#type) {
                return Ok(true);
            }
            // The pinned host C++ evaluates the right address argument first.
            // Each walk owns fallible scratch, so preserve its allocation/failure order.
            let b = strided_address(body, address);
            let b = crate::compat::cpp_try!(b);
            let a = strided_address(body, store.ops[1]);
            let a = crate::compat::cpp_try!(a);
            Ok(strided_apart(&a, size, &b, bytes))
        }
    }
    fn stores_move(&self, stores: &[Stored], first: usize, last: InstId) -> Result<bool, BadAlloc> {
        {
            let body = self.body();
            for lane in 0..self.lanes as usize {
                let id = stores[first + lane].id;
                if id == last {
                    continue;
                }
                let store = &body.instructions[id as usize];
                let bytes = storage_bytes(store.r#type);
                let typed = store.flags & IF_TYPED.0 != 0;
                let mut i = store.next;
                while i != last {
                    let inst = &body.instructions[i as usize];
                    if self.pure(inst) {
                        i = body.instructions[i as usize].next;
                        continue;
                    }
                    let mut ok = false;
                    if inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0 {
                        let mut read = *inst;
                        read.ops[1] = inst.ops[0];
                        ok = {
                            let hoisted = self.apart(
                                &read,
                                store.ops[1],
                                &stores[first + lane].at,
                                bytes,
                                store.r#type,
                                typed,
                            );
                            crate::compat::cpp_try!(hoisted)
                        };
                    } else if inst.op == Opcode::Store && inst.flags & IF_VOLATILE.0 == 0 {
                        ok = {
                            let hoisted = self.apart(
                                inst,
                                store.ops[1],
                                &stores[first + lane].at,
                                bytes,
                                store.r#type,
                                typed,
                            );
                            crate::compat::cpp_try!(hoisted)
                        };
                    }
                    if !ok {
                        return Ok(false);
                    }
                    i = body.instructions[i as usize].next;
                }
            }
            Ok(true)
        }
    }
    fn load_moves(
        &self,
        load: InstId,
        stores: &[Stored],
        first: usize,
        last: InstId,
    ) -> Result<bool, BadAlloc> {
        {
            let body = self.body();
            let read = &body.instructions[load as usize];
            let at = locate_steps(body, read.ops[0]);
            let bytes = storage_bytes(read.r#type);
            let typed = read.flags & IF_TYPED.0 != 0;
            for lane in 0..self.lanes as usize {
                if first + lane >= stores.len() {
                    break;
                }
                let id = stores[first + lane].id;
                if self.position[id as usize] < self.position[load as usize]
                    && !{
                        let hoisted = self.apart(
                            &body.instructions[id as usize],
                            read.ops[0],
                            &at,
                            bytes,
                            read.r#type,
                            typed,
                        );
                        crate::compat::cpp_try!(hoisted)
                    }
                {
                    return Ok(false);
                }
            }
            let mut i = read.next;
            while i != last {
                let inst = &body.instructions[i as usize];
                if self.pure(inst) || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0) {
                    i = body.instructions[i as usize].next;
                    continue;
                }
                if inst.op != Opcode::Store || inst.flags & IF_VOLATILE.0 != 0 {
                    return Ok(false);
                }
                let mut ours = false;
                for lane in 0..self.lanes as usize {
                    if first + lane >= stores.len() {
                        break;
                    }
                    ours = ours || stores[first + lane].id == i;
                }
                if !ours
                    && !{
                        let hoisted = self.apart(inst, read.ops[0], &at, bytes, read.r#type, typed);
                        crate::compat::cpp_try!(hoisted)
                    }
                {
                    return Ok(false);
                }
                i = body.instructions[i as usize].next;
            }
            Ok(true)
        }
    }
    fn same_block(&self, b: BlockId, v: Value) -> bool {
        let body_ref = self.body();
        v.is(ValueKind::Temp)
            && (v.index as usize) < body_ref.temps.len()
            && (&body_ref.temps)[v.index as usize].def != kNoId
            && self.c.block_of[(&body_ref.temps)[v.index as usize].def as usize] == b
    }
    fn adjacent_loads(&self, lanes: &[Value; kMaxLanes]) -> bool {
        {
            let body = self.body();
            let mut base = Located {
                root: Value::none(),
                offset: 0,
                known: true,
            };
            for (lane, lane_entry) in lanes[..self.lanes as usize].iter().enumerate() {
                let inst = &body.instructions[body.temps[lane_entry.index as usize].def as usize];
                if inst.op != Opcode::Load
                    || inst.flags & IF_VOLATILE.0 != 0
                    || inst.r#type != self.lane_type
                {
                    return false;
                }
                let at = locate_steps(body, inst.ops[0]);
                if !at.known {
                    return false;
                }
                if lane == 0 {
                    base = at;
                } else if at.root != base.root
                    || at.offset
                        != base.offset.wrapping_add(
                            (lane as u64).wrapping_mul(storage_bytes(self.lane_type)) as i64,
                        )
                {
                    return false;
                }
            }
            true
        }
    }
    fn add_gather(&mut self, lanes: &[Value; kMaxLanes]) -> Result<i32, BadAlloc> {
        let mut node = Node {
            kind: NodeKind::Splat,
            op: VectorOp::Addpd,
            immediate: -1,
            lanes: [Value::none(); kMaxLanes],
            left: -1,
            right: -1,
            made: Value::none(),
        };
        for lane in 0..self.lanes as usize {
            node.lanes[lane] = lanes[lane];
            if !self.same(lanes[lane], lanes[0]) {
                node.kind = NodeKind::Gather;
            }
        }
        crate::compat::cpp_try!(vector::push(&mut self.nodes, node));
        Ok((self.nodes.len() as i32).wrapping_sub(1))
    }
    fn match_score(&self, a: &[Value; kMaxLanes], b: &[Value; kMaxLanes]) -> i32 {
        {
            let body = self.body();
            let mut score = 0;
            for lanes in [a, b] {
                let (mut temps, mut same) = (true, true);
                for lane in 0..self.lanes as usize {
                    temps = temps
                        && lanes[lane].is(ValueKind::Temp)
                        && (lanes[lane].index as usize) < body.temps.len()
                        && body.temps[lanes[lane].index as usize].def != kNoId;
                    same = same && self.same(lanes[lane], lanes[0]);
                }
                if same {
                    score += 1;
                }
                if !temps {
                    continue;
                }
                let loads = self.adjacent_loads(lanes);
                let mut ops = true;
                let first = &body.instructions[body.temps[lanes[0].index as usize].def as usize];
                for lane_entry in lanes[..self.lanes as usize].iter().skip(1) {
                    let inst =
                        &body.instructions[body.temps[lane_entry.index as usize].def as usize];
                    ops = ops && inst.op == first.op && inst.sub == first.sub;
                }
                score += if loads {
                    4
                } else if ops {
                    2
                } else {
                    0
                };
            }
            score
        }
    }
    fn build(
        &mut self,
        b: BlockId,
        lanes: &[Value; kMaxLanes],
        stores: &[Stored],
        first: usize,
        last: InstId,
        depth: u32,
    ) -> Result<i32, BadAlloc> {
        if depth >= kMaxDepth || self.nodes.len() - self.shared >= kMaxNodes {
            return self.add_gather(lanes);
        }
        let mut here = true;
        for lane_entry in lanes[..self.lanes as usize].iter() {
            here = here && self.same_block(b, *lane_entry);
        }
        if !here {
            return self.add_gather(lanes);
        }
        for n in 0..self.nodes.len() {
            let mut same = self.nodes[n].kind >= NodeKind::Loaded;
            let mut lane = 0;
            while lane < self.lanes as usize && same {
                same = self.nodes[n].lanes[lane] == lanes[lane];
                lane += 1;
            }
            if same {
                return Ok(n as i32);
            }
        }
        for known in &self.nodes {
            for lane in 0..if known.kind >= NodeKind::Loaded {
                self.lanes as usize
            } else {
                0
            } {
                for other in 0..self.lanes as usize {
                    if known.lanes[lane] == lanes[other] {
                        return self.add_gather(lanes);
                    }
                }
            }
        }
        for lane in 1..self.lanes as usize {
            if lanes[lane] == lanes[0] {
                return self.add_gather(lanes);
            }
        }
        if self.adjacent_loads(lanes) {
            let mut moves = true;
            let mut lane = 0;
            while lane < self.lanes as usize && moves {
                let def = (&self.c.body.temps)[lanes[lane].index as usize].def;
                moves = crate::compat::cpp_try!(self.load_moves(def, stores, first, last));
                lane += 1;
            }
            if !moves {
                return self.add_gather(lanes);
            }
            let index = crate::compat::cpp_try!(self.add_gather(lanes));
            self.nodes[index as usize].kind = NodeKind::Loaded;
            return Ok(index);
        }
        let head =
            (&self.c.body.instructions)[(&self.c.body.temps)[lanes[0].index as usize].def as usize];
        let binary = head.op == Opcode::Binary && head.r#type == self.lane_type;
        let root = head.op == Opcode::Unary
            && head.r#type == self.lane_type
            && UnaryOp(head.sub) == UnaryOp::Sqrt;
        let binary_op = BinaryOp(head.sub);
        let shift = binary
            && self.lane_type.is_integer()
            && matches!(binary_op, BinaryOp::Shl | BinaryOp::UShr | BinaryOp::Shr);
        if !binary && !root {
            return self.add_gather(lanes);
        }
        let body_ref = &*self.c.body;
        for lane in 1..self.lanes as usize {
            let inst = (&body_ref.instructions)
                [(&body_ref.temps)[lanes[lane].index as usize].def as usize];
            if inst.op != head.op || inst.sub != head.sub || inst.r#type != head.r#type {
                return self.add_gather(lanes);
            }
            if shift
                && (!inst.ops[1].is(ValueKind::Integer) || !head.ops[1].is(ValueKind::Integer) || {
                    let a = (&body_ref.literals)[inst.ops[1].index as usize];
                    let b = (&body_ref.literals)[head.ops[1].index as usize];
                    a.low != b.low || a.high != b.high
                })
            {
                return self.add_gather(lanes);
            }
        }
        let mut op = VectorOp::Addpd;
        if root {
            op = if self.lanes == 2 {
                VectorOp::Sqrtpd
            } else {
                VectorOp::Sqrtps
            };
        } else if shift {
            if !head.ops[1].is(ValueKind::Integer)
                || (&self.c.body.literals)[head.ops[1].index as usize].low >= 32
            {
                return self.add_gather(lanes);
            }
            op = if binary_op == BinaryOp::Shl {
                VectorOp::Pslldi
            } else if binary_op == BinaryOp::UShr {
                VectorOp::Psrldi
            } else {
                VectorOp::Psradi
            };
        } else if self.lane_type.is_integer()
            && BinaryOp(head.sub) == BinaryOp::Mul
            && self.c.costs.packed_i32_multiply
        {
            op = VectorOp::Pmulld;
        } else if !lane_operation(BinaryOp(head.sub), self.lane_type, &mut op) {
            return self.add_gather(lanes);
        }
        let index = crate::compat::cpp_try!(self.add_gather(lanes)) as usize;
        self.nodes[index].kind = NodeKind::Operation;
        self.nodes[index].op = op;
        if shift {
            self.nodes[index].immediate =
                (&self.c.body.literals)[head.ops[1].index as usize].low as i32;
        }
        let mut left = [Value::none(); kMaxLanes];
        let mut right = [Value::none(); kMaxLanes];
        let body_ref = &*self.c.body;
        for lane in 0..self.lanes as usize {
            let inst = (&body_ref.instructions)
                [(&body_ref.temps)[lanes[lane].index as usize].def as usize];
            left[lane] = inst.ops[0];
            right[lane] = if root { Value::none() } else { inst.ops[1] };
        }
        if root || shift {
            let child =
                crate::compat::cpp_try!(self.build(b, &left, stores, first, last, depth + 1,));
            self.nodes[index].left = child;
            return Ok(index as i32);
        }
        if matches!(
            op,
            VectorOp::Addpd
                | VectorOp::Addps
                | VectorOp::Mulpd
                | VectorOp::Mulps
                | VectorOp::Paddd
                | VectorOp::Pmulld
                | VectorOp::Pand
                | VectorOp::Por
                | VectorOp::Pxor
        ) {
            for lane in 1..self.lanes as usize {
                let kept = self.match_score(&left, &right);
                std::mem::swap(&mut left[lane], &mut right[lane]);
                if self.match_score(&left, &right) <= kept {
                    std::mem::swap(&mut left[lane], &mut right[lane]);
                }
            }
        }
        let l = crate::compat::cpp_try!(self.build(b, &left, stores, first, last, depth + 1));
        self.nodes[index].left = l;
        let r = crate::compat::cpp_try!(self.build(b, &right, stores, first, last, depth + 1));
        self.nodes[index].right = r;
        Ok(index as i32)
    }
    fn net_gain(&mut self, b: BlockId, roots: &[i32]) -> Result<i32, BadAlloc> {
        let mut removed = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut removed,
            self.nodes.len() * kMaxLanes,
            0u32,
        ));
        let mut parents = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut parents, self.nodes.len(), 0u32));
        let mut seen = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut seen, self.nodes.len(), 0u32));
        let mut needed = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut needed, self.nodes.len(), 0u8));
        for node in &self.nodes {
            if node.kind == NodeKind::Operation {
                if node.left >= 0 {
                    parents[node.left as usize] = parents[node.left as usize].wrapping_add(1);
                }
                if node.right >= 0 {
                    parents[node.right as usize] = parents[node.right as usize].wrapping_add(1);
                }
            }
        }
        let mut ready = Vec::new();
        let mut gain = 0i32;
        // Closure preserves C++ reverse local destruction on every Result exit.
        let result = (|| {
            for &root in roots {
                gain = gain.wrapping_add(self.lanes as i32 - 1);
                for lane in 0..self.lanes as usize {
                    let r = &mut removed[root as usize * kMaxLanes + lane];
                    *r = r.wrapping_add(1);
                }
                needed[root as usize] = 1;
                if parents[root as usize] == 0 {
                    crate::compat::cpp_try!(vector::push(&mut ready, root));
                }
            }
            while let Some(n) = ready.pop() {
                let n = n as usize;
                let mut node = self.nodes[n];
                let operation = node.kind == NodeKind::Operation;
                if needed[n] == 0 {
                    for child in [node.left, node.right] {
                        if operation && child >= 0 {
                            seen[child as usize] = seen[child as usize].wrapping_add(1);
                            if seen[child as usize] == parents[child as usize] {
                                crate::compat::cpp_try!(vector::push(&mut ready, child));
                            }
                        }
                    }
                    continue;
                }
                let mut going = 0i32;
                let mut goes = 0u8;
                for lane in 0..self.lanes as usize {
                    let v = node.lanes[lane];
                    let r = removed[n * kMaxLanes + lane];
                    // A previous round can append temps after the use census.
                    // They have no entry in that snapshot, so no counted use
                    // can be removed for them.
                    if r != 0
                        && v.is(ValueKind::Temp)
                        && self.uses.get(v.index as usize) == Some(&r)
                    {
                        going += 1;
                        goes |= 1u8 << lane;
                    }
                }
                if going == 0 && node.kind >= NodeKind::Loaded {
                    let mut splat = true;
                    for lane in 1..self.lanes as usize {
                        splat = splat && node.lanes[lane] == node.lanes[0];
                    }
                    node.kind = if splat {
                        NodeKind::Splat
                    } else {
                        NodeKind::Gather
                    };
                }
                self.nodes[n].kind = node.kind;
                let reads = node.kind == NodeKind::Operation;
                if node.kind == NodeKind::Gather || node.kind == NodeKind::Splat {
                    gain = gain.wrapping_sub(if node.kind == NodeKind::Splat {
                        1
                    } else {
                        self.lanes as i32 - 1
                    });
                    let packed = if node.kind == NodeKind::Splat {
                        1
                    } else {
                        self.lanes as usize
                    };
                    for lane in 0..packed {
                        if !node.lanes[lane].is(ValueKind::Temp)
                            || self.lane_type.is_integer() && self.same_block(b, node.lanes[lane])
                        {
                            gain = gain.wrapping_sub(1);
                        }
                    }
                } else {
                    gain = gain.wrapping_add(going - 1);
                }
                for child in [node.left, node.right] {
                    if !operation || child < 0 {
                        continue;
                    }
                    let c = child as usize;
                    if reads {
                        needed[c] = 1;
                        for lane in 0..self.lanes as usize {
                            if goes >> lane & 1 != 0 {
                                removed[c * kMaxLanes + lane] =
                                    removed[c * kMaxLanes + lane].wrapping_add(1);
                            }
                        }
                    }
                    seen[c] = seen[c].wrapping_add(1);
                    if seen[c] == parents[c] {
                        crate::compat::cpp_try!(vector::push(&mut ready, child));
                    }
                }
            }
            Ok(gain)
        })();
        drop(ready);
        drop(needed);
        drop(seen);
        drop(parents);
        drop(removed);
        result
    }
    fn emit(&mut self, inst: Instruction, r#type: Type) -> Result<Value, BadAlloc> {
        let body_ref = &mut *self.c.body;
        {
            let called = append_instruction(&mut *body_ref, inst);
            let id = crate::compat::cpp_try!(called);
            let mut out = Value::none();
            if !r#type.is_void() {
                let result = crate::compat::cpp_try!(append_temp(&mut *body_ref, r#type, id));
                (&mut body_ref.instructions)[id as usize].result = result;
                out = Value::temp(result);
            }
            insert_after(&mut *body_ref, self.block, self.tail, id);
            crate::compat::cpp_try!(vector::resize(
                &mut self.c.block_of,
                body_ref.instructions.len(),
                kNoId,
            ));
            self.c.block_of[id as usize] = self.block;
            self.tail = id;
            Ok(out)
        }
    }
    fn vector(
        &mut self,
        op: VectorOp,
        a: Value,
        b: Value,
        immediate: i32,
    ) -> Result<Value, BadAlloc> {
        let inst = make_lane_instruction(&mut self.c.body, op, a, b, immediate)?;
        self.emit(inst, inst.r#type)
    }
    fn lane_value(&mut self, v: Value) -> Result<Value, BadAlloc> {
        let body_ref = &mut *self.c.body;
        if self.lane_type.is_integer() {
            let mut copy = make_instruction(Opcode::Copy, Type::scalar(TypeKind::I32));
            copy.ops[0] = crate::compat::cpp_try!(phi_input(&mut *body_ref, self.lane_type, v));
            let scalar = crate::compat::cpp_try!(self.emit(copy, copy.r#type));
            return self.vector(VectorOp::Fromi32, scalar, Value::none(), -1);
        }
        let input = crate::compat::cpp_try!(phi_input(&mut *body_ref, self.lane_type, v));
        self.vector(
            if self.lanes == 2 {
                VectorOp::Fromf64
            } else {
                VectorOp::Fromf32
            },
            input,
            Value::none(),
            -1,
        )
    }
    fn make(&mut self, index: i32) -> Result<Value, BadAlloc> {
        let body_ref = &*self.c.body;
        let index = index as usize;
        if !self.nodes[index].made.is(ValueKind::None) {
            return Ok(self.nodes[index].made);
        }
        let node = self.nodes[index];
        let out = match node.kind {
            NodeKind::Splat => {
                let lane = crate::compat::cpp_try!(self.lane_value(node.lanes[0]));
                crate::compat::cpp_try!(self.vector(
                    VectorOp::Pshufd,
                    lane,
                    Value::none(),
                    if self.lanes == 2 { 0x44 } else { 0 },
                ))
            }
            NodeKind::Gather => {
                if self.lanes == 2 {
                    let low = crate::compat::cpp_try!(self.lane_value(node.lanes[0]));
                    let high = crate::compat::cpp_try!(self.lane_value(node.lanes[1]));
                    crate::compat::cpp_try!(self.vector(VectorOp::Unpcklpd, low, high, -1))
                } else {
                    let a = crate::compat::cpp_try!(self.lane_value(node.lanes[0]));
                    let b = crate::compat::cpp_try!(self.lane_value(node.lanes[1]));
                    let c = crate::compat::cpp_try!(self.lane_value(node.lanes[2]));
                    let d = crate::compat::cpp_try!(self.lane_value(node.lanes[3]));
                    let integer = self.lane_type.is_integer();
                    let low = crate::compat::cpp_try!(self.vector(
                        if integer {
                            VectorOp::Punpckldq
                        } else {
                            VectorOp::Unpcklps
                        },
                        a,
                        b,
                        -1
                    ));
                    let high = crate::compat::cpp_try!(self.vector(
                        if integer {
                            VectorOp::Punpckldq
                        } else {
                            VectorOp::Unpcklps
                        },
                        c,
                        d,
                        -1
                    ));
                    crate::compat::cpp_try!(self.vector(
                        if integer {
                            VectorOp::Punpcklqdq
                        } else {
                            VectorOp::Movlhps
                        },
                        low,
                        high,
                        -1
                    ))
                }
            }
            NodeKind::Loaded => {
                let mut load = make_instruction(Opcode::Load, Type::scalar(TypeKind::V128));
                let first = (&body_ref.instructions)
                    [(&body_ref.temps)[node.lanes[0].index as usize].def as usize];
                load.ops[0] = first.ops[0];
                load.location = first.location;
                crate::compat::cpp_try!(self.emit(load, Type::scalar(TypeKind::V128)))
            }
            NodeKind::Operation => {
                let a = crate::compat::cpp_try!(self.make(node.left));
                let b = if node.right >= 0 {
                    crate::compat::cpp_try!(self.make(node.right))
                } else {
                    Value::none()
                };
                crate::compat::cpp_try!(self.vector(node.op, a, b, node.immediate))
            }
        };
        self.nodes[index].made = out;
        Ok(out)
    }
    fn plan(
        &mut self,
        b: BlockId,
        stores: &[Stored],
        first: usize,
        last: &mut InstId,
    ) -> Result<i32, BadAlloc> {
        *last = stores[first].id;
        for lane in 1..self.lanes as usize {
            if self.position[stores[first + lane].id as usize] > self.position[*last as usize] {
                *last = stores[first + lane].id;
            }
        }
        if !crate::compat::cpp_try!(self.stores_move(stores, first, *last)) {
            return Ok(-1);
        }
        let mut lanes = [Value::none(); kMaxLanes];
        let mut useful = false;
        for lane in 0..self.lanes as usize {
            lanes[lane] = (&self.c.body.instructions)[stores[first + lane].id as usize].ops[0];
            useful = useful || self.same_block(b, lanes[lane]);
        }
        if !useful {
            return Ok(-1);
        }
        self.build(b, &lanes, stores, first, *last, 0)
    }
    fn pack(
        &mut self,
        b: BlockId,
        stores: &[Stored],
        first: usize,
        last: InstId,
        root: i32,
    ) -> Result<(), BadAlloc> {
        self.block = b;
        self.tail = previous_in_block(&self.c.body, b, last);
        let out = crate::compat::cpp_try!(self.make(root));
        let low = (&self.c.body.instructions)[stores[first].id as usize];
        let mut store = make_instruction(Opcode::Store, Type::scalar(TypeKind::V128));
        store.ops[0] = out;
        store.ops[1] = low.ops[1];
        store.location = low.location;
        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
        let body_ref = &mut *self.c.body;
        for lane in 0..self.lanes as usize {
            let id = stores[first + lane].id;
            {
                let prev = previous_in_block(&*body_ref, b, id);
                unlink_after(&mut *body_ref, b, prev, id);
            }
            self.c.block_of[id as usize] = kNoId;
        }
        Ok(())
    }
    fn group(
        &mut self,
        b: BlockId,
        stores: &[Stored],
        runs: &[usize],
        run: usize,
    ) -> Result<bool, BadAlloc> {
        let first = runs[run];
        self.nodes.clear();
        self.shared = 0;
        let mut last = kNoId;
        let root = crate::compat::cpp_try!(self.plan(b, stores, first, &mut last));
        if root < 0 {
            return Ok(false);
        }
        let mut built = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut built, &self.nodes));
        if crate::compat::cpp_try!(self.net_gain(b, &[root])) > 0
            && self.nodes[root as usize].kind >= NodeKind::Loaded
        {
            crate::compat::cpp_try!(self.pack(b, stores, first, last, root));
            return Ok(true);
        }
        for &second in runs {
            let r#type = (&self.c.body.instructions)[stores[second].id as usize].r#type;
            let mut after = r#type == self.lane_type;
            let mut lane = 0;
            while lane < self.lanes as usize && after {
                after =
                    self.position[stores[second + lane].id as usize] > self.position[last as usize];
                lane += 1;
            }
            if !after {
                continue;
            }
            crate::compat::cpp_try!(vector::assign_copy(&mut self.nodes, &built));
            self.shared = built.len();
            let mut later = kNoId;
            let next = crate::compat::cpp_try!(self.plan(b, stores, second, &mut later));
            let mut reuses = false;
            let mut n = self.shared;
            while n < self.nodes.len() && next >= 0 {
                for child in [self.nodes[n].left, self.nodes[n].right] {
                    reuses = reuses
                        || (self.nodes[n].kind == NodeKind::Operation
                            && child >= 0
                            && (child as usize) < self.shared);
                }
                n += 1;
            }
            if next < 0 || !reuses {
                continue;
            }
            let roots = [root, next];
            if crate::compat::cpp_try!(self.net_gain(b, &roots)) <= 0
                || self.nodes[root as usize].kind < NodeKind::Loaded
                || self.nodes[next as usize].kind < NodeKind::Loaded
            {
                continue;
            }
            crate::compat::cpp_try!(self.pack(b, stores, first, last, root));
            crate::compat::cpp_try!(self.pack(b, stores, second, later, next));
            return Ok(true);
        }
        Ok(false)
    }
    fn same(&self, a: Value, b: Value) -> bool {
        let body_ref = self.body();
        if a == b {
            return true;
        }
        let mut x = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut y = x;
        literal_constant(body_ref, a, &mut x)
            && literal_constant(body_ref, b, &mut y)
            && same_constant(self.lane_type, &x, &y)
    }
    fn quiet(&self, inst: &Instruction) -> bool {
        self.pure(inst)
            || matches!(
                inst.op,
                Opcode::Load | Opcode::Phi | Opcode::Jump | Opcode::Branch
            )
    }
    fn reload(&mut self, b: BlockId, stores: &[Stored], runs: &[usize]) -> Result<bool, BadAlloc> {
        {
            let last = (&self.c.body.instructions)[(&self.c.body.blocks)[b as usize].last as usize];
            let first = (&self.c.body.blocks)[b as usize].first;
            if last.op != Opcode::Branch
                || (last.ops[1].index != b && last.ops[2].index != b)
                || (&self.c.body.instructions)[first as usize].op != Opcode::Phi
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.ensure_cfg_light());
            let mut pre = kNoId;
            for k in
                self.c.cfg.pred.offsets()[b as usize]..self.c.cfg.pred.offsets()[b as usize + 1]
            {
                let p = self.c.cfg.pred.targets()[k as usize];
                if p != b {
                    if pre != kNoId && pre != p {
                        return Ok(false);
                    }
                    pre = p;
                }
            }
            if pre == kNoId {
                return Ok(false);
            }
            let mut prev = kNoId;
            let mut i = first;
            while i != kNoId && (&self.c.body.instructions)[i as usize].op == Opcode::Phi {
                let result = (|| {
                    let phi = (&self.c.body.instructions)[i as usize];
                    if !phi.r#type.is_float() || phi.extra_count != 4 {
                        return Ok(false);
                    }
                    let before = phi_incoming(&self.c.body, &phi, pre);
                    let next = phi_incoming(&self.c.body, &phi, b);
                    let mut store = kNoId;
                    for &run in runs {
                        let lanes = if (&self.c.body.instructions)[stores[run].id as usize]
                            .r#type
                            .kind()
                            == TypeKind::F64
                        {
                            2
                        } else {
                            4
                        };
                        for lane in 0..lanes {
                            let s = (&self.c.body.instructions)[stores[run + lane].id as usize];
                            if s.ops[0] == next
                                && s.r#type == phi.r#type
                                && (store == kNoId
                                    || self.position[stores[run + lane].id as usize]
                                        > self.position[store as usize])
                            {
                                store = stores[run + lane].id;
                            }
                        }
                    }
                    if store == kNoId
                        || !before.is(ValueKind::Temp)
                        || before.index < self.c.body.parameter_count
                    {
                        return Ok(false);
                    }
                    let written = (&self.c.body.instructions)[store as usize];
                    let at = locate_steps(&self.c.body, written.ops[1]);
                    let typed = written.flags & IF_TYPED.0 != 0;
                    let mut ok = !self.same_block(b, written.ops[1]);
                    let mut j = written.next;
                    while j != kNoId && ok {
                        let inst = (&self.c.body.instructions)[j as usize];
                        ok = self.quiet(&inst)
                            || (inst.op == Opcode::Store && inst.flags & IF_VOLATILE.0 == 0 && {
                                let hoisted = self.apart(
                                    &inst,
                                    written.ops[1],
                                    &at,
                                    storage_bytes(written.r#type),
                                    written.r#type,
                                    typed,
                                );
                                crate::compat::cpp_try!(hoisted)
                            });
                        j = (&self.c.body.instructions)[j as usize].next;
                    }
                    let load = (&self.c.body.temps)[before.index as usize].def;
                    if !ok || load == kNoId {
                        return Ok(false);
                    }
                    let read = (&self.c.body.instructions)[load as usize];
                    let from = locate_steps(&self.c.body, read.ops[0]);
                    if read.op != Opcode::Load
                        || read.flags & IF_VOLATILE.0 != 0
                        || read.r#type != phi.r#type
                        || typed != (read.flags & IF_TYPED.0 != 0)
                        || !at.known
                        || !from.known
                        || from.root != at.root
                        || from.offset != at.offset
                    {
                        return Ok(false);
                    }
                    let mut p = pre;
                    let mut steps = 0;
                    while ok && p != self.c.block_of[load as usize] {
                        let mut j = (&self.c.body.blocks)[p as usize].first;
                        while j != kNoId && ok {
                            ok = self.quiet(&(&self.c.body.instructions)[j as usize]);
                            j = (&self.c.body.instructions)[j as usize].next;
                        }
                        ok = ok && steps < kMaxDepth && self.c.cfg.pred_count(p) == 1;
                        if ok {
                            p = self.c.cfg.pred.targets()
                                [self.c.cfg.pred.offsets()[p as usize] as usize];
                        }
                        steps += 1;
                    }
                    let mut j = read.next;
                    while j != kNoId && ok {
                        ok = self.quiet(&(&self.c.body.instructions)[j as usize]);
                        j = (&self.c.body.instructions)[j as usize].next;
                    }
                    if !ok {
                        return Ok(false);
                    }
                    let mut after = prev;
                    let mut j = i;
                    while j != kNoId && (&self.c.body.instructions)[j as usize].op == Opcode::Phi {
                        after = j;
                        j = (&self.c.body.instructions)[j as usize].next;
                    }
                    unlink_after(&mut self.c.body, b, prev, i);
                    if after == i {
                        after = prev;
                    }
                    let mut again = read;
                    again.next = kNoId;
                    again.ops[0] = written.ops[1];

                    let called = append_instruction(&mut self.c.body, again);
                    let id = crate::compat::cpp_try!(called);
                    let result =
                        crate::compat::cpp_try!(append_temp(&mut self.c.body, phi.r#type, id));
                    (&mut self.c.body.instructions)[id as usize].result = result;
                    insert_after(&mut self.c.body, b, after, id);
                    for n in 0..self.c.body.instructions.len() {
                        let body = &mut *self.c.body;
                        let called = for_each_operand_mut(
                            &mut body.operands,
                            &mut body.instructions[n],
                            |v| {
                                if *v == Value::temp(phi.result) {
                                    *v = Value::temp(result);
                                }
                                Ok(())
                            },
                        );
                        crate::compat::cpp_try!(called);
                    }
                    crate::compat::cpp_try!(map_instruction_blocks(
                        &self.c.body,
                        &mut self.c.block_of
                    ));
                    crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.uses));
                    Ok(true)
                })();
                if crate::compat::cpp_try!(result) {
                    return Ok(true);
                }
                prev = i;
                i = (&self.c.body.instructions)[i as usize].next;
            }
            Ok(false)
        }
    }
    fn link(&self, b: BlockId, v: Value, last: &Instruction) -> bool {
        // Temps appended after the original census have no counted uses.
        if !self.same_block(b, v) || self.uses.get(v.index as usize) != Some(&1) {
            return false;
        }
        let body = self.body();
        let inst = &body.instructions[body.temps[v.index as usize].def as usize];
        inst.op == Opcode::Binary && inst.sub == last.sub && inst.r#type == last.r#type
    }

    fn run_parts(
        &mut self,
        b: BlockId,
        id: InstId,
        carry: &mut Value,
        parts: &mut [Value; kMaxLanes],
    ) -> Result<bool, BadAlloc> {
        let body = &*self.c.body;
        let last = &body.instructions[id as usize];
        *carry = Value::temp(last.result);
        self.ops.clear();
        for lane in (0..4).rev() {
            if !self.same_block(b, *carry) {
                return Ok(false);
            }
            let def = body.temps[carry.index as usize].def;
            let add = &body.instructions[def as usize];
            if add.op != Opcode::Binary
                || add.sub != last.sub
                || add.r#type != last.r#type
                || (lane != 3 && self.uses.get(carry.index as usize) != Some(&1))
            {
                return Ok(false);
            }
            let mut side = 0;
            if lane == 0 && !self.same_block(b, add.ops[1])
                || self.same_block(b, add.ops[0])
                    && self.same_block(b, add.ops[1])
                    && self.position[body.temps[add.ops[1].index as usize].def as usize]
                        < self.position[body.temps[add.ops[0].index as usize].def as usize]
            {
                side = 1;
            }
            parts[lane] = add.ops[1 - side];
            *carry = add.ops[side];
            vector::insert_fill(&mut self.ops, 0, 1, def)?;
        }
        Ok(true)
    }

    fn tree_parts(
        &mut self,
        b: BlockId,
        id: InstId,
        carry: &mut Value,
        parts: &mut [Value; kMaxLanes],
    ) -> Result<bool, BadAlloc> {
        let body = &*self.c.body;
        let last = &body.instructions[id as usize];
        let side = usize::from(
            !self.same_block(b, last.ops[1])
                || (self.same_block(b, last.ops[0])
                    && self.position[body.temps[last.ops[1].index as usize].def as usize]
                        < self.position[body.temps[last.ops[0].index as usize].def as usize]),
        );
        *carry = last.ops[side];
        let top = last.ops[1 - side];
        if !self.link(b, top, last) {
            return Ok(false);
        }
        let tree = &body.instructions[body.temps[top.index as usize].def as usize];
        for shape in 0..5 {
            let mut inner = [Value::none(); 2];
            if shape == 0 {
                inner[0] = tree.ops[0];
                inner[1] = tree.ops[1];
            } else {
                inner[0] = tree.ops[(shape - 1) / 2];
                if self.link(b, inner[0], last) {
                    inner[1] = body.instructions[body.temps[inner[0].index as usize].def as usize]
                        .ops[(shape - 1) % 2];
                }
            }
            if !self.link(b, inner[0], last) || !self.link(b, inner[1], last) {
                continue;
            }
            let mut count = 0;
            let mut ok = true;
            let mut pending = [top, Value::none(), Value::none(), Value::none()];
            let mut depth = 1;
            while depth > 0 && ok {
                depth -= 1;
                let v = pending[depth];
                if v == top || v == inner[0] || v == inner[1] {
                    let inst = &body.instructions[body.temps[v.index as usize].def as usize];
                    pending[depth] = inst.ops[1];
                    depth += 1;
                    pending[depth] = inst.ops[0];
                    depth += 1;
                } else if count == 4 || !self.same_block(b, v) {
                    ok = false;
                } else {
                    parts[count] = v;
                    count += 1;
                }
            }
            let mut lane = 1;
            while ok && count == 4 && lane < 4 {
                let a = &body.instructions[body.temps[parts[0].index as usize].def as usize];
                let x = &body.instructions[body.temps[parts[lane].index as usize].def as usize];
                ok = x.op == a.op && x.sub == a.sub && x.r#type == a.r#type;
                lane += 1;
            }
            if !ok || count != 4 {
                continue;
            }
            for lane in 1..4 {
                let mut k = lane;
                while k > 0
                    && self.position[body.temps[parts[k].index as usize].def as usize]
                        < self.position[body.temps[parts[k - 1].index as usize].def as usize]
                {
                    parts.swap(k, k - 1);
                    k -= 1;
                }
            }
            vector::assign_copy(
                &mut self.ops,
                &[
                    body.temps[inner[1].index as usize].def,
                    body.temps[inner[0].index as usize].def,
                    body.temps[top.index as usize].def,
                    id,
                ],
            )?;
            return Ok(true);
        }
        Ok(false)
    }

    fn reduction(&mut self, b: BlockId) -> Result<bool, BadAlloc> {
        let stores = Vec::new();
        let mut id = self.c.body.blocks[b as usize].first;
        while id != kNoId {
            let body = &*self.c.body;
            let last = body.instructions[id as usize];
            let mut op = VectorOp::Paddd;
            if last.op != Opcode::Binary
                || !reduction_lanes(BinaryOp(last.sub), &mut op)
                || !matches!(last.r#type.kind(), TypeKind::I32 | TypeKind::U32)
            {
                id = body.instructions[id as usize].next;
                continue;
            }
            let mut carry = Value::none();
            let mut parts = [Value::none(); kMaxLanes];
            let run = self.run_parts(b, id, &mut carry, &mut parts)?;
            if !run && !self.tree_parts(b, id, &mut carry, &mut parts)? {
                id = self.c.body.instructions[id as usize].next;
                continue;
            }
            self.lanes = 4;
            self.lane_type = last.r#type;
            self.nodes.clear();
            self.shared = 0;
            let root = self.build(b, &parts, &stores, 0, id, 0)?;
            if root < 0 {
                id = self.c.body.instructions[id as usize].next;
                continue;
            }
            let gain = self.net_gain(b, &[root])?;
            if gain <= 0 || self.nodes[root as usize].kind < NodeKind::Loaded {
                id = self.c.body.instructions[id as usize].next;
                continue;
            }
            let phi = self.kept_sum(b, carry, id, if run { 4 } else { 1 })?;
            if gain <= if phi != kNoId { 0 } else { 5 } {
                id = self.c.body.instructions[id as usize].next;
                continue;
            }
            self.block = b;
            self.tail = previous_in_block(&self.c.body, b, id);
            let mut varying = root;
            let mut offset = Value::none();
            if phi != kNoId
                && op == VectorOp::Paddd
                && self.splat_offset(root, &mut varying, &mut offset)?
            {
                let mut add = make_instruction(Opcode::Binary, last.r#type);
                add.sub = last.sub;
                add.ops[0] = carry;
                add.ops[1] = offset;
                carry = self.emit(add, last.r#type)?;
            }
            let lanes = self.make(varying)?;
            if phi != kNoId {
                self.keep(b, phi, carry, id, lanes, op)?;
                return Ok(true);
            }
            let part = self.fold_lanes(lanes, op, last.r#type, None)?;
            let inst = &mut self.c.body.instructions[id as usize];
            inst.ops[0] = carry;
            inst.ops[1] = part;
            inst.flags &= !IF_NO_WRAP.0;
            return Ok(true);
        }
        Ok(false)
    }

    fn splat_offset(
        &mut self,
        root: i32,
        varying: &mut i32,
        offset: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let body_ref = &mut *self.c.body;
        let node = self.nodes[root as usize];
        if node.kind != NodeKind::Operation
            || node.op != VectorOp::Paddd
            || node.left < 0
            || node.right < 0
        {
            return Ok(false);
        }
        for side in [node.left, node.right] {
            let mut c = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: integer_literal(0),
            };
            let splat = self.nodes[side as usize];
            if splat.kind != NodeKind::Splat
                || !literal_constant(&*body_ref, splat.lanes[0], &mut c)
                || c.kind != ValueKind::Integer
            {
                continue;
            }
            let four = (c.bits.low as u32).wrapping_mul(4);
            *offset = integer_value(
                &mut *body_ref,
                normalize_integer(self.lane_type, integer_literal(i64::from(four))),
            )?;
            *varying = if side == node.left {
                node.right
            } else {
                node.left
            };
            return Ok(true);
        }
        Ok(false)
    }

    fn fold_lanes(
        &mut self,
        lanes: Value,
        op: VectorOp,
        r#type: Type,
        reads: Option<&mut [InstId; 2]>,
    ) -> Result<Value, BadAlloc> {
        let upper = self.vector(VectorOp::Pshufd, lanes, Value::none(), 0x4e)?;
        let half = self.vector(op, lanes, upper, -1)?;
        if let Some(reads) = reads {
            let temps = &self.c.body.temps;
            reads[0] = temps[upper.index as usize].def;
            reads[1] = temps[half.index as usize].def;
        }
        let odd = self.vector(VectorOp::Pshufd, half, Value::none(), 0xb1)?;
        let all = self.vector(op, half, odd, -1)?;
        let scalar = self.vector(VectorOp::Toi32, all, Value::none(), -1)?;
        let mut cast = make_instruction(Opcode::Copy, r#type);
        cast.ops[0] = scalar;
        self.emit(cast, r#type)
    }

    fn kept_sum(
        &mut self,
        b: BlockId,
        carry: Value,
        last: InstId,
        steps: u32,
    ) -> Result<InstId, BadAlloc> {
        {
            let body = &*self.c.body;
            let term = &body.instructions[body.blocks[b as usize].last as usize];
            if term.op != Opcode::Branch
                || (term.ops[1].index == b) == (term.ops[2].index == b)
                || self.c.ensure_cfg_light()?.flags[b as usize] & BF_EH != 0
            {
                return Ok(kNoId);
            }
            let body = &*self.c.body;
            let tail = &body.instructions[last as usize];
            let mut p = body.blocks[b as usize].first;
            while p != kNoId && body.instructions[p as usize].op == Opcode::Phi {
                let phi = &body.instructions[p as usize];
                let id = p;
                p = phi.next;
                if phi.r#type != tail.r#type
                    || phi.extra_count != 4
                    || self.uses.get(phi.result as usize) != Some(&1)
                {
                    continue;
                }
                let back = phi_incoming(body, phi, b);
                let mut at = Value::temp(phi.result);
                let mut after = if at == carry { 0 } else { -1 };
                let mut through = false;
                let mut links = 0;
                let mut i = phi.next;
                while i != kNoId && links < kSumLinks {
                    let inst = &body.instructions[i as usize];
                    let current = i;
                    i = inst.next;
                    if inst.op != Opcode::Binary
                        || inst.sub != tail.sub
                        || inst.r#type != tail.r#type
                        || (inst.ops[0] != at && inst.ops[1] != at)
                        || inst.ops[0] == inst.ops[1]
                        || self.uses.get(at.index as usize) != Some(&1)
                    {
                        continue;
                    }
                    at = Value::temp(inst.result);
                    links += 1;
                    after = if after >= 0 {
                        after + 1
                    } else if at == carry {
                        0
                    } else {
                        -1
                    };
                    through = through || (current == last && after == steps as i32);
                }
                if !through || at != back {
                    continue;
                }
                let mut reads = 0;
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    for_each_operand_const::<BadAlloc>(body, inst, |v| {
                        reads += u32::from(*v == back);
                        Ok(())
                    })?;
                    i = inst.next;
                }
                if reads == 1 {
                    return Ok(id);
                }
            }
            Ok(kNoId)
        }
    }

    fn split_exit(&mut self, from: BlockId, to: BlockId) -> Result<BlockId, BadAlloc> {
        {
            let exit = append_block(&mut self.c.body, BlockKind::LoopExit)?;
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(to);
            let term = (&self.c.body.blocks)[from as usize].last;
            jump.location = (&self.c.body.instructions)[term as usize].location;
            let id = append_instruction(&mut self.c.body, jump)?;
            insert_after(&mut self.c.body, exit, kNoId, id);
            vector::resize(&mut self.c.block_of, self.c.body.instructions.len(), kNoId)?;
            self.c.block_of[id as usize] = exit;
            let body = &mut *self.c.body;
            redirect_successors(body, term, to, exit);
            rename_phi_incoming(&mut self.c.body, to, from, exit);
            let layout = &mut self.c.body.layout;
            let at = layout
                .iter()
                .position(|&x| x == from)
                .map_or(layout.len(), |n| n + 1);
            vector::insert_fill(layout, at, 1, exit)?;
            self.c.invalidate_cfg();
            Ok(exit)
        }
    }

    fn keep(
        &mut self,
        b: BlockId,
        phi: InstId,
        carry: Value,
        last: InstId,
        lanes: Value,
        op: VectorOp,
    ) -> Result<(), BadAlloc> {
        {
            let sum = (&self.c.body.instructions)[phi as usize];
            let sub = (&self.c.body.instructions)[last as usize].sub;
            let result = (&self.c.body.instructions)[last as usize].result;
            let body_ref = &mut *self.c.body;
            for &link in &self.ops {
                let previous = previous_in_block(&*body_ref, b, link);
                unlink_after(&mut *body_ref, b, previous, link);
                self.c.block_of[link as usize] = kNoId;
            }
            replace_all_uses(&mut self.c.body, result, carry);
            self.block = b;
            if let Some(index) = self.kept.iter().position(|known| known.phi == sum.result) {
                self.feed(index, b, lanes, op)?;
                count_uses(&self.c.body, &mut self.uses)?;
                return Ok(());
            }
            let operands = &self.c.body.operands;
            let entry = if operands[sum.extra_first as usize] == Value::block(b) {
                operands[sum.extra_first as usize + 2]
            } else {
                operands[sum.extra_first as usize]
            };
            let entry = entry.index;
            let at = self.tail;
            self.block = entry;
            self.tail = previous_in_block(
                &self.c.body,
                entry,
                (&self.c.body.blocks)[entry as usize].last,
            );
            let zero = self.vector(VectorOp::Pzero, Value::none(), Value::none(), -1)?;
            let identity = if op == VectorOp::Pand {
                self.vector(VectorOp::Pcmpeqd, zero, zero, -1)?
            } else {
                zero
            };
            self.block = b;
            self.tail = at;
            let next = self.carried_vector(b, entry, identity, lanes, op)?;
            let term =
                &(&self.c.body.instructions)[(&self.c.body.blocks)[b as usize].last as usize];
            let to = if term.ops[1].index == b {
                term.ops[2].index
            } else {
                term.ops[1].index
            };
            let first = (&self.c.body.blocks)[to as usize].first;
            let alone = self.c.ensure_cfg_light()?.pred_count(to) == 1
                && first != kNoId
                && (&self.c.body.instructions)[first as usize].op != Opcode::Phi;
            let exit = if alone { to } else { self.split_exit(b, to)? };
            self.block = exit;
            self.tail = kNoId;
            let mut known = Kept {
                phi: sum.result,
                entry,
                exit,
                identity,
                next: [next, Value::none(), Value::none(), Value::none()],
                count: 1,
                fed: 1,
                joined: next,
                fold: [kNoId; 2],
            };
            let scalar = self.fold_lanes(next, op, sum.r#type, Some(&mut known.fold))?;
            let back = phi_incoming(&self.c.body, &(&self.c.body.instructions)[phi as usize], b);
            let mut total = make_instruction(Opcode::Binary, sum.r#type);
            total.sub = sub;
            total.ops[0] = back;
            total.ops[1] = scalar;
            let whole = self.emit(total, sum.r#type)?;
            for at in 0..self.c.body.layout.len() {
                let x = self.c.body.layout[at];
                if x == b {
                    continue;
                }
                let mut i = (&self.c.body.blocks)[x as usize].first;
                while i != kNoId {
                    if i != self.tail {
                        let body = &mut *self.c.body;
                        for_each_operand_mut(
                            &mut body.operands,
                            &mut body.instructions[i as usize],
                            |v| {
                                if *v == back {
                                    *v = whole;
                                }
                                Ok(())
                            },
                        )?;
                    }
                    i = (&self.c.body.instructions)[i as usize].next;
                }
            }
            vector::push(&mut self.kept, known)?;
            count_uses(&self.c.body, &mut self.uses)
        }
    }

    fn feed(
        &mut self,
        index: usize,
        b: BlockId,
        lanes: Value,
        op: VectorOp,
    ) -> Result<(), BadAlloc> {
        let known = &mut self.kept[index];
        let turn = (known.fed % kKeptVectors as u32) as usize;
        known.fed = known.fed.wrapping_add(1);
        let known = *known;
        {
            if turn == known.count as usize {
                let next = self.carried_vector(b, known.entry, known.identity, lanes, op)?;
                self.kept[index].count += 1;
                self.kept[index].next[known.count as usize] = next;
                self.block = known.exit;
                self.tail = previous_in_block(&self.c.body, known.exit, known.fold[0]);
                let joined = self.vector(op, known.joined, next, -1)?;
                (&mut self.c.body.instructions)[known.fold[0] as usize].ops[0] = joined;
                (&mut self.c.body.instructions)[known.fold[1] as usize].ops[0] = joined;
                self.kept[index].joined = joined;
                return Ok(());
            }
            let carried = known.next[turn];
            let mut i = self.tail;
            let body_ref = &*self.c.body;
            while i != kNoId {
                if i == (&body_ref.temps)[carried.index as usize].def {
                    self.tail = i;
                }
                i = (&body_ref.instructions)[i as usize].next;
            }
            let next = self.vector(op, carried, lanes, -1)?;
            let made = (&self.c.body.temps)[next.index as usize].def;
            replace_all_uses(&mut self.c.body, carried.index, next);
            (&mut self.c.body.instructions)[made as usize].ops[0] = carried;
            if known.joined == carried {
                self.kept[index].joined = next;
            }
            self.kept[index].next[turn] = next;
            Ok(())
        }
    }

    fn carried_vector(
        &mut self,
        b: BlockId,
        entry: BlockId,
        identity: Value,
        lanes: Value,
        op: VectorOp,
    ) -> Result<Value, BadAlloc> {
        {
            let v128 = Type::scalar(TypeKind::V128);
            let acc = append_instruction(&mut self.c.body, make_instruction(Opcode::Phi, v128))?;
            let carried = append_temp(&mut self.c.body, v128, acc)?;
            (&mut self.c.body.instructions)[acc as usize].result = carried;
            insert_after(&mut self.c.body, b, kNoId, acc);
            vector::resize(&mut self.c.block_of, self.c.body.instructions.len(), kNoId)?;
            self.c.block_of[acc as usize] = b;
            self.block = b;
            let next = self.vector(op, Value::temp(carried), lanes, -1)?;
            let inputs = [Value::block(b), next, Value::block(entry), identity];
            let first = append_operands(&mut self.c.body, &inputs, 4)?;
            (&mut self.c.body.instructions)[acc as usize].extra_first = first;
            (&mut self.c.body.instructions)[acc as usize].extra_count = 4;
            Ok(next)
        }
    }

    fn find_runs(
        &self,
        stores: &[Stored],
        lanes: &mut Vec<Stored>,
        runs: &mut Vec<usize>,
    ) -> Result<(), BadAlloc> {
        let body = self.body();
        let mut address = Vec::new();
        for i in 0..stores.len() {
            if i == 0
                || stores[i].at.root != stores[i - 1].at.root
                || stores[i].at.offset != stores[i - 1].at.offset
            {
                vector::push(&mut address, i)?;
            }
        }
        vector::push(&mut address, stores.len())?;
        for a in 0..address.len() - 1 {
            for first in address[a]..address[a + 1] {
                let r#type = body.instructions[stores[first].id as usize].r#type;
                let count = if r#type.kind() == TypeKind::F64 { 2 } else { 4 };
                let step = if r#type.kind() == TypeKind::F64 {
                    8i64
                } else {
                    4
                };
                let mut run = a + count < address.len();
                let mut lane = 1;
                while lane < count && run {
                    let there = &stores[address[a + lane]];
                    run = there.at.root == stores[first].at.root
                        && there.at.offset
                            == stores[first].at.offset.wrapping_add(lane as i64 * step)
                        && (lane + 1 == count
                            || (address[a + lane + 1] - address[a + lane] == 1
                                && body.instructions[there.id as usize].r#type == r#type));
                    lane += 1;
                }
                let mut last = if run { address[a + count - 1] } else { 0 };
                while run && last < address[a + count] {
                    let end = last;
                    last += 1;
                    if body.instructions[stores[end].id as usize].r#type != r#type
                        || runs.len() >= kBlockStores
                    {
                        continue;
                    }
                    vector::push(runs, lanes.len())?;
                    vector::push(lanes, stores[first])?;
                    for lane in 1..count - 1 {
                        vector::push(lanes, stores[address[a + lane]])?;
                    }
                    vector::push(lanes, stores[end])?;
                }
            }
        }
        Ok(())
    }

    fn block(&mut self, b: BlockId) -> Result<bool, BadAlloc> {
        let mut stores = Vec::new();
        let mut position = 0u32;
        {
            let body = &*self.c.body;
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                self.position[i as usize] = position;
                position = position.wrapping_add(1);
                if inst.op == Opcode::Store
                    && inst.flags & IF_VOLATILE.0 == 0
                    && matches!(
                        inst.r#type.kind(),
                        TypeKind::F64 | TypeKind::F32 | TypeKind::I32 | TypeKind::U32
                    )
                    && stores.len() < kBlockStores
                {
                    let at = locate_steps(body, inst.ops[1]);
                    if at.known {
                        crate::compat::cpp_try!(vector::push(&mut stores, Stored { id: i, at },));
                    }
                }
                i = body.instructions[i as usize].next;
            }
        }
        if crate::compat::cpp_try!(self.reduction(b)) {
            return Ok(true);
        }
        if stores.len() < 2 {
            return Ok(false);
        }
        sort::sort(&mut stores, |a, b| {
            if a.at.root.kind != b.at.root.kind {
                return a.at.root.kind.0 < b.at.root.kind.0;
            }
            if a.at.root.index != b.at.root.index {
                return a.at.root.index < b.at.root.index;
            }
            if a.at.offset != b.at.offset {
                return a.at.offset < b.at.offset;
            }
            self.position[a.id as usize] < self.position[b.id as usize]
        });
        let mut lanes = Vec::new();
        let mut runs = Vec::new();
        self.find_runs(&stores, &mut lanes, &mut runs)?;
        if !runs.is_empty() && self.reload(b, &lanes, &runs)? {
            return Ok(true);
        }
        for r in 0..runs.len() {
            let r#type = (&self.c.body.instructions)[lanes[runs[r]].id as usize].r#type;
            self.lanes = if r#type.kind() == TypeKind::F64 { 2 } else { 4 };
            self.lane_type = r#type;
            if self.group(b, &lanes, &runs, r)? {
                return Ok(true);
            }
        }
        Ok(self.c.costs.pairs_float_stores && self.pair_floats(b, &stores)?)
    }
    fn pair_floats(&mut self, b: BlockId, stores: &[Stored]) -> Result<bool, BadAlloc> {
        let computed = |this: &Self, body: &FunctionBody, v: Value| {
            let index = v.index as usize;
            if !v.is(ValueKind::Temp) || index >= body.temps.len() || body.temps[index].def == kNoId
            {
                return false;
            }
            let op = body.instructions[body.temps[index].def as usize].op;
            matches!(op, Opcode::Binary | Opcode::Unary | Opcode::Convert)
                && index < this.uses.len()
                && this.uses[index] == 1
        };
        self.lanes = 2;
        self.lane_type = Type::scalar(TypeKind::F32);
        for i in 0..stores.len().saturating_sub(1) {
            let low = stores[i];
            let high = stores[i + 1];
            let first = (&self.c.body.instructions)[low.id as usize];
            let second = (&self.c.body.instructions)[high.id as usize];
            if first.r#type.kind() != TypeKind::F32
                || second.r#type.kind() != TypeKind::F32
                || !computed(self, &self.c.body, first.ops[0])
                || !computed(self, &self.c.body, second.ops[0])
                || high.at.root != low.at.root
                || high.at.offset != low.at.offset.wrapping_add(4)
                || (i > 0
                    && stores[i - 1].at.root == low.at.root
                    && stores[i - 1].at.offset == low.at.offset)
                || (i + 2 < stores.len()
                    && stores[i + 2].at.root == high.at.root
                    && stores[i + 2].at.offset == high.at.offset)
            {
                continue;
            }
            let last = if self.position[low.id as usize] < self.position[high.id as usize] {
                high.id
            } else {
                low.id
            };
            let mut pair = Vec::new();
            vector::assign_copy(&mut pair, &[low, high])?;
            if !self.stores_move(&pair, 0, last)? {
                continue;
            }
            let (value0, value1) = (first.ops[0], second.ops[0]);
            self.block = b;
            self.tail = previous_in_block(&self.c.body, b, last);
            let value0 = phi_input(&mut self.c.body, self.lane_type, value0)?;
            let lane0 = self.vector(VectorOp::Fromf32, value0, Value::none(), -1)?;
            let value1 = phi_input(&mut self.c.body, self.lane_type, value1)?;
            let lane1 = self.vector(VectorOp::Fromf32, value1, Value::none(), -1)?;
            let lanes = self.vector(VectorOp::Unpcklps, lane0, lane1, -1)?;
            let mut store = make_instruction(Opcode::Store, Type::scalar(TypeKind::F64));
            store.ops[0] = self.vector(VectorOp::Tof64, lanes, Value::none(), -1)?;
            store.ops[1] = (&self.c.body.instructions)[low.id as usize].ops[1];
            store.location = (&self.c.body.instructions)[low.id as usize].location;
            self.emit(store, Type::scalar(TypeKind::Void))?;
            for s in &pair {
                let previous = previous_in_block(&self.c.body, b, s.id);
                unlink_after(&mut self.c.body, b, previous, s.id);
                self.c.block_of[s.id as usize] = kNoId;
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            let (mut stores, mut adds, mut float_phis) = (0u32, 0u32, 0u32);
            for inst in &self.c.body.instructions {
                stores = stores.wrapping_add(
                    (inst.op == Opcode::Store
                        && (inst.r#type.is_float() || lane_bytes(inst.r#type) == 4))
                        as u32,
                );
                let mut op = VectorOp::Paddd;
                adds = adds.wrapping_add(
                    (inst.op == Opcode::Binary
                        && reduction_lanes(BinaryOp(inst.sub), &mut op)
                        && matches!(inst.r#type.kind(), TypeKind::I32 | TypeKind::U32))
                        as u32,
                );
                float_phis = float_phis.wrapping_add(u32::from(
                    inst.op == Opcode::Phi && inst.r#type.kind() == TypeKind::F64,
                ));
            }
            if stores < 2 && adds < 4 {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::assign(
                &mut self.position,
                self.c.body.instructions.len(),
                0,
            ));
            crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.uses));
            self.escaped = crate::compat::cpp_try!(escaped_slots(&self.c.body, false));
            crate::compat::cpp_try!(map_instruction_blocks(&self.c.body, &mut self.c.block_of));
            let mut changed = false;
            let mut i = 0;
            while i < self.c.body.layout.len() {
                let mut round = 0;
                while round < kBlockStores
                    && crate::compat::cpp_try!(self.block((&self.c.body.layout)[i]))
                {
                    crate::compat::cpp_try!(vector::resize(
                        &mut self.position,
                        self.c.body.instructions.len(),
                        0,
                    ));
                    changed = true;
                    round += 1;
                }
                i += 1;
            }
            if changed {
                self.c.invalidate_block_of();
                self.c.invalidate_uses();
            }
            Ok((float_phis >= kMinLoopF64Phis && pack_loop_lanes(self.c)?) || changed)
        }
    }
}
impl Drop for BlockLanes<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.ops));
        drop(std::mem::take(&mut self.kept));
        drop(std::mem::take(&mut self.nodes));
        drop(std::mem::take(&mut self.escaped));
        drop(std::mem::take(&mut self.uses));
        drop(std::mem::take(&mut self.position));
    }
}
pub static PACK_BLOCK_LANES: PassFunction = PassFunction {
    run: pack_block_lanes,
};
pub fn pack_block_lanes(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = BlockLanes::new(context);
    pass.run()
}
