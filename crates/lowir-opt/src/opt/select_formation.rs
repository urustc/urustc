use super::function_ir_cpp::integer_value;
use super::function_ir_h::*;
use super::integer_patterns_h::simplify_floor_correction;
use super::loops_cpp::{find_loops, in_loop};
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_builder_h::FunctionBuilder;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::HeldBody;
use super::passes_h::{FunctionContext, PassFunction, remove_dead_code};
use super::scalar_fold_h::*;
use crate::compat::indexed::{BoundCsr, DenseSlice, IndexSpace};
use crate::compat::{BadAlloc, sequence, vector};

const kArmCap: u32 = 2;
const kSelectCap: u32 = 2;
const kArmCopies: u32 = 2;
const kSkippedCap: u32 = 4;
const kCycleWalkCap: usize = 48;

/// Whether both arms give a join the same value. Two uses of one constant can
/// have separate places in the body's literals.
#[inline]
fn same_choice(body: &FunctionBody, ty: Type, a: Value, b: Value) -> bool {
    a == b || (a.is_literal() && b.is_literal() && same_literal(body, ty, a, b))
}

fn selectable(r#type: Type) -> bool {
    (r#type.is_integer() || r#type.is_pointer()) && r#type.kind() != TypeKind::I128
}
fn speculatable(body: &FunctionBody, inst: &Instruction, floats: bool) -> bool {
    if inst.result == kNoId {
        return false;
    }
    if floats
        && inst.op == Opcode::Binary
        && (inst.r#type.kind() == TypeKind::F32 || inst.r#type.kind() == TypeKind::F64)
    {
        let op = BinaryOp(inst.sub);
        return op == BinaryOp::Add || op == BinaryOp::Sub || op == BinaryOp::Mul;
    }
    if inst.op == Opcode::Unary
        && UnaryOp(inst.sub) == UnaryOp::Neg
        && (inst.r#type.kind() == TypeKind::F32 || inst.r#type.kind() == TypeKind::F64)
    {
        return true;
    }
    if !selectable(body.temps[inst.result as usize].r#type) {
        return false;
    }
    match inst.op {
        Opcode::Copy | Opcode::Index | Opcode::Addr => true,
        Opcode::Unary | Opcode::Compare | Opcode::Select => selectable(inst.r#type),
        Opcode::Binary => {
            let op = BinaryOp(inst.sub);
            selectable(inst.r#type)
                && op != BinaryOp::Div
                && op != BinaryOp::Mod
                && op != BinaryOp::UDiv
                && op != BinaryOp::UMod
        }
        Opcode::Convert => {
            let op = ConvertOp(inst.sub);
            (op == ConvertOp::SExt || op == ConvertOp::ZExt || op == ConvertOp::Trunc)
                && selectable(convert_source_type(inst))
        }
        _ => false,
    }
}
#[derive(Clone, Copy)]
struct BitChoice {
    source: Value,
    r#type: Type,
    bit: u32,
    when_set: bool,
}
#[derive(Clone, Copy)]
struct IndexedChoice {
    base: Value,
    bit: BitChoice,
    bias: i64,
    delta: u64,
    invert: bool,
}
impl Default for BitChoice {
    fn default() -> Self {
        Self {
            source: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
            bit: 0,
            when_set: false,
        }
    }
}
impl Default for IndexedChoice {
    fn default() -> Self {
        Self {
            base: Value::none(),
            bit: BitChoice::default(),
            bias: 0,
            delta: 0,
            invert: false,
        }
    }
}
const EMPTY_CONSTANT: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};
type Known = Vec<(TempId, Constant)>;
struct MinMax {
    max: bool,
    first: Value,
    second: Value,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReturnArm {
    Bare,
    Compute,
    Store,
}
struct SelectFormation<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    touched: Vec<u8>,
    // The source's uses_ pointer: set once entry_uses has filled the
    // context's use counts, which are then read in place.
    uses_ready: bool,
    loops: LoopForest,
    arm: bool,
    needs_cleanup: bool,
    loops_ready: bool,
    float_arms: bool,
}
impl HeldBody for SelectFormation<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.c.body
    }
    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.c.body
    }
}
impl<'a, 'ctx> SelectFormation<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        let arm = super::target_model_h::is_aarch64(context.program().target);
        Self {
            c: context,
            touched: Vec::new(),
            uses_ready: false,
            loops: LoopForest::default(),
            arm,
            needs_cleanup: false,
            loops_ready: false,
            float_arms: false,
        }
    }
    // If the outer test excludes the inner test and selects the same
    // literal as its false arm, the inner value already covers both paths.
    // For example, a == b and b < a both exclude a < b.
    #[inline(never)]
    fn excluded_test(&self, condition: Value, inner: Value, other: Value) -> bool {
        let Some(sel) = self.producer(inner) else {
            return false;
        };
        if sel.op != Opcode::Select || !same_literal(self.body(), sel.r#type, other, sel.ops[2]) {
            return false;
        }
        let (Some(outer), Some(test)) = (self.producer(condition), self.producer(sel.ops[0]))
        else {
            return false;
        };
        if outer.op != Opcode::Compare
            || test.op != Opcode::Compare
            || outer.r#type != test.r#type
            || !test.r#type.is_integer()
        {
            return false;
        }
        let pred = ComparePredicate(test.sub);
        if !matches!(
            pred,
            ComparePredicate::Lt
                | ComparePredicate::Gt
                | ComparePredicate::Ult
                | ComparePredicate::Ugt
        ) {
            return false;
        }
        let [x, y, _] = test.ops;
        let [a, b, _] = outer.ops;
        let opposite = if (x, y) == (a, b) {
            swapped(pred)
        } else if (x, y) == (b, a) {
            pred
        } else {
            return false;
        };
        let guard = ComparePredicate(outer.sub);
        guard == ComparePredicate::Eq || guard == opposite
    }
    fn emit_select(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        select: &Instruction,
    ) -> Result<Value, BadAlloc> {
        let [condition, yes, no] = select.ops;
        if select.r#type.kind() == TypeKind::I1
            && yes.is(ValueKind::Integer)
            && no.is(ValueKind::Temp)
            && self.excluded_test(condition, no, yes)
        {
            self.needs_cleanup = true;
            return Ok(no);
        }
        let body = self.body_mut();
        let id = append_instruction(&mut *body, *select)?;
        let result = append_temp(body, select.r#type, id)?;
        body.instructions[id as usize].result = result;
        if select.r#type.is_pointer()
            || matches!(select.r#type.kind(), TypeKind::I32 | TypeKind::I64)
        {
            self.needs_cleanup =
                simplify_floor_correction(self.c, block, at, id)? || self.needs_cleanup;
        }
        insert_after(self.body_mut(), block, *at, id);
        *at = id;
        Ok(Value::temp(result))
    }
    fn producer(&self, v: Value) -> Option<Instruction> {
        let body = self.body();
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
        {
            return None;
        }
        Some(body.instructions[body.temps[v.index as usize].def as usize])
    }
    fn pointer_source(&self, mut v: Value) -> Value {
        for _ in 0..4 {
            let Some(inst) = self.producer(v) else {
                break;
            };
            if inst.op != Opcode::Copy || !inst.r#type.is_pointer() {
                break;
            }
            v = inst.ops[0];
        }
        v
    }
    fn bit_choice(&self, cond: Value, choice: &mut BitChoice) -> bool {
        let body = self.body();
        let Some(mut test) = self.producer(cond) else {
            return false;
        };
        let compared = test.op == Opcode::Compare;
        let mut compared_value = 0u64;
        let mut predicate = ComparePredicate::Ne;
        if compared {
            predicate = ComparePredicate(test.sub);
            if predicate != ComparePredicate::Eq && predicate != ComparePredicate::Ne {
                return false;
            }
            let k = if test.ops[0].is(ValueKind::Integer) {
                0
            } else {
                1
            };
            if !test.ops[k].is(ValueKind::Integer) {
                return false;
            }
            compared_value = body.literals[test.ops[k].index as usize].low;
            let Some(next) = self.producer(test.ops[1 - k]) else {
                return false;
            };
            test = next;
        }
        if test.op != Opcode::Binary || BinaryOp(test.sub) != BinaryOp::And {
            return false;
        }
        let width = super::lowir_types_h::integer_bits(test.r#type.kind());
        if width == 0 || width > 64 {
            return false;
        }
        let k = if test.ops[0].is(ValueKind::Integer) {
            0
        } else {
            1
        };
        if !test.ops[k].is(ValueKind::Integer) {
            return false;
        }
        let all = if width == 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        let mask = body.literals[test.ops[k].index as usize].low & all;
        if mask == 0 || mask & (mask - 1) != 0 {
            return false;
        }
        compared_value &= all;
        if compared && compared_value != 0 && compared_value != mask {
            return false;
        }
        choice.source = test.ops[1 - k];
        choice.r#type = test.r#type;
        choice.bit = mask.trailing_zeros();
        choice.when_set = !compared
            || if predicate == ComparePredicate::Eq {
                compared_value == mask
            } else {
                compared_value == 0
            };
        let Some(shift) = self.producer(choice.source) else {
            return true;
        };
        if shift.op != Opcode::Binary
            || shift.r#type != choice.r#type
            || !shift.ops[1].is(ValueKind::Integer)
        {
            return true;
        }
        let op = BinaryOp(shift.sub);
        if op != BinaryOp::Shr && op != BinaryOp::UShr && op != BinaryOp::Shl {
            return true;
        }
        let count = body.literals[shift.ops[1].index as usize];
        if count.high != 0 || count.low >= width as u64 {
            return false;
        }
        if op == BinaryOp::Shl {
            if (choice.bit as u64) < count.low {
                return false;
            }
            choice.bit -= count.low as u32;
        } else {
            if choice.bit as u64 + count.low >= width as u64 {
                return false;
            }
            choice.bit += count.low as u32;
        }
        choice.source = shift.ops[0];
        true
    }
    fn match_indexed_choice(
        &self,
        cond: Value,
        a: Value,
        b: Value,
        choice: &mut IndexedChoice,
    ) -> bool {
        let a = self.pointer_source(a);
        let b = self.pointer_source(b);
        let (Some(left), Some(right)) = (self.producer(a), self.producer(b)) else {
            return false;
        };
        if left.op != Opcode::Index
            || right.op != Opcode::Index
            || left.r#type != right.r#type
            || left.ops[0] != right.ops[0]
            || !left.ops[1].is(ValueKind::Integer)
            || !right.ops[1].is(ValueKind::Integer)
        {
            return false;
        }
        let body = self.body();
        // Integer casts preserve source modulo arithmetic.
        let ta = body.literals[left.ops[1].index as usize].low as i64;
        let fb = body.literals[right.ops[1].index as usize].low as i64;
        let distance = if ta > fb {
            (ta as u64).wrapping_sub(fb as u64)
        } else {
            (fb as u64).wrapping_sub(ta as u64)
        };
        let element = storage_bytes(left.r#type);
        if distance == 0
            || element == 0
            || element > i32::MAX as u64
            || distance > i32::MAX as u64 / element
        {
            return false;
        }
        let delta = distance * element;
        if delta & (delta - 1) != 0 {
            return false;
        }
        let mut bit = BitChoice::default();
        if !self.bit_choice(cond, &mut bit) {
            return false;
        }
        let base = left.ops[0];
        let offset = if ta < fb { ta } else { fb };
        let bias = (offset as u64).wrapping_mul(element) as i64;
        if bias < i32::MIN as i64 || bias > i32::MAX as i64 {
            return false;
        }
        let invert = (ta > fb) != bit.when_set;
        *choice = IndexedChoice {
            base,
            bit,
            bias,
            delta,
            invert,
        };
        true
    }
    fn indexed_choice(
        &mut self,
        e: BlockId,
        at: &mut InstId,
        cond: Value,
        (a, b): (Value, Value),
        location: u32,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let mut choice = IndexedChoice::default();
        if !self.match_indexed_choice(cond, a, b, &mut choice) {
            return Ok(false);
        }
        *out = crate::compat::cpp_try!(self.emit_indexed(e, at, &choice, location, 0));
        Ok(true)
    }
    fn emit_indexed(
        &mut self,
        e: BlockId,
        at: &mut InstId,
        choice: &IndexedChoice,
        location: u32,
        access_bytes: u64,
    ) -> Result<Value, BadAlloc> {
        let base = choice.base;
        let bit = choice.bit;
        let mut bias = choice.bias;
        let mut delta = choice.delta;
        let invert = choice.invert;
        let mut output_bit = delta.trailing_zeros();
        let mut scale = if output_bit > bit.bit {
            3u32.min(output_bit - bit.bit)
        } else {
            0
        };
        while scale != 0 && bias % (1i64 << scale) != 0 {
            scale -= 1;
        }
        delta >>= scale;
        bias /= 1i64 << scale;
        output_bit -= scale;
        let elements = [TypeKind::I8, TypeKind::I16, TypeKind::I32, TypeKind::I64];
        let word = Type::scalar(TypeKind::I64);
        let body = &mut *self.c.body;
        let mut emit = |body: &mut FunctionBody,
                        mut inst: Instruction,
                        result: Type|
         -> Result<Value, BadAlloc> {
            inst.location = location;
            let id = crate::compat::cpp_try!(append_instruction(&mut *body, inst));
            let t = crate::compat::cpp_try!(append_temp(body, result, id));
            body.instructions[id as usize].result = t;
            insert_after(body, e, *at, id);
            *at = id;
            Ok(Value::temp(body.instructions[id as usize].result))
        };
        let mut source = bit.source;
        if bit.r#type != word {
            let mut extend = make_instruction(Opcode::Convert, word);
            extend.sub = if is_unsigned(bit.r#type.kind()) || bit.r#type.kind() == TypeKind::I1 {
                ConvertOp::ZExt.0
            } else {
                ConvertOp::SExt.0
            };
            set_convert_source_type(&mut extend, bit.r#type);
            extend.ops[0] = source;
            source = crate::compat::cpp_try!(emit(body, extend, word));
        }
        let mut binary = |body: &mut FunctionBody,
                          op: BinaryOp,
                          x: Value,
                          constant: i64|
         -> Result<Value, BadAlloc> {
            let mut inst = make_instruction(Opcode::Binary, word);
            inst.sub = op.0;
            inst.ops[0] = x;
            inst.ops[1] = crate::compat::cpp_try!(integer_value(
                body,
                Literal {
                    low: constant as u64,
                    high: if constant < 0 { u64::MAX } else { 0 }
                }
            ));
            emit(body, inst, word)
        };
        if self.arm
            && !invert
            && access_bytes != 0
            && choice.bias > 0
            && choice.delta <= 16
            && (choice.bias as u64).is_multiple_of(access_bytes)
            && (choice.bias as u64) / access_bytes < 4096
            && base.is(ValueKind::Temp)
        {
            if bit.bit != 0 {
                source = binary(body, BinaryOp::UShr, source, i64::from(bit.bit))?;
            }
            let boolean = Type::scalar(TypeKind::I1);
            let mut truncate = make_instruction(Opcode::Convert, boolean);
            truncate.sub = ConvertOp::Trunc.0;
            truncate.ops[0] = source;
            set_convert_source_type(&mut truncate, word);
            let mut widen = make_instruction(Opcode::Convert, word);
            widen.sub = ConvertOp::ZExt.0;
            widen.ops[0] = emit(body, truncate, boolean)?;
            set_convert_source_type(&mut widen, boolean);
            let mut index = make_instruction(Opcode::Index, Type::object(choice.delta, 0));
            index.ops[0] = base;
            index.ops[1] = emit(body, widen, word)?;
            let mut field = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
            let pointer = body.pointer_type();
            field.ops[0] = emit(body, index, pointer)?;
            field.ops[1] = integer_value(body, integer_literal(choice.bias))?;
            let pointer = body.pointer_type();
            return emit(body, field, pointer);
        }
        if bit.bit > output_bit {
            source = crate::compat::cpp_try!(binary(
                body,
                BinaryOp::UShr,
                source,
                (bit.bit - output_bit) as i64
            ));
        } else if bit.bit < output_bit {
            source = crate::compat::cpp_try!(binary(
                body,
                BinaryOp::Shl,
                source,
                (output_bit - bit.bit) as i64
            ));
        }
        source = crate::compat::cpp_try!(binary(body, BinaryOp::And, source, delta as i64));
        if invert {
            source = crate::compat::cpp_try!(binary(body, BinaryOp::Xor, source, delta as i64));
        }
        if bias != 0 {
            source = crate::compat::cpp_try!(binary(body, BinaryOp::Add, source, bias));
        }
        let mut index = make_instruction(Opcode::Index, Type::scalar(elements[scale as usize]));
        index.ops[0] = base;
        index.ops[1] = source;
        let pointer = body.pointer_type();
        emit(body, index, pointer)
    }
    fn float_test(&mut self, e: BlockId, cond: Value) -> Result<bool, BadAlloc> {
        let body = &*self.c.body;
        if !self.c.float_selects || !cond.is(ValueKind::Temp) || cond.index < body.parameter_count {
            return Ok(false);
        }
        let def = body.temps[cond.index as usize].def;
        if def == kNoId {
            return Ok(false);
        }
        let test = body.instructions[def as usize];
        if test.op != Opcode::Compare
            || (test.r#type.kind() != TypeKind::F32 && test.r#type.kind() != TypeKind::F64)
        {
            return Ok(false);
        }
        let p = ComparePredicate(test.sub);
        if p != ComparePredicate::Eq
            && p != ComparePredicate::Ne
            && p != ComparePredicate::Lt
            && p != ComparePredicate::Le
            && p != ComparePredicate::Gt
            && p != ComparePredicate::Ge
        {
            return Ok(false);
        }
        if !self.loops_ready {
            crate::compat::cpp_try!(find_loops(body, &self.c.cfg, &mut self.loops));
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&FORM_SELECTS), true));
            self.loops_ready = true;
        }
        Ok(!self.loops.partial
            && self.loops.innermost.dropped[e as usize] == 0
            && self.loops.innermost[e as usize] != kNoId)
    }
    // (The source inlines this test and load_arm at their two call sites.)
    #[inline(always)]
    fn arm<'b>(
        &self,
        blks: IndexSpace<'b>,
        pred: BoundCsr<'b, 'b, '_>,
        (flags, touched): (DenseSlice<'b, '_, u8>, DenseSlice<'b, '_, u8>),
        blocks: DenseSlice<'b, '_, Block>,
        a: BlockId,
        (from, to): (BlockId, &mut BlockId),
    ) -> bool {
        if a == from {
            return false;
        }
        let Some(a_idx) = blks.get(a) else {
            debug_assert!((a as usize) < blks.len(), "block outside the cfg");
            return false;
        };
        if touched[a_idx] != 0 || flags[a_idx] & (BF_HANDLER | BF_EH) != 0 {
            return false;
        }
        let &[only] = pred.row(a_idx) else {
            return false;
        };
        if only.raw() != from {
            return false;
        }
        let body = self.body();
        let block = blocks[a_idx];
        let insts = InstructionWindow::new(body);
        let Some(last_inst) = insts.link(block.last) else {
            return false;
        };
        if last_inst.op != Opcode::Jump {
            return false;
        }
        let mut count = 0u32;
        let mut copies = 0u32;
        let mut i = block.first;
        while i != block.last {
            let Some(inst) = insts.link(i) else {
                return false;
            };
            let over = if inst.op == Opcode::Copy {
                copies += 1;
                copies > kArmCopies
            } else {
                count += 1;
                count > kArmCap
            };
            if over || !speculatable(body, inst, self.float_arms) {
                return false;
            }
            i = inst.next;
        }
        *to = last_inst.ops[0].index;
        true
    }
    fn hoist(&mut self, a: BlockId, e: BlockId, mut after: InstId) -> InstId {
        let body = self.body_mut();
        let last = body.blocks[a as usize].last;
        while body.blocks[a as usize].first != last {
            let i = body.blocks[a as usize].first;
            unlink_after(body, a, kNoId, i);
            insert_after(body, e, after, i);
            body.instructions[i as usize].flags &= !(IF_NO_WRAP.0 | IF_EXACT.0 | IF_NONNULL.0);
            if body.instructions[i as usize].op == Opcode::Index {
                body.instructions[i as usize].set_index_bounds(IndexBounds::None);
            }
            after = i;
        }
        after
    }
    fn loads_through_merge(
        &self,
        cond: Value,
        join: BlockId,
        edges: (BlockId, BlockId),
    ) -> Result<bool, BadAlloc> {
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Step {
            temp: TempId,
            loaded: bool,
        }
        let body = self.body();
        let mut work: Vec<Step> = Vec::new();
        // The queue is passed to the walk step so that the loop reads it
        // between pushes.
        let follow = |work: &mut Vec<Step>, v: Value, loaded: bool| -> Result<(), BadAlloc> {
            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                return Ok(());
            }
            for s in &*work {
                if s.temp == v.index && s.loaded == loaded {
                    return Ok(());
                }
            }
            crate::compat::cpp_try!(vector::push(
                work,
                Step {
                    temp: v.index,
                    loaded,
                },
            ));
            Ok(())
        };
        crate::compat::cpp_try!(follow(&mut work, cond, false));
        let mut next = 0usize;
        while next < work.len() && next < kCycleWalkCap {
            let step = work[next];
            let inst = body.instructions[body.temps[step.temp as usize].def as usize];
            match inst.op {
                Opcode::Phi => {
                    let mut i = body.blocks[join as usize].first;
                    while step.loaded
                        && i != kNoId
                        && body.instructions[i as usize].op == Opcode::Phi
                    {
                        let phi = &body.instructions[i as usize];
                        if phi.result == step.temp {
                            // The select only feeds the next load if this value
                            // actually differs between the two incoming edges.
                            // Keep following its inputs for indirect dependencies.
                            if phi_incoming(body, phi, edges.0) != phi_incoming(body, phi, edges.1)
                            {
                                return Ok(true);
                            }
                            break;
                        }
                        i = body.instructions[i as usize].next;
                    }
                    let mut k = 1u32;
                    while k < inst.extra_count {
                        crate::compat::cpp_try!(follow(
                            &mut work,
                            body.operands[(inst.extra_first + k) as usize],
                            step.loaded,
                        ));
                        k = k.wrapping_add(2);
                    }
                }
                Opcode::Load => crate::compat::cpp_try!(follow(&mut work, inst.ops[0], true)),
                Opcode::Binary
                | Opcode::Compare
                | Opcode::Select
                | Opcode::Index
                | Opcode::Unary
                | Opcode::Convert
                | Opcode::Copy => {
                    for k in 0..3 {
                        crate::compat::cpp_try!(follow(&mut work, inst.ops[k], step.loaded));
                    }
                }
                _ => {}
            }
            next += 1;
        }
        Ok(false)
    }
    fn nonzero_literal(&self, v: Value) -> bool {
        if !v.is(ValueKind::Float) {
            return false;
        }
        let bits = self.body().literals[v.index as usize];
        bits.low != 0 && bits.low != (1u64 << 63) && bits.low != (1u64 << 31)
    }
    fn min_or_max(&self, cond: Value, a: Value, b: Value, out: &mut MinMax) -> bool {
        let body = self.body();
        // out is written only on success.
        if !cond.is(ValueKind::Temp) || cond.index < body.parameter_count {
            return false;
        }
        let test = body.instructions[body.temps[cond.index as usize].def as usize];
        if test.op != Opcode::Compare
            || !test.r#type.is_float()
            || test.r#type.kind() == TypeKind::F80
        {
            return false;
        }
        let p = ComparePredicate(test.sub);
        let strict = p == ComparePredicate::Lt || p == ComparePredicate::Gt;
        let less = p == ComparePredicate::Lt || p == ComparePredicate::Le;
        if !strict && !less && p != ComparePredicate::Ge {
            return false;
        }
        if !strict && !self.nonzero_literal(test.ops[0]) && !self.nonzero_literal(test.ops[1]) {
            return false;
        }
        let (mut x, mut y) = (test.ops[0], test.ops[1]);
        let zero = |v: Value| v.is(ValueKind::Float) && !self.nonzero_literal(v);
        let negated = |v: Value, of: Value| {
            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                return false;
            }
            let def = body.instructions[body.temps[v.index as usize].def as usize];
            def.op == Opcode::Unary
                && UnaryOp(def.sub) == UnaryOp::Neg
                && def.r#type == test.r#type
                && def.ops[0] == of
        };
        if strict && zero(y) && (negated(a, x) || negated(b, x)) {
            y = if negated(a, x) { a } else { b };
        } else if strict && zero(x) && (negated(a, y) || negated(b, y)) {
            x = if negated(a, y) { a } else { b };
        }
        let same = |p: Value, q: Value| {
            p == q
                || (p.is(ValueKind::Float)
                    && q.is(ValueKind::Float)
                    && p.float_kind == q.float_kind
                    && body.literals[p.index as usize].low == body.literals[q.index as usize].low
                    && body.literals[p.index as usize].high == body.literals[q.index as usize].high)
        };
        if same(a, x) && same(b, y) {
            *out = MinMax {
                max: !less,
                first: x,
                second: y,
            };
        } else if same(a, y) && same(b, x) {
            *out = MinMax {
                max: less,
                first: y,
                second: x,
            };
        } else {
            return false;
        }
        true
    }
    fn emit_min_max(
        &mut self,
        e: BlockId,
        at: &mut InstId,
        m: &MinMax,
        r#type: Type,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        let wide = r#type.kind() == TypeKind::F64;
        let v128 = Type::scalar(TypeKind::V128);
        let c = &mut *self.c;
        let body = &mut *c.body;
        // Each result and link is published in source order, including on
        // failure.
        let mut vector = |body: &mut FunctionBody,
                          op: VectorOp,
                          result: Type,
                          p: Value,
                          q: Value|
         -> Result<Value, BadAlloc> {
            let mut inst = make_instruction(Opcode::Vector, result);
            inst.sub = op.0;
            inst.ops[0] = p;
            inst.ops[1] = q;
            inst.location = location;
            let id = crate::compat::cpp_try!(append_instruction(&mut *body, inst));
            let temp = crate::compat::cpp_try!(append_temp(body, result, id));
            body.instructions[id as usize].result = temp;
            insert_after(body, e, *at, id);
            *at = id;
            Ok(Value::temp(body.instructions[id as usize].result))
        };
        let negates = |v: Value, of: Value| {
            let def = if v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                Some(body.instructions[body.temps[v.index as usize].def as usize])
            } else {
                None
            };
            def.is_some_and(|d| {
                d.op == Opcode::Unary && UnaryOp(d.sub) == UnaryOp::Neg && d.ops[0] == of
            })
        };
        if m.max && (negates(m.first, m.second) || negates(m.second, m.first)) {
            c.selects_fold = true;
        }
        let from = if wide {
            VectorOp::Fromf64
        } else {
            VectorOp::Fromf32
        };
        let first = crate::compat::cpp_try!(vector(body, from, v128, m.first, Value::none()));
        let second = crate::compat::cpp_try!(vector(body, from, v128, m.second, Value::none()));
        let op = if wide {
            if m.max {
                VectorOp::Maxpd
            } else {
                VectorOp::Minpd
            }
        } else if m.max {
            VectorOp::Maxps
        } else {
            VectorOp::Minps
        };
        let lanes = crate::compat::cpp_try!(vector(body, op, v128, first, second));
        vector(
            body,
            if wide {
                VectorOp::Tof64
            } else {
                VectorOp::Tof32
            },
            r#type,
            lanes,
            Value::none(),
        )
    }
    // A load-dependent choice normally benefits from speculation. In a
    // binary search the next index instead depends on a hard-to-predict
    // choice between base and base + half. Check both loop recurrences.
    #[inline(never)]
    fn halving_search(&self, join: BlockId, t: BlockId, f: BlockId) -> bool {
        let body = self.body();
        let phi = &body.instructions[body.blocks[join as usize].first as usize];
        if phi.extra_count != 4
            || !matches!(
                phi.r#type.kind(),
                TypeKind::I32 | TypeKind::U32 | TypeKind::I64
            )
        {
            return false;
        }
        let a = phi_incoming(body, phi, t);
        let b = phi_incoming(body, phi, f);
        for (base, mid) in [(a, b), (b, a)] {
            let Some(add) = self.producer(mid) else {
                continue;
            };
            if add.op != Opcode::Binary || BinaryOp(add.sub) != BinaryOp::Add {
                continue;
            }
            let half = if add.ops[0] == base {
                add.ops[1]
            } else if add.ops[1] == base {
                add.ops[0]
            } else {
                continue;
            };
            let Some(div) = self.producer(half) else {
                continue;
            };
            if div.op != Opcode::Binary {
                continue;
            }
            let amount = match BinaryOp(div.sub) {
                BinaryOp::UDiv => 2,
                BinaryOp::UShr => 1,
                _ => continue,
            };
            let mut by = EMPTY_CONSTANT;
            if !literal_constant(body, div.ops[1], &mut by) || !is_integer(div.r#type, &by, amount)
            {
                continue;
            }
            let size = div.ops[0];
            let back = |value| {
                self.producer(value)
                    .filter(|p| p.op == Opcode::Phi && p.extra_count == 4)
                    .map(|p| phi_incoming(body, &p, join))
            };
            if back(base) == Some(Value::temp(phi.result))
                && let Some(sub) = back(size).and_then(|v| self.producer(v))
                && sub.op == Opcode::Binary
                && BinaryOp(sub.sub) == BinaryOp::Sub
                && sub.ops[0] == size
                && sub.ops[1] == half
            {
                return true;
            }
        }
        false
    }
    fn threadable_phi_condition(&self, e: BlockId, mut cond: Value) -> bool {
        let body = self.body();
        let mut phi_count = 0u32;
        let mut pi = body.blocks[e as usize].first;
        while pi != kNoId && body.instructions[pi as usize].op == Opcode::Phi {
            phi_count += 1;
            pi = body.instructions[pi as usize].next;
        }
        if phi_count < 2 {
            return false;
        }
        for _ in 0..4 {
            let Some(def) = self.producer(cond) else {
                return false;
            };
            match def.op {
                Opcode::Copy | Opcode::Convert => {
                    cond = def.ops[0];
                }
                Opcode::Unary if UnaryOp(def.sub) == UnaryOp::Not => {
                    cond = def.ops[0];
                }
                Opcode::Compare => {
                    if def.ops[0].is(ValueKind::Temp) && def.ops[1].is(ValueKind::Integer) {
                        cond = def.ops[0];
                    } else if def.ops[1].is(ValueKind::Temp) && def.ops[0].is(ValueKind::Integer) {
                        cond = def.ops[1];
                    } else {
                        return false;
                    }
                }
                Opcode::Phi => {
                    let mut in_e = false;
                    let mut cur = body.blocks[e as usize].first;
                    while cur != kNoId && body.instructions[cur as usize].op == Opcode::Phi {
                        if body.instructions[cur as usize].result == cond.index {
                            in_e = true;
                            break;
                        }
                        cur = body.instructions[cur as usize].next;
                    }
                    if !in_e || def.extra_count < 4 {
                        return false;
                    }
                    let mut k = 1u32;
                    while k < def.extra_count {
                        if !body.operands[(def.extra_first + k) as usize].is(ValueKind::Integer) {
                            return false;
                        }
                        k += 2;
                    }
                    return true;
                }
                _ => return false,
            }
        }
        false
    }

    fn form(&mut self, e: BlockId, term: InstId, br: Instruction) -> Result<bool, BadAlloc> {
        // Instruction and Value snapshots are Copy; the body is borrowed again
        // after each call that edits it. Failed allocations publish only the
        // source mutations already performed.
        let body = self.body();
        let cond = br.ops[0];
        let t = br.ops[1].index;
        let f = br.ops[2].index;
        if !cond.is(ValueKind::Temp)
            || !selectable(body.temps[cond.index as usize].r#type)
            || t == f
            || self.threadable_phi_condition(e, cond)
        {
            return Ok(false);
        }
        let mut jt = kNoId;
        let mut jf = kNoId;
        let mut join = kNoId;
        self.float_arms = crate::compat::cpp_try!(self.float_test(e, cond));
        let (t_arm, f_arm) = IndexSpace::with(self.c.cfg.block_count as usize, |blks| {
            let pred = self.c.cfg.pred.bind(blks, blks);
            let flags = blks.slice(&self.c.cfg.flags);
            let touched = blks.slice(&self.touched);
            let blocks = blks.slice(&self.c.body.blocks);
            let t_arm = self.arm(blks, pred, (flags, touched), blocks, t, (e, &mut jt));
            let f_arm = self.arm(blks, pred, (flags, touched), blocks, f, (e, &mut jf));
            (t_arm, f_arm)
        });
        let floats = self.float_arms;
        self.float_arms = false;
        let body = self.body();
        let tested = if floats {
            body.instructions[body.temps[cond.index as usize].def as usize].r#type
        } else {
            Type::scalar(TypeKind::Void)
        };
        let mut from_t = kNoId;
        let mut from_f = kNoId;
        if t_arm && f_arm && jt == jf {
            join = jt;
            from_t = t;
            from_f = f;
        } else if t_arm && jt == f {
            join = f;
            from_t = t;
            from_f = e;
        } else if f_arm && jf == t {
            join = t;
            from_t = e;
            from_f = f;
        }
        if join == kNoId
            || join == e
            || self.touched[join as usize] != 0
            || self.c.cfg.flags[join as usize] & BF_HANDLER != 0
        {
            return Ok(false);
        }
        let mut selects = 0u32;
        let mut i = body.blocks[join as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let a = phi_incoming(body, &phi, from_t);
            let b = phi_incoming(body, &phi, from_f);
            if same_choice(body, phi.r#type, a, b) {
                i = body.instructions[i as usize].next;
                continue;
            }
            // C++ leaves this output uninitialized; only a successful query reads it.
            let mut unused = MinMax {
                max: false,
                first: Value::none(),
                second: Value::none(),
            };
            selects = selects.wrapping_add(1);
            if selects > kSelectCap
                || (!selectable(phi.r#type)
                    && !self.min_or_max(cond, a, b, &mut unused)
                    && !(floats && phi.r#type == tested))
                || a.is(ValueKind::Slot)
                || b.is(ValueKind::Slot)
                || a.is(ValueKind::None)
                || b.is(ValueKind::None)
            {
                return Ok(false);
            }
            i = body.instructions[i as usize].next;
        }
        if selects != 0
            && !super::target_model_h::is_wasm(self.c.program().target)
            && crate::compat::cpp_try!(self.loads_through_merge(cond, join, (from_t, from_f)))
            && (selects != 1 || !self.halving_search(join, from_t, from_f))
        {
            return Ok(false);
        }
        if selects == kSelectCap
            && from_t == t
            && from_f == f
            && body.blocks[t as usize].first != body.blocks[t as usize].last
            && body.blocks[f as usize].first != body.blocks[f as usize].last
        {
            let inexpensive = |arm| {
                let step = body.instructions[body.blocks[arm as usize].first as usize];
                step.next == body.blocks[arm as usize].last
                    && (step.op == Opcode::Index
                        || (step.op == Opcode::Binary
                            && matches!(BinaryOp(step.sub), BinaryOp::UShr | BinaryOp::Add)))
            };
            if !self.arm || !self.c.cfg.dominates(join, e) || !inexpensive(t) || !inexpensive(f) {
                return Ok(false);
            }
        }
        let mut at = previous_in_block(body, e, term);
        if from_t == t {
            at = self.hoist(t, e, at);
        }
        if from_f == f {
            at = self.hoist(f, e, at);
        }
        let mut i = self.body().blocks[join as usize].first;
        while i != kNoId && self.body().instructions[i as usize].op == Opcode::Phi {
            let body = self.body();
            let a = phi_incoming(body, &body.instructions[i as usize], from_t);
            let b = phi_incoming(body, &body.instructions[i as usize], from_f);
            let mut merged = a;
            let mut lanes = MinMax {
                max: false,
                first: Value::none(),
                second: Value::none(),
            };
            let phi_ty = body.instructions[i as usize].r#type;
            let term_loc = body.instructions[term as usize].location;
            let same = same_choice(body, phi_ty, a, b);
            if !same && !selectable(phi_ty) && self.min_or_max(cond, a, b, &mut lanes) {
                merged = crate::compat::cpp_try!(
                    self.emit_min_max(e, &mut at, &lanes, phi_ty, term_loc,)
                );
            } else if !same
                && (!phi_ty.is_pointer()
                    || !crate::compat::cpp_try!(self.indexed_choice(
                        e,
                        &mut at,
                        cond,
                        (a, b),
                        term_loc,
                        &mut merged
                    )))
            {
                let mut sel = make_instruction(Opcode::Select, phi_ty);
                sel.ops[0] = cond;
                sel.ops[1] = a;
                sel.ops[2] = b;
                sel.location = term_loc;
                merged = self.emit_select(e, &mut at, &sel)?;
            }
            let body = self.body_mut();
            let phi = body.instructions[i as usize];
            if from_t == e || from_f == e {
                let mut k = 0u32;
                while k < phi.extra_count {
                    if body.operands[(phi.extra_first + k) as usize].index == e {
                        body.operands[(phi.extra_first + k + 1) as usize] = merged;
                    }
                    k = k.wrapping_add(2);
                }
                i = body.instructions[i as usize].next;
                continue;
            }
            let mut pairs = crate::compat::cpp_try!(sequence::copy(
                &body.operands
                    [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
            ));
            crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(e)));
            crate::compat::cpp_try!(vector::push(&mut pairs, merged));
            let first = {
                let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                crate::compat::cpp_try!(hoisted)
            };
            body.instructions[i as usize].extra_first = first;
            body.instructions[i as usize].extra_count = pairs.len() as u32;
            i = body.instructions[i as usize].next;
        }
        let body = self.body_mut();
        let arms = [
            if from_t == t { t } else { kNoId },
            if from_f == f { f } else { kNoId },
        ];
        for a in arms {
            if a == kNoId {
                continue;
            }
            remove_phi_incoming(body, join, a);
            let last = body.blocks[a as usize].last;
            body.instructions[last as usize].op = Opcode::Unreachable;
            body.instructions[last as usize].ops[0] = Value::none();
        }
        // A loop may now enter with the one value that its phi repeats. Left
        // as a phi, that value looks variable to the loop passes.
        let mut identical = false;
        let mut i = body.blocks[join as usize].first;
        while !identical && i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = &body.instructions[i as usize];
            identical = phi.extra_count > 2 && fold_identical_phi(body, phi, &mut Value::none());
            i = phi.next;
        }
        self.c.selects_fold |= identical;
        let body = self.body_mut();
        let jump = &mut body.instructions[term as usize];
        jump.op = Opcode::Jump;
        jump.sub = 0;
        jump.flags = 0;
        jump.r#type = Type::scalar(TypeKind::Void);
        jump.ops[0] = Value::block(join);
        jump.ops[2] = Value::none();
        jump.ops[1] = Value::none();
        jump.extra_count = 0;
        self.touched[join as usize] = 1;
        self.touched[f as usize] = 1;
        self.touched[t as usize] = 1;
        self.touched[e as usize] = 1;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        Ok(true)
    }
    #[inline(always)]
    fn load_arm<'b>(
        &self,
        blks: IndexSpace<'b>,
        pred: BoundCsr<'b, 'b, '_>,
        (flags, touched): (DenseSlice<'b, '_, u8>, DenseSlice<'b, '_, u8>),
        blocks: DenseSlice<'b, '_, Block>,
        a: BlockId,
        from: BlockId,
    ) -> InstId {
        if a == from {
            return kNoId;
        }
        let Some(a_idx) = blks.get(a) else {
            debug_assert!((a as usize) < blks.len(), "block outside the cfg");
            return kNoId;
        };
        if touched[a_idx] != 0 || flags[a_idx] & (BF_HANDLER | BF_EH) != 0 {
            return kNoId;
        }
        let &[only] = pred.row(a_idx) else {
            return kNoId;
        };
        if only.raw() != from {
            return kNoId;
        }
        let body = self.body();
        let block = blocks[a_idx];
        let insts = InstructionWindow::new(body);
        let Some(last_inst) = insts.link(block.last) else {
            return kNoId;
        };
        if last_inst.op != Opcode::Jump {
            return kNoId;
        }
        let (mut count, mut copies) = (0u32, 0u32);
        let mut i = block.first;
        while i != block.last {
            // (Read in place, as the source's reference: nothing here
            // edits or appends instructions.)
            let Some(inst) = insts.link(i) else {
                return kNoId;
            };
            if inst.op == Opcode::Load
                && inst.next == block.last
                && inst.flags & IF_VOLATILE.0 == 0
                && inst.result != kNoId
                && selectable(inst.r#type)
                && inst.ops[0].is(ValueKind::Temp)
                && body.temps[inst.ops[0].index as usize].r#type.is_pointer()
            {
                return i;
            }
            let over = if inst.op == Opcode::Copy {
                copies += 1;
                copies > kArmCopies
            } else {
                count += 1;
                count > kArmCap
            };
            if over || !speculatable(body, inst, false) {
                return kNoId;
            }
            i = inst.next;
        }
        kNoId
    }
    fn form_load(&mut self, e: BlockId, term: InstId, br: Instruction) -> Result<bool, BadAlloc> {
        // All vector projections end before append or cache demands.
        let cond = br.ops[0];
        let location = br.location;
        let (t, f) = (br.ops[1].index, br.ops[2].index);
        if t == f {
            return Ok(false);
        }
        let (ti, fi) = IndexSpace::with(self.c.cfg.block_count as usize, |blks| {
            let pred = self.c.cfg.pred.bind(blks, blks);
            let flags = blks.slice(&self.c.cfg.flags);
            let touched = blks.slice(&self.touched);
            let blocks = blks.slice(&self.c.body.blocks);
            (
                self.load_arm(blks, pred, (flags, touched), blocks, t, e),
                self.load_arm(blks, pred, (flags, touched), blocks, f, e),
            )
        });
        if ti == kNoId || fi == kNoId {
            return Ok(false);
        }
        let body = self.body();
        let cfg = &self.c.cfg;
        let join = body.instructions[body.blocks[t as usize].last as usize].ops[0].index;
        if join != body.instructions[body.blocks[f as usize].last as usize].ops[0].index
            || join == e
            || self.touched[join as usize] != 0
            || cfg.flags[join as usize] & (BF_HANDLER | BF_EH) != 0
            || cfg.pred_count(join) != 2
            || cfg.dominates(join, e)
        {
            return Ok(false);
        }
        let phi = body.blocks[join as usize].first;
        let left = body.instructions[ti as usize];
        let right = body.instructions[fi as usize];
        if phi == kNoId
            || body.instructions[phi as usize].op != Opcode::Phi
            || (body.instructions[phi as usize].next != kNoId
                && body.instructions[body.instructions[phi as usize].next as usize].op
                    == Opcode::Phi)
            || left.r#type != right.r#type
            || body.instructions[phi as usize].r#type != left.r#type
            || phi_incoming(body, &body.instructions[phi as usize], t) != Value::temp(left.result)
            || phi_incoming(body, &body.instructions[phi as usize], f) != Value::temp(right.result)
        {
            return Ok(false);
        }
        let mut choice = IndexedChoice::default();
        if !self.match_indexed_choice(cond, left.ops[0], right.ops[0], &mut choice)
            || crate::compat::cpp_try!(self.loads_through_merge(cond, join, (t, f)))
        {
            return Ok(false);
        }
        if !self.uses_ready {
            crate::compat::cpp_try!(self.c.entry_uses(Some(&FORM_SELECTS), true));
            self.uses_ready = true;
        }
        let uses = &self.c.uses;
        if left.result as usize >= uses.len()
            || right.result as usize >= uses.len()
            || uses[left.result as usize] != 1
            || uses[right.result as usize] != 1
        {
            return Ok(false);
        }
        let mut at = previous_in_block(self.body(), e, term);
        let address =
            self.emit_indexed(e, &mut at, &choice, location, storage_bytes(left.r#type))?;
        let body = self.body_mut();
        let mut load = left;
        load.result = body.instructions[phi as usize].result;
        load.next = body.instructions[phi as usize].next;
        load.ops[0] = address;
        load.flags &= right.flags;
        body.instructions[phi as usize] = load;
        for arm in [t, f] {
            let last = body.blocks[arm as usize].last;
            body.instructions[last as usize].op = Opcode::Unreachable;
            body.instructions[last as usize].ops[0] = Value::none();
        }
        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        jump.ops[0] = Value::block(join);
        jump.location = location;
        body.instructions[term as usize] = jump;
        for b in [e, t, f, join] {
            self.touched[b as usize] = 1;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        Ok(true)
    }
    fn returning(&self, a: BlockId, from: BlockId) -> Option<ReturnArm> {
        let body = self.body();
        let cfg = &self.c.cfg;
        let last = body.blocks[a as usize].last;
        if a == from
            || self.touched[a as usize] != 0
            || last == kNoId
            || body.instructions[last as usize].op != Opcode::Return
            || cfg.flags[a as usize] & (BF_HANDLER | BF_EH) != 0
        {
            return None;
        }
        let ret = body.instructions[last as usize];
        if !selectable(ret.r#type)
            || ret.extra_count != 0
            || ret.ops[0].is(ValueKind::None)
            || ret.ops[0].is(ValueKind::Slot)
        {
            return None;
        }
        let first = body.blocks[a as usize].first;
        if first == last {
            return Some(ReturnArm::Bare);
        }
        if cfg.pred.row_slice(a) != [from] {
            return None;
        }
        let inst = &body.instructions[first as usize];
        if inst.op == Opcode::Store {
            return (inst.next == last
                && selectable(inst.r#type)
                && !inst.ops[0].is(ValueKind::Slot))
            .then_some(ReturnArm::Store);
        }
        let (mut count, mut copies) = (0u32, 0u32);
        let mut i = body.blocks[a as usize].first;
        while i != last {
            let inst = body.instructions[i as usize];
            let over = if inst.op == Opcode::Copy {
                copies += 1;
                copies > kArmCopies
            } else {
                count += 1;
                count > kArmCap
            };
            if over || !speculatable(body, &inst, false) {
                return None;
            }
            i = inst.next;
        }
        Some(ReturnArm::Compute)
    }
    fn truth_value(
        &mut self,
        e: BlockId,
        at: &mut InstId,
        (cond, r#type): (Value, Type),
        (a, b): (Value, Value),
        location: u32,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        // Publication order matches the source on allocation failure.
        let test = self.producer(cond);
        let body = self.body_mut();
        let (mut ca, mut cb) = (EMPTY_CONSTANT, EMPTY_CONSTANT);
        if test.is_none()
            || test.unwrap().op != Opcode::Compare
            || !r#type.is_integer()
            || !literal_constant(&*body, a, &mut ca)
            || !literal_constant(&*body, b, &mut cb)
        {
            return Ok(false);
        }
        let inverted = is_integer(r#type, &ca, 0) && is_integer(r#type, &cb, 1);
        if !inverted && !(is_integer(r#type, &ca, 1) && is_integer(r#type, &cb, 0)) {
            return Ok(false);
        }
        let truth = Type::scalar(TypeKind::I64);
        let mut emit = |body: &mut FunctionBody,
                        mut inst: Instruction,
                        result: Type|
         -> Result<Value, BadAlloc> {
            inst.location = location;
            let n = crate::compat::cpp_try!(append_instruction(&mut *body, inst));
            let t = crate::compat::cpp_try!(append_temp(body, result, n));
            body.instructions[n as usize].result = t;
            insert_after(body, e, *at, n);
            *at = n;
            Ok(Value::temp(body.instructions[n as usize].result))
        };
        *out = cond;
        if inverted {
            let mut opposite = make_instruction(Opcode::Compare, truth);
            opposite.sub = ComparePredicate::Eq.0;
            opposite.ops[0] = cond;
            opposite.ops[1] =
                crate::compat::cpp_try!(integer_value(body, Literal { low: 0, high: 0 }));
            *out = crate::compat::cpp_try!(emit(body, opposite, truth));
        }
        if r#type == truth {
            return Ok(true);
        }
        let mut narrow = make_instruction(
            if storage_bytes(r#type) == 8 {
                Opcode::Copy
            } else {
                Opcode::Convert
            },
            r#type,
        );
        if narrow.op == Opcode::Convert {
            narrow.sub = ConvertOp::Trunc.0;
            set_convert_source_type(&mut narrow, truth);
        }
        narrow.ops[0] = *out;
        *out = crate::compat::cpp_try!(emit(body, narrow, r#type));
        Ok(true)
    }
    fn return_choice(
        &mut self,
        e: BlockId,
        at: &mut InstId,
        br: &Instruction,
        ty: Type,
        a: Value,
        b: Value,
    ) -> Result<Value, BadAlloc> {
        let cond = br.ops[0];
        let mut merged = a;
        if !same_choice(self.body(), ty, a, b)
            && !crate::compat::cpp_try!(self.truth_value(
                e,
                at,
                (cond, ty),
                (a, b),
                br.location,
                &mut merged
            ))
        {
            let mut sel = make_instruction(Opcode::Select, ty);
            sel.ops = [cond, a, b];
            sel.location = br.location;
            merged = self.emit_select(e, at, &sel)?;
        }
        Ok(merged)
    }
    fn form_return(&mut self, e: BlockId, term: InstId, br: Instruction) -> Result<bool, BadAlloc> {
        // Trivial snapshots survive appends; every projection ends before a
        // mutation.
        let body = self.body();
        let cond = br.ops[0];
        let (t, f) = (br.ops[1].index, br.ops[2].index);
        if !cond.is(ValueKind::Temp)
            || !selectable(body.temps[cond.index as usize].r#type)
            || t == f
            || self.threadable_phi_condition(e, cond)
        {
            return Ok(false);
        }
        let Some(left) = self.returning(t, e) else {
            return Ok(false);
        };
        let Some(right) = self.returning(f, e) else {
            return Ok(false);
        };
        let (tc, fc) = (left != ReturnArm::Bare, right != ReturnArm::Bare);
        if (tc || fc) && br.sub != BranchPrediction::None.0 {
            return Ok(false);
        }
        let rt = body.instructions[body.blocks[t as usize].last as usize];
        let rf = body.instructions[body.blocks[f as usize].last as usize];
        if rt.r#type != rf.r#type {
            return Ok(false);
        }
        let mut at;
        let mut store = kNoId;
        if left == ReturnArm::Store || right == ReturnArm::Store {
            // Both arms must perform exactly the same memory access. Only
            // the stored value and return value may depend on the branch.
            if left != right || self.c.level < 2 {
                return Ok(false);
            }
            store = body.blocks[t as usize].first;
            let other = body.blocks[f as usize].first;
            let x = body.instructions[store as usize];
            let y = body.instructions[other as usize];
            if x.ops[1] != y.ops[1] || x.r#type != y.r#type || x.flags != y.flags {
                return Ok(false);
            }
            at = previous_in_block(body, e, term);
            let value = self.return_choice(e, &mut at, &br, x.r#type, x.ops[0], y.ops[0])?;
            let body = self.body_mut();
            unlink_after(body, t, kNoId, store);
            unlink_after(body, f, kNoId, other);
            body.instructions[store as usize].ops[0] = value;
            body.instructions[store as usize].location = br.location;
        } else {
            if tc && fc {
                return Ok(false);
            }
            at = previous_in_block(body, e, term);
            if tc {
                at = self.hoist(t, e, at);
            }
            if fc {
                at = self.hoist(f, e, at);
            }
        }
        let merged = self.return_choice(e, &mut at, &br, rt.r#type, rt.ops[0], rf.ops[0])?;
        if store != kNoId {
            insert_after(self.body_mut(), e, at, store);
        }
        let body = self.body_mut();
        for a in [if tc { t } else { kNoId }, if fc { f } else { kNoId }] {
            if a == kNoId {
                continue;
            }
            let last = body.blocks[a as usize].last;
            body.instructions[last as usize].op = Opcode::Unreachable;
            body.instructions[last as usize].r#type = Type::scalar(TypeKind::Void);
            body.instructions[last as usize].ops[0] = Value::none();
        }
        let mut ret = make_instruction(Opcode::Return, rt.r#type);
        ret.ops[0] = merged;
        ret.location = br.location;
        body.instructions[term as usize] = ret;
        for b in [e, t, f] {
            self.touched[b as usize] = 1;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        Ok(true)
    }
    fn known_value(&self, v: Value, known: &Known, out: &mut Constant) -> bool {
        if literal_constant(self.body(), v, out) {
            return true;
        }
        if !v.is(ValueKind::Temp) {
            return false;
        }
        for k in known {
            if k.0 == v.index {
                *out = k.1;
                return true;
            }
        }
        false
    }
    fn evaluate(
        &self,
        inst: &Instruction,
        known: &Known,
        out: &mut Constant,
    ) -> Result<bool, BadAlloc> {
        let (mut a, mut b) = (EMPTY_CONSTANT, EMPTY_CONSTANT);
        let ka = self.known_value(inst.ops[0], known, &mut a);
        let kb = self.known_value(inst.ops[1], known, &mut b);
        let zero =
            |c: &Constant| c.kind == ValueKind::Integer && c.bits.low == 0 && c.bits.high == 0;
        Ok(match inst.op {
            Opcode::Copy => ka && fold_copy(inst.r#type, &a, out),
            Opcode::Unary => ka && fold_unary(UnaryOp(inst.sub), inst.r#type, &a, out),
            Opcode::Binary => {
                let op = BinaryOp(inst.sub);
                if ka && kb {
                    return fold_binary(op, inst.r#type, &a, &b, out);
                }
                if (op != BinaryOp::And && op != BinaryOp::Mul)
                    || !inst.r#type.is_integer()
                    || !((ka && zero(&a)) || (kb && zero(&b)))
                {
                    return Ok(false);
                }
                *out = integer_constant(inst.r#type, Literal { low: 0, high: 0 });
                true
            }
            Opcode::Compare => {
                ka && kb
                    && !inst.r#type.is_float()
                    && crate::compat::cpp_try!(fold_compare(
                        ComparePredicate(inst.sub),
                        inst.r#type,
                        &a,
                        &b,
                        out
                    ))
            }
            Opcode::Convert => {
                ka && crate::compat::cpp_try!(fold_convert(
                    ConvertOp(inst.sub),
                    inst.r#type,
                    convert_source_type(inst),
                    &a,
                    out,
                ))
            }
            Opcode::Select => {
                ka && a.kind == ValueKind::Integer
                    && self.known_value(inst.ops[if zero(&a) { 2 } else { 1 }], known, out)
            }
            _ => false,
        })
    }
    fn form_skipped(
        &mut self,
        e: BlockId,
        term: InstId,
        br: Instruction,
    ) -> Result<bool, BadAlloc> {
        // Reads use snapshots; references into operands and instructions end
        // before growth or hoisting. Known owns trivial facts and unwinds
        // without rolling back published edits.
        let body = self.body();
        let cond = br.ops[0];
        if !cond.is(ValueKind::Temp) || br.ops[1].index == br.ops[2].index {
            return Ok(false);
        }
        let mut known = Known::new();
        let mut equal_side = 2;
        let test = self.producer(cond);
        let predicate = if let Some(t) = test.filter(|t| t.op == Opcode::Compare) {
            ComparePredicate(t.sub)
        } else {
            ComparePredicate::Lt
        };
        if predicate == ComparePredicate::Eq || predicate == ComparePredicate::Ne {
            let test = test.unwrap();
            let mut k = EMPTY_CONSTANT;
            let literal = if literal_constant(body, test.ops[1], &mut k) {
                1
            } else if literal_constant(body, test.ops[0], &mut k) {
                0
            } else {
                2
            };
            let mut bits = Literal { low: 0, high: 0 };
            if literal == 2
                || !test.ops[1 - literal].is(ValueKind::Temp)
                || !test.r#type.is_integer()
                || !integer_of(test.r#type, &k, &mut bits)
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::push(
                &mut known,
                (
                    test.ops[1 - literal].index,
                    integer_constant(test.r#type, bits)
                )
            ));
            crate::compat::cpp_try!(vector::push(
                &mut known,
                (
                    cond.index,
                    truth_constant(predicate == ComparePredicate::Eq)
                )
            ));
            equal_side = if predicate == ComparePredicate::Eq {
                1
            } else {
                2
            };
        } else if body.temps[cond.index as usize].r#type.is_integer()
            && selectable(body.temps[cond.index as usize].r#type)
        {
            crate::compat::cpp_try!(vector::push(
                &mut known,
                (
                    cond.index,
                    integer_constant(
                        body.temps[cond.index as usize].r#type,
                        Literal { low: 0, high: 0 }
                    )
                )
            ));
        } else {
            return Ok(false);
        }
        let join = br.ops[equal_side].index;
        let a = br.ops[3 - equal_side].index;
        if a == e
            || join == e
            || self.touched[a as usize] != 0
            || self.touched[join as usize] != 0
            || self.c.cfg.flags[a as usize] & (BF_HANDLER | BF_EH) != 0
            || self.c.cfg.flags[join as usize] & BF_HANDLER != 0
            || self.c.cfg.pred.row_slice(a) != [e]
        {
            return Ok(false);
        }
        let last = body.blocks[a as usize].last;
        if last == kNoId || body.blocks[a as usize].first == last {
            return Ok(false);
        }
        let end_a = body.instructions[last as usize];
        let returns = end_a.op == Opcode::Return;
        if !returns && (end_a.op != Opcode::Jump || end_a.ops[0].index != join) {
            return Ok(false);
        }
        let only = body.blocks[join as usize].last;
        if returns
            && (end_a.extra_count != 0
                || !selectable(end_a.r#type)
                || only == kNoId
                || body.blocks[join as usize].first != only
                || body.instructions[only as usize].op != Opcode::Return
                || body.instructions[only as usize].extra_count != 0
                || body.instructions[only as usize].r#type != end_a.r#type)
        {
            return Ok(false);
        }
        let mut count = 0;
        let mut i = body.blocks[a as usize].first;
        while i != last {
            let inst = body.instructions[i as usize];
            count += 1;
            if count > kSkippedCap || !speculatable(body, &inst, false) {
                return Ok(false);
            }
            let mut result = EMPTY_CONSTANT;
            if crate::compat::cpp_try!(self.evaluate(&inst, &known, &mut result)) {
                crate::compat::cpp_try!(vector::push(&mut known, (inst.result, result)));
            }
            i = inst.next;
        }
        if returns {
            let (mut constant, mut result) = (EMPTY_CONSTANT, EMPTY_CONSTANT);
            if !literal_constant(body, body.instructions[only as usize].ops[0], &mut constant)
                || !self.known_value(end_a.ops[0], &known, &mut result)
                || constant.kind != result.kind
                || !same_constant(end_a.r#type, &constant, &result)
            {
                return Ok(false);
            }
            let prev = previous_in_block(body, e, term);
            self.hoist(a, e, prev);
            let body = self.body_mut();
            let mut ret = make_instruction(Opcode::Return, end_a.r#type);
            ret.ops[0] = end_a.ops[0];
            ret.location = end_a.location;
            body.instructions[term as usize] = ret;
            let end = body.blocks[a as usize].last;
            body.instructions[end as usize].op = Opcode::Unreachable;
            body.instructions[end as usize].r#type = Type::scalar(TypeKind::Void);
            body.instructions[end as usize].ops[0] = Value::none();
            for b in [e, a, join] {
                self.touched[b as usize] = 1;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.branches_folded.pre_increment();
            }
            return Ok(true);
        }
        let mut i = body.blocks[join as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let direct = phi_incoming(body, &phi, e);
            let computed = phi_incoming(body, &phi, a);
            let (mut constant, mut result) = (EMPTY_CONSTANT, EMPTY_CONSTANT);
            if direct != computed
                && (!literal_constant(body, direct, &mut constant)
                    || !self.known_value(computed, &known, &mut result)
                    || !same_constant(phi.r#type, &constant, &result))
            {
                return Ok(false);
            }
            i = phi.next;
        }
        let prev = previous_in_block(body, e, term);
        self.hoist(a, e, prev);
        let body = self.body_mut();
        let mut i = body.blocks[join as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let computed = phi_incoming(body, &phi, a);
            let mut k = 0;
            while k < phi.extra_count {
                if body.operands[(phi.extra_first + k) as usize].index == e {
                    body.operands[(phi.extra_first + k + 1) as usize] = computed;
                }
                k += 2;
            }
            i = phi.next;
        }
        remove_phi_incoming(body, join, a);
        let end = body.blocks[a as usize].last;
        body.instructions[end as usize].op = Opcode::Unreachable;
        body.instructions[end as usize].ops[0] = Value::none();
        let jump = &mut body.instructions[term as usize];
        jump.op = Opcode::Jump;
        jump.sub = 0;
        jump.flags = 0;
        jump.r#type = Type::scalar(TypeKind::Void);
        jump.ops = [Value::block(join), Value::none(), Value::none()];
        jump.extra_count = 0;
        for b in [e, a, join] {
            self.touched[b as usize] = 1;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        Ok(true)
    }
    fn same_target(&self, a: BlockId, b: BlockId) -> bool {
        if a == b {
            return true;
        }
        let body = self.body();
        let la = body.blocks[a as usize].last;
        let lb = body.blocks[b as usize].last;
        if la == kNoId
            || lb == kNoId
            || body.blocks[a as usize].first != la
            || body.blocks[b as usize].first != lb
        {
            return false;
        }
        let ra = body.instructions[la as usize];
        let rb = body.instructions[lb as usize];
        ra.op == Opcode::Return
            && rb.op == Opcode::Return
            && ra.r#type == rb.r#type
            && ra.extra_count == 0
            && rb.extra_count == 0
            && same_literal(body, ra.r#type, ra.ops[0], rb.ops[0])
    }
    fn range_switch(&mut self, block: BlockId, id: InstId) -> Result<bool, BadAlloc> {
        let body = self.body();
        // The builder writes the body through its own identity, so no borrow
        // of the body is held across a builder call: each access below takes
        // the body from the context's loan again. Builder destruction keeps
        // the source's lifetime order.
        let term = body.instructions[id as usize];
        if term.op != Opcode::Switch || term.extra_count < 4 {
            return Ok(false);
        }
        let mut ty = term.r#type;
        if ty.is_void() {
            let v = term.ops[0];
            if v.is(ValueKind::Temp) {
                ty = body.temps[v.index as usize].r#type;
            } else if v.is(ValueKind::Slot) {
                ty = body.slots[v.index as usize].r#type;
            } else {
                return Ok(false);
            }
        }
        if !ty.is_integer() || ty.kind() == TypeKind::I128 {
            return Ok(false);
        }
        let target = body.operands[(term.extra_first + 1) as usize].index;
        if self.same_target(target, term.ops[1].index) {
            return Ok(false);
        }
        let mut k = 1;
        while k < term.extra_count {
            if !self.same_target(body.operands[(term.extra_first + k) as usize].index, target) {
                return Ok(false);
            }
            k += 2;
        }
        let bits = (storage_bytes(ty) * 8) as u32;
        let mask = if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        };
        let mut values = Vec::new();
        crate::compat::cpp_try!(vector::reserve(
            &mut values,
            (term.extra_count / 2) as usize
        ));
        let mut k = 0;
        while k < term.extra_count {
            let mut constant = EMPTY_CONSTANT;
            if !literal_constant(
                body,
                body.operands[(term.extra_first + k) as usize],
                &mut constant,
            ) || constant.kind != ValueKind::Integer
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::push(&mut values, constant.bits.low & mask));
            k += 2;
        }
        crate::compat::sort::sort(&mut values, |a, b| a < b);
        values.dedup();
        if values.len() < 2 {
            return Ok(false);
        }
        let low = values[0];
        let width = values[values.len() - 1] - low;
        if width != values.len() as u64 - 1 {
            return Ok(false);
        }
        let symbol = self.c.symbol;
        let (program, body) = self.c.program_and_body_mut();
        let mut builder =
            crate::compat::cpp_try!(FunctionBuilder::on_program_and_body(program, body, symbol));
        let mut at = previous_in_block(builder.body_ref(), block, id);
        let mut emit = |body: &mut FunctionBody,
                        mut inst: Instruction,
                        result: Type|
         -> Result<Value, BadAlloc> {
            inst.location = term.location;
            let n = crate::compat::cpp_try!(append_instruction(&mut *body, inst));
            let t = crate::compat::cpp_try!(append_temp(body, result, n));
            body.instructions[n as usize].result = t;
            insert_after(body, block, at, n);
            at = n;
            Ok(Value::temp(t))
        };
        let mut selector = term.ops[0];
        let top = low != 0 && values[values.len() - 1] == mask;
        if low != 0 && !top {
            let mut sub = make_instruction(Opcode::Binary, ty);
            sub.sub = BinaryOp::Sub.0;
            sub.ops[0] = selector;
            sub.ops[1] = crate::compat::cpp_try!(builder.integer(low as i64));
            selector = crate::compat::cpp_try!(emit(builder.body_mut(), sub, ty));
        }
        let mut cmp = make_instruction(Opcode::Compare, ty);
        cmp.sub = if top {
            ComparePredicate::Uge.0
        } else if width < mask {
            ComparePredicate::Ult.0
        } else {
            ComparePredicate::Ule.0
        };
        cmp.ops[0] = selector;
        cmp.ops[1] = if top {
            crate::compat::cpp_try!(integer_value(
                builder.body_mut(),
                normalize_integer(ty, Literal { low, high: 0 })
            ))
        } else {
            crate::compat::cpp_try!(
                builder.integer(if width < mask { width + 1 } else { width } as i64)
            )
        };
        let condition =
            crate::compat::cpp_try!(emit(builder.body_mut(), cmp, Type::scalar(TypeKind::I64)));
        let mut branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        branch.location = term.location;
        branch.ops = [condition, Value::block(target), term.ops[1]];
        builder.body_mut().instructions[id as usize] = branch;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        Ok(true)
    }
    #[inline(always)]
    fn store_arm<'b>(
        &self,
        blks: IndexSpace<'b>,
        pred: BoundCsr<'b, 'b, '_>,
        (flags, touched): (DenseSlice<'b, '_, u8>, DenseSlice<'b, '_, u8>),
        blocks: DenseSlice<'b, '_, Block>,
        arm: BlockId,
        from: BlockId,
    ) -> InstId {
        if arm == from {
            return kNoId;
        }
        let Some(a_idx) = blks.get(arm) else {
            debug_assert!((arm as usize) < blks.len(), "block outside the cfg");
            return kNoId;
        };
        if touched[a_idx] != 0 || flags[a_idx] & (BF_HANDLER | BF_EH) != 0 {
            return kNoId;
        }
        let &[only] = pred.row(a_idx) else {
            return kNoId;
        };
        if only.raw() != from {
            return kNoId;
        }
        let body = self.body();
        let block = blocks[a_idx];
        let insts = InstructionWindow::new(body);
        let Some(last_inst) = insts.link(block.last) else {
            return kNoId;
        };
        if last_inst.op != Opcode::Jump {
            return kNoId;
        }
        let mut store = kNoId;
        let mut count = 0;
        let mut i = block.first;
        while i != block.last {
            // (Read in place, as the source's reference.)
            let Some(inst) = insts.link(i) else {
                return kNoId;
            };
            count += 1;
            if count > 2 * kArmCap {
                return kNoId;
            }
            for op in inst.ops {
                if op.is(ValueKind::Slot) && inst.op != Opcode::Addr {
                    return kNoId;
                }
            }
            if inst.op == Opcode::Store {
                if store != kNoId || inst.flags & IF_VOLATILE.0 != 0 || !selectable(inst.r#type) {
                    return kNoId;
                }
                store = i;
            } else if !speculatable(body, inst, false) {
                return kNoId;
            } else if inst.op == Opcode::Binary {
                let op = BinaryOp(inst.sub);
                if op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr {
                    return kNoId;
                }
            }
            i = inst.next;
        }
        store
    }
    fn same_expression(&self, a: Value, b: Value, depth: u32) -> bool {
        if a == b {
            return true;
        }
        let (mut x, mut y) = (EMPTY_CONSTANT, EMPTY_CONSTANT);
        let body = self.body();
        // The recursion is bounded at four.
        if literal_constant(body, a, &mut x) || literal_constant(body, b, &mut y) {
            return literal_constant(body, a, &mut x)
                && literal_constant(body, b, &mut y)
                && x.kind == y.kind
                && x.float_kind == y.float_kind
                && x.bits.low == y.bits.low
                && x.bits.high == y.bits.high;
        }
        if depth == 4 {
            return false;
        }
        let left = self.producer(a);
        let right = self.producer(b);
        if left.is_none() || right.is_none() {
            return false;
        }
        let left = left.unwrap();
        let right = right.unwrap();
        if !speculatable(body, &left, false)
            || !speculatable(body, &right, false)
            || left.op != right.op
            || left.sub != right.sub
            || left.r#type != right.r#type
            || left.immediate != right.immediate
            || left.extra_count != 0
            || right.extra_count != 0
        {
            return false;
        }
        for k in 0..3 {
            if !self.same_expression(left.ops[k], right.ops[k], depth + 1) {
                return false;
            }
        }
        true
    }
    fn unit_update(&self, ty: Type, a: Value, b: Value) -> bool {
        if !ty.is_integer() {
            return false;
        }
        for side in 0..2 {
            let step = self.producer(if side == 0 { a } else { b });
            let mut by = EMPTY_CONSTANT;
            if let Some(step) = step
                && step.op == Opcode::Binary
                && step.r#type == ty
                && (BinaryOp(step.sub) == BinaryOp::Add || BinaryOp(step.sub) == BinaryOp::Sub)
                && step.ops[0] == if side == 0 { b } else { a }
                && literal_constant(self.body(), step.ops[1], &mut by)
                && (is_integer(ty, &by, 1) || is_integer(ty, &by, -1))
            {
                return true;
            }
        }
        false
    }
    fn invariant_condition(&mut self, block: BlockId, condition: Value) -> Result<bool, BadAlloc> {
        if !self.loops_ready {
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.loops));
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&FORM_SELECTS), true));
            self.loops_ready = true;
        }
        let c = &*self.c;
        let body = &*c.body;
        if self.loops.partial || self.loops.innermost.dropped[block as usize] != 0 {
            return Ok(true);
        }
        let l = self.loops.innermost[block as usize];
        if l == kNoId {
            return Ok(false);
        }
        let outside = |value: Value| {
            if !value.is(ValueKind::Temp) || value.index < body.parameter_count {
                return true;
            }
            let def = body.temps[value.index as usize].def;
            def != kNoId
                && (def as usize) < c.block_of.len()
                && c.block_of[def as usize] != kNoId
                && !in_loop(&self.loops, l, c.block_of[def as usize])
        };
        if outside(condition) {
            return Ok(true);
        }
        Ok(self.producer(condition).is_some_and(|test| {
            test.op == Opcode::Compare && outside(test.ops[0]) && outside(test.ops[1])
        }))
    }
    fn form_store(
        &mut self,
        e: BlockId,
        term: InstId,
        branch: Instruction,
    ) -> Result<bool, BadAlloc> {
        // Instruction and phi snapshots retain no vector references; choose
        // publishes each append, temp and link in source order. Failure leaves
        // the same partial edits.
        if branch.sub != BranchPrediction::None.0 {
            return Ok(false);
        }
        let (t, f) = (branch.ops[1].index, branch.ops[2].index);
        if t == f || !branch.ops[0].is(ValueKind::Temp) {
            return Ok(false);
        }
        let (ti, fi) = IndexSpace::with(self.c.cfg.block_count as usize, |blks| {
            let pred = self.c.cfg.pred.bind(blks, blks);
            let flags = blks.slice(&self.c.cfg.flags);
            let touched = blks.slice(&self.touched);
            let blocks = blks.slice(&self.c.body.blocks);
            (
                self.store_arm(blks, pred, (flags, touched), blocks, t, e),
                self.store_arm(blks, pred, (flags, touched), blocks, f, e),
            )
        });
        if ti == kNoId || fi == kNoId {
            return Ok(false);
        }
        let body = self.body();
        let cfg = &self.c.cfg;
        let join = body.instructions[body.blocks[t as usize].last as usize].ops[0].index;
        if join != body.instructions[body.blocks[f as usize].last as usize].ops[0].index
            || join == e
            || self.touched[join as usize] != 0
            || cfg.flags[join as usize] & (BF_HANDLER | BF_EH) != 0
            || cfg.pred_count(join) != 2
            || cfg.dominates(join, e)
        {
            return Ok(false);
        }
        let left = body.instructions[ti as usize];
        let right = body.instructions[fi as usize];
        if left.r#type != right.r#type || !self.same_expression(left.ops[1], right.ops[1], 0) {
            return Ok(false);
        }
        let dependent =
            crate::compat::cpp_try!(self.loads_through_merge(branch.ops[0], join, (t, f)));
        let mut selects = 0;
        let mut phis = Vec::new();
        let mut i = body.blocks[join as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let a = phi_incoming(body, &phi, t);
            let b = phi_incoming(body, &phi, f);
            if !selectable(phi.r#type) || a.is(ValueKind::Slot) || b.is(ValueKind::Slot) {
                return Ok(false);
            }
            if !same_choice(body, phi.r#type, a, b) {
                selects += 1;
                if selects > kSelectCap || (dependent && !self.unit_update(phi.r#type, a, b)) {
                    return Ok(false);
                }
            }
            crate::compat::cpp_try!(vector::push(&mut phis, i));
            i = phi.next;
        }
        if crate::compat::cpp_try!(self.invariant_condition(e, branch.ops[0])) {
            return Ok(false);
        }
        let body = self.body_mut();
        let prev = previous_in_block(body, t, ti);
        unlink_after(body, t, prev, ti);
        let prev = previous_in_block(body, f, fi);
        unlink_after(body, f, prev, fi);
        let mut at = previous_in_block(body, e, term);
        at = self.hoist(t, e, at);
        at = self.hoist(f, e, at);
        // The pass is passed to choose so that the body can be read
        // between its calls.
        let mut choose =
            |this: &mut Self, ty: Type, a: Value, b: Value| -> Result<Value, BadAlloc> {
                if same_choice(this.body(), ty, a, b) {
                    return Ok(a);
                }
                let mut select = make_instruction(Opcode::Select, ty);
                select.ops = [branch.ops[0], a, b];
                select.location = branch.location;
                this.emit_select(e, &mut at, &select)
            };
        let stored = crate::compat::cpp_try!(choose(self, left.r#type, left.ops[0], right.ops[0]));
        for &id in &phis {
            let body = self.body();
            let phi = body.instructions[id as usize];
            let a = phi_incoming(body, &phi, t);
            let b = phi_incoming(body, &phi, f);
            let value = crate::compat::cpp_try!(choose(self, phi.r#type, a, b));
            let mut copy = make_instruction(Opcode::Copy, phi.r#type);
            copy.result = phi.result;
            copy.ops[0] = value;
            copy.location = phi.location;
            copy.next = phi.next;
            self.body_mut().instructions[id as usize] = copy;
        }
        let body = self.body_mut();
        body.instructions[ti as usize].ops[0] = stored;
        body.instructions[ti as usize].flags &= right.flags;
        body.instructions[ti as usize].location = branch.location;
        insert_after(body, e, at, ti);
        for arm in [t, f] {
            let mut end = make_instruction(Opcode::Unreachable, Type::scalar(TypeKind::Void));
            end.location = branch.location;
            let last = body.blocks[arm as usize].last;
            body.instructions[last as usize] = end;
        }
        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        jump.ops[0] = Value::block(join);
        jump.location = branch.location;
        body.instructions[term as usize] = jump;
        for b in [e, t, f, join] {
            self.touched[b as usize] = 1;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        Ok(true)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        // Layout cannot grow in form; each id is read without retaining a
        // slice borrow across whole-body mutation.
        crate::compat::cpp_try!(self.c.ensure_cfg());
        crate::compat::cpp_try!(vector::assign(
            &mut self.touched,
            self.c.body.blocks.len(),
            0,
        ));
        let mut changed = false;
        let layout_len = self.body().layout.len();
        for bi in 0..layout_len {
            let body = self.body();
            let b = body.layout[bi];
            let term = body.blocks[b as usize].last;
            let Some(&last_inst) = InstructionWindow::new(body).link(term) else {
                continue;
            };
            let mut br = last_inst;
            if br.op == Opcode::Switch {
                if crate::compat::cpp_try!(self.range_switch(b, term)) {
                    changed = true;
                    br = self.body().instructions[term as usize];
                } else {
                    continue;
                }
            }
            if br.op != Opcode::Branch {
                continue;
            }
            let flags = self.c.cfg.flags[b as usize];
            if flags & (BF_REACHABLE | BF_EH) == BF_REACHABLE && self.touched[b as usize] == 0 {
                changed = crate::compat::cpp_try!(self.form_skipped(b, term, br))
                    || crate::compat::cpp_try!(self.form(b, term, br))
                    || crate::compat::cpp_try!(self.form_return(b, term, br))
                    || crate::compat::cpp_try!(self.form_load(b, term, br))
                    || (self.c.level >= 2 && crate::compat::cpp_try!(self.form_store(b, term, br)))
                    || changed;
            }
        }
        if changed {
            self.c.invalidate_cfg();
        }
        if self.needs_cleanup {
            remove_dead_code(self.c)?;
        }
        Ok(changed)
    }
}
pub static FORM_SELECTS: PassFunction = PassFunction { run: form_selects };
pub fn form_selects(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut formation = SelectFormation::new(context);
    formation.run()
}

impl Drop for SelectFormation<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.loops));
        drop(std::mem::take(&mut self.touched));
    }
}
