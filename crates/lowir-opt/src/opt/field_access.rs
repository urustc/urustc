use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use super::scalar_fold_h::normalize_integer;
use super::target_model_h::{is_aarch64, is_i386, is_wasm};
use crate::compat::{BadAlloc, ordered_map::OrderedMap, vector};

// The body's instructions read in place: indexing this view with a chain id
// ends the chain (kNoId lies outside it) and bounds the record with one test.
// A view must be renewed after any call that may append or relink
// instructions.
macro_rules! chain {
    ($body:expr) => {{
        let instructions = &$body.instructions;
        &instructions[..instructions.len().min(kNoId as usize)]
    }};
}
const kFieldDepth: u32 = 6;
const kFieldPhiInputs: u32 = 8;
struct FieldAccess<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    block_of: Vec<BlockId>,
    uses: Vec<u32>,
    fields: OrderedMap<u64, Value>,
}
impl<'a, 'ctx> FieldAccess<'a, 'ctx> {
    fn new(c: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(c),
            block_of: Vec::new(),
            uses: Vec::new(),
            fields: OrderedMap::new(),
        }
    }

    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        self.c.body_mut()
    }
    fn producer(&self, v: Value) -> Option<Instruction> {
        // A trivial snapshot retains no vector borrow.
        let body = self.body();
        if v.is(ValueKind::Temp)
            && v.index >= body.parameter_count
            && body.temps[v.index as usize].def != kNoId
        {
            Some(body.instructions[body.temps[v.index as usize].def as usize])
        } else {
            None
        }
    }
    fn word_bits(ty: Type) -> u32 {
        let bits = if ty.is_integer() {
            integer_bits(ty.kind())
        } else {
            0
        };
        if bits == 16 || bits == 32 || bits == 64 {
            bits
        } else {
            0
        }
    }
    fn ones(bits: u32) -> u64 {
        if bits >= 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        }
    }
    fn literal(&self, v: Value, bits: u32, out: &mut u64) -> bool {
        // The literal table is read only after the kind guard.
        let body = self.body();
        if !v.is(ValueKind::Integer) || body.literals[v.index as usize].high != 0 {
            return false;
        }
        *out = body.literals[v.index as usize].low & Self::ones(bits);
        true
    }
    fn binary(&self, v: Value, op: BinaryOp, ty: Type, k: &mut u64) -> Option<Instruction> {
        let d = self.producer(v)?;
        if d.op == Opcode::Binary
            && BinaryOp(d.sub) == op
            && d.r#type == ty
            && self.literal(d.ops[1], integer_bits(ty.kind()), k)
        {
            Some(d)
        } else {
            None
        }
    }
    fn right_shift(
        &self,
        v: Value,
        ty: Type,
        count: &mut u64,
        arithmetic: &mut bool,
    ) -> Option<Instruction> {
        let mut d = self.binary(v, BinaryOp::UShr, ty, count);
        *arithmetic = false;
        if d.is_none() {
            d = self.binary(v, BinaryOp::Shr, ty, count);
            *arithmetic = d.is_some() && !is_unsigned(ty.kind());
        }
        if d.is_some() && *count < u64::from(integer_bits(ty.kind())) {
            d
        } else {
            None
        }
    }
    fn word_load(&self, v: Value, bits: u32) -> Option<Instruction> {
        let d = self.producer(v)?;
        if d.op == Opcode::Load
            && d.flags & IF_VOLATILE.0 == 0
            && Self::word_bits(d.r#type) == bits
            && d.ops[0].is(ValueKind::Temp)
        {
            Some(d)
        } else {
            None
        }
    }
    fn emit(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        inst: &Instruction,
    ) -> Result<InstId, BadAlloc> {
        // Graph operations end each borrow before growth; IDs reload the
        // owner after every append and demand.
        let body = self.c.lent_body_mut();
        let id = append_instruction(&mut *body, *inst)?;
        let result = if inst.op == Opcode::Index {
            body.pointer_type()
        } else {
            inst.r#type
        };
        let temp = append_temp(body, result, id)?;
        body.instructions[id as usize].result = temp;
        insert_after(body, block, *prev, id);
        *prev = id;
        vector::resize(&mut self.block_of, body.instructions.len(), block)?;
        self.block_of[id as usize] = block;
        Ok(id)
    }
    fn displaced(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        address: Value,
        bytes: u64,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        if bytes == 0 {
            return Ok(address);
        }
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        index.ops[0] = address;
        // The literal append ends before instruction emission.
        index.ops[1] = integer_value(
            self.body_mut(),
            Literal {
                low: bytes,
                high: 0,
            },
        )?;
        index.location = location;
        let id = self.emit(block, prev, &index)?;
        Ok(Value::temp(self.body().instructions[id as usize].result))
    }
    fn field_type(bits: u32) -> Type {
        Type::scalar(if bits == 8 {
            TypeKind::U8
        } else if bits == 16 {
            TypeKind::U16
        } else {
            TypeKind::U32
        })
    }
    fn readers(&mut self, v: Value) -> Result<u32, BadAlloc> {
        if self.uses.is_empty() {
            // Disjoint scratch; count_uses retains no borrow.
            count_uses(self.c.lent_body(), &mut self.uses)?;
        }
        Ok(if (v.index as usize) < self.uses.len() {
            self.uses[v.index as usize]
        } else {
            1
        })
    }
    fn possible_ones(&self, v: Value, ty: Type, depth: u32) -> u64 {
        let bits = integer_bits(ty.kind());
        let all = Self::ones(bits);
        let mut k = 0;
        if self.literal(v, bits, &mut k) {
            return k;
        }
        let Some(d) = self.producer(v) else {
            return all;
        };
        if depth == 0 {
            return all;
        }
        if d.op == Opcode::Compare {
            return 1;
        }
        let temps = &self.body().temps;
        if d.op == Opcode::Copy
            && d.ops[0].is(ValueKind::Temp)
            && temps[d.ops[0].index as usize].r#type.is_integer()
            && integer_bits(temps[d.ops[0].index as usize].r#type.kind()) == bits
        {
            return self.possible_ones(d.ops[0], temps[d.ops[0].index as usize].r#type, depth - 1);
        }
        if d.op == Opcode::Convert
            && ConvertOp(d.sub) == ConvertOp::ZExt
            && convert_source_type(&d).is_integer()
        {
            let from = convert_source_type(&d);
            return self.possible_ones(d.ops[0], from, depth - 1)
                & Self::ones(integer_bits(from.kind()));
        }
        if d.op != Opcode::Binary || d.r#type != ty {
            return all;
        }
        let op = BinaryOp(d.sub);
        if op == BinaryOp::Or || op == BinaryOp::Xor {
            return self.possible_ones(d.ops[0], ty, depth - 1)
                | self.possible_ones(d.ops[1], ty, depth - 1);
        }
        if op == BinaryOp::And {
            return self.possible_ones(d.ops[0], ty, depth - 1)
                & self.possible_ones(d.ops[1], ty, depth - 1);
        }
        if !self.literal(d.ops[1], bits, &mut k) || k >= u64::from(bits) {
            return all;
        }
        if op == BinaryOp::Shl {
            return (self.possible_ones(d.ops[0], ty, depth - 1) << k) & all;
        }
        if op == BinaryOp::UShr || (op == BinaryOp::Shr && is_unsigned(ty.kind())) {
            return self.possible_ones(d.ops[0], ty, depth - 1) >> k;
        }
        all
    }
    fn cut_of(
        &mut self,
        cut: &Instruction,
        bits: &mut u32,
        width: &mut u32,
        count: &mut u64,
        word: &mut Value,
    ) -> Result<bool, BadAlloc> {
        if cut.op != Opcode::Convert
            || ConvertOp(cut.sub) != ConvertOp::Trunc
            || cut.result == kNoId
            || !cut.r#type.is_integer()
        {
            return Ok(false);
        }
        let wide = convert_source_type(cut);
        *bits = Self::word_bits(wide);
        *width = integer_bits(cut.r#type.kind());
        if *bits == 0 || *width >= *bits || (*width != 8 && *width != 16 && *width != 32) {
            return Ok(false);
        }
        *word = cut.ops[0];
        *count = 0;
        let mut arithmetic = false;
        if let Some(shift) = self.right_shift(*word, wide, count, &mut arithmetic) {
            if !(*count).is_multiple_of(8)
                || *count + u64::from(*width) > u64::from(*bits)
                || self.readers(*word)? != 1
            {
                return Ok(false);
            }
            *word = shift.ops[0];
        }
        Ok(word.is(ValueKind::Temp))
    }
    fn field_of_phi(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        // Trivial instruction/value snapshots cross growth, with no live
        // element references or iterators.
        let cut = self.body().instructions[id as usize];
        let (mut bits, mut width, mut count, mut word) = (0, 0, 0, Value::none());
        if !self.cut_of(&cut, &mut bits, &mut width, &mut count, &mut word)? {
            return Ok(false);
        }
        let Some(phi) = self.producer(word) else {
            return Ok(false);
        };
        if phi.op != Opcode::Phi || self.readers(word)? != 1 {
            return Ok(false);
        }
        // A chain of joins can carry a whole word to a single field
        // access. Validate the whole tree before rewriting any of it,
        // charging every incoming edge against the same input limit.
        let mut inputs = kFieldPhiInputs;
        if !self.projectable_phi(&phi, convert_source_type(&cut), bits, &mut inputs)? {
            return Ok(false);
        }
        let made = self.project_phi(word, &cut, bits, width, count)?;
        let mut copy = make_instruction(Opcode::Copy, cut.r#type);
        copy.result = cut.result;
        copy.ops[0] = Value::temp(self.body().instructions[made as usize].result);
        copy.location = cut.location;
        copy.next = self.body().instructions[id as usize].next;
        self.body_mut().instructions[id as usize] = copy;
        Ok(true)
    }
    fn projectable_phi(
        &mut self,
        phi: &Instruction,
        wide: Type,
        bits: u32,
        inputs: &mut u32,
    ) -> Result<bool, BadAlloc> {
        let edges = phi.extra_count / 2;
        if phi.r#type != wide || edges == 0 || edges > *inputs {
            return Ok(false);
        }
        *inputs -= edges;
        for k in (0..phi.extra_count.saturating_sub(1)).step_by(2) {
            let body = self.body();
            let end = body.instructions[body.blocks
                [body.operands[(phi.extra_first + k) as usize].index as usize]
                .last as usize]
                .op;
            let v = body.operands[(phi.extra_first + k + 1) as usize];
            let mut value = 0;
            if end != Opcode::Jump && end != Opcode::Branch && end != Opcode::Switch {
                return Ok(false);
            }
            if self.literal(v, bits, &mut value) {
                continue;
            }
            let d = self.producer(v);
            if d.is_none() || self.readers(v)? != 1 {
                return Ok(false);
            }
            let d = d.unwrap();
            if d.op == Opcode::Phi {
                if !self.projectable_phi(&d, wide, bits, inputs)? {
                    return Ok(false);
                }
                continue;
            }
            let joined = d.op == Opcode::Binary
                && d.r#type == wide
                && (BinaryOp(d.sub) == BinaryOp::Or || BinaryOp(d.sub) == BinaryOp::Shl);
            let extended = d.op == Opcode::Convert && ConvertOp(d.sub) == ConvertOp::ZExt;
            if !joined && !extended && self.word_load(v, bits).is_none() {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn project_phi(
        &mut self,
        word: Value,
        cut: &Instruction,
        bits: u32,
        width: u32,
        count: u64,
    ) -> Result<InstId, BadAlloc> {
        let wide = convert_source_type(cut);
        let phi_id = self.body().temps[word.index as usize].def;
        let phi = self.body().instructions[phi_id as usize];
        let mut pairs = Vec::new();
        for k in (0..phi.extra_count.saturating_sub(1)).step_by(2) {
            let pred = self.body().operands[(phi.extra_first + k) as usize].index;
            let v = self.body().operands[(phi.extra_first + k + 1) as usize];
            let mut value = 0;
            vector::push(&mut pairs, Value::block(pred))?;
            if self.literal(v, bits, &mut value) {
                vector::push(
                    &mut pairs,
                    integer_value(
                        self.body_mut(),
                        normalize_integer(
                            cut.r#type,
                            Literal {
                                low: (value >> count) & Self::ones(width),
                                high: 0,
                            },
                        ),
                    )?,
                )?;
                continue;
            }
            if self.producer(v).is_some_and(|d| d.op == Opcode::Phi) {
                let narrow = self.project_phi(v, cut, bits, width, count)?;
                vector::push(
                    &mut pairs,
                    Value::temp(self.body().instructions[narrow as usize].result),
                )?;
                continue;
            }
            let body = self.body();
            let last = body.blocks[pred as usize].last;
            let (mut before, mut prev) = (kNoId, kNoId);
            let mut i = body.blocks[pred as usize].first;
            while i != last {
                before = prev;
                prev = i;
                i = body.instructions[i as usize].next;
            }
            if prev != kNoId
                && body.instructions[last as usize].op == Opcode::Branch
                && body.instructions[last as usize].ops[0].is(ValueKind::Temp)
                && body.instructions[prev as usize].result
                    == body.instructions[last as usize].ops[0].index
                && body.instructions[prev as usize].op != Opcode::Phi
            {
                prev = before;
            }
            let mut from = v;
            if count != 0 {
                let mut shift = make_instruction(Opcode::Binary, wide);
                shift.sub = BinaryOp::UShr.0;
                shift.ops[0] = from;
                shift.ops[1] = integer_value(
                    self.body_mut(),
                    Literal {
                        low: count,
                        high: 0,
                    },
                )?;
                shift.location = cut.location;
                let made = self.emit(pred, &mut prev, &shift)?;
                from = Value::temp(self.body().instructions[made as usize].result);
            }
            let mut field = make_instruction(Opcode::Convert, cut.r#type);
            field.sub = ConvertOp::Trunc.0;
            field.ops[0] = from;
            field.location = cut.location;
            set_convert_source_type(&mut field, wide);
            let made = self.emit(pred, &mut prev, &field)?;
            vector::push(
                &mut pairs,
                Value::temp(self.body().instructions[made as usize].result),
            )?;
        }
        let mut narrow = make_instruction(Opcode::Phi, cut.r#type);
        narrow.location = phi.location;
        narrow.extra_first = append_operands(self.body_mut(), &pairs, pairs.len() as u32)?;
        narrow.extra_count = pairs.len() as u32;
        let mut at = phi_id;
        self.emit(self.block_of[phi_id as usize], &mut at, &narrow)
    }
    // Masks and truncations can request the same field from one load.
    // Share that read before sinking, even if a later write keeps it
    // ahead of the branch. Different signedness needs a different type.
    fn read_field(
        &mut self,
        at: InstId,
        count: u64,
        ty: Type,
        shared: bool,
    ) -> Result<Value, BadAlloc> {
        let key = (u64::from(at) << 16) | (count << 8) | u64::from(ty.kind().0);
        if shared && let Some(v) = self.fields.find(&key) {
            return Ok(v);
        }
        let loaded = self.body().instructions[at as usize];
        let block = self.block_of[at as usize];
        let mut prev = at;
        let mut load = make_instruction(Opcode::Load, ty);
        load.ops[0] =
            self.displaced(block, &mut prev, loaded.ops[0], count / 8, loaded.location)?;
        load.location = loaded.location;
        let made = self.emit(block, &mut prev, &load)?;
        let narrow = Value::temp(self.body().instructions[made as usize].result);
        if shared {
            self.fields.insert(key, narrow, false)?;
        }
        Ok(narrow)
    }
    fn field_cut(&mut self, id: InstId, branches: bool) -> Result<bool, BadAlloc> {
        // loaded and cut are snapshots before any fallible append. The
        // replacement reloads the current link.
        let cut = self.body().instructions[id as usize];
        let (mut bits, mut width, mut count, mut word) = (0, 0, 0, Value::none());
        if !self.cut_of(&cut, &mut bits, &mut width, &mut count, &mut word)? {
            return Ok(false);
        }
        let Some(loaded) = self.word_load(word, bits) else {
            return Ok(false);
        };
        let address = loaded.ops[0];
        let at = self.body().temps[word.index as usize].def;
        let block = self.block_of[at as usize];
        let shared = self.readers(word)? != 1;
        if shared {
            // Different arms can read different fields of a returned word.
            // Expose those loads at the same point as the whole word. The
            // sinking pass checks clobbers before moving any of them.
            if !branches || bits != 64 || self.block_of[id as usize] == block {
                return Ok(false);
            }
            let body = self.body();
            let end = body.blocks[block as usize].last;
            if body.instructions[end as usize].op != Opcode::Branch {
                return Ok(false);
            }
            let addr = super::loops_cpp::locate(body, address);
            if !addr.known || !addr.root.is(ValueKind::Slot) {
                return Ok(false);
            }
        }
        let narrow = self.read_field(at, count, cut.r#type, shared)?;
        let mut copy = make_instruction(Opcode::Copy, cut.r#type);
        copy.result = cut.result;
        copy.ops[0] = narrow;
        copy.location = cut.location;
        copy.next = self.body().instructions[id as usize].next;
        self.body_mut().instructions[id as usize] = copy;
        Ok(true)
    }
    fn field_load(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        // Instruction snapshots across growth, and a separate ordered cache
        // owner; no cache reference survives mutation.
        let conj = self.body().instructions[id as usize];
        let bits = Self::word_bits(conj.r#type);
        let (mut mask, mut count) = (0, 0);
        if conj.op != Opcode::Binary
            || BinaryOp(conj.sub) != BinaryOp::And
            || bits == 0
            || !self.literal(conj.ops[1], bits, &mut mask)
            || (mask != 0xff && mask != 0xffff && mask != 0xffffffff)
        {
            return Ok(false);
        }
        let width = if mask == 0xff {
            8
        } else if mask == 0xffff {
            16
        } else {
            32
        };
        let mut word = conj.ops[0];
        let mut arithmetic = false;
        if let Some(shift) = self.right_shift(word, conj.r#type, &mut count, &mut arithmetic) {
            word = shift.ops[0];
        }
        let loaded = self.word_load(word, bits);
        if loaded.is_none()
            || count % 8 != 0
            || count + u64::from(width) > u64::from(bits)
            || width >= bits
            || (((count == 0 && self.c.context().level >= 2)
                || is_aarch64(self.c.context().program().target))
                && self.readers(word)? > 1)
        {
            return Ok(false);
        }
        let at = self.body().temps[word.index as usize].def;
        let narrow = self.read_field(at, count, Self::field_type(width), true)?;
        let out = &mut self.body_mut().instructions[id as usize];
        out.op = Opcode::Convert;
        out.sub = ConvertOp::ZExt.0;
        out.flags = 0;
        out.ops[0] = narrow;
        out.ops[1] = Value::none();
        set_convert_source_type(out, Self::field_type(width));
        Ok(true)
    }
    fn shifted_test(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        tested: &mut Value,
        location: u32,
    ) -> Result<bool, BadAlloc> {
        let conj = self.producer(*tested);
        if conj.is_none()
            || conj.unwrap().op != Opcode::Binary
            || BinaryOp(conj.unwrap().sub) != BinaryOp::And
        {
            return Ok(false);
        }
        let conj = conj.unwrap();
        let ty = conj.r#type;
        let bits = if ty.is_integer() {
            integer_bits(ty.kind())
        } else {
            0
        };
        let (mut mask, mut count, mut arithmetic) = (0, 0, false);
        if bits == 0 || bits > 64 || !self.literal(conj.ops[1], bits, &mut mask) {
            return Ok(false);
        }
        let shift = self.right_shift(conj.ops[0], ty, &mut count, &mut arithmetic);
        if shift.is_none()
            || count == 0
            || mask == 0
            || mask > (Self::ones(bits) >> count)
            || (mask << count) > 0x7fffffff
        {
            return Ok(false);
        }
        let mut moved = make_instruction(Opcode::Binary, ty);
        moved.sub = BinaryOp::And.0;
        moved.ops[0] = shift.unwrap().ops[0];
        // The literal append ends before emit.
        moved.ops[1] = integer_value(
            self.body_mut(),
            Literal {
                low: mask << count,
                high: 0,
            },
        )?;
        moved.location = location;
        let made = self.emit(block, prev, &moved)?;
        *tested = Value::temp(self.body().instructions[made as usize].result);
        Ok(true)
    }
    fn shifted_compare(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        // Copied producers and operation-scoped borrows prevent aliases
        // across emission and literal-table growth.
        let seen = self.body().instructions[id as usize];
        let conj = self.producer(seen.ops[0]);
        if conj.is_none() {
            return Ok(false);
        }
        let conj = conj.unwrap();
        if conj.op != Opcode::Binary
            || BinaryOp(conj.sub) != BinaryOp::And
            || conj.r#type != seen.r#type
            || conj.result as usize >= self.uses.len()
            || self.uses[conj.result as usize] != 1
        {
            return Ok(false);
        }
        let ty = conj.r#type;
        let bits = if ty.is_integer() {
            integer_bits(ty.kind())
        } else {
            0
        };
        let (mut mask, mut count, mut k, mut arithmetic) = (0, 0, 0, false);
        if bits == 0
            || bits > 64
            || !self.literal(conj.ops[1], bits, &mut mask)
            || !self.literal(seen.ops[1], bits, &mut k)
        {
            return Ok(false);
        }
        let shift = self.right_shift(conj.ops[0], ty, &mut count, &mut arithmetic);
        if shift.is_none() {
            return Ok(false);
        }
        let shift = shift.unwrap();
        if shift.result as usize >= self.uses.len()
            || self.uses[shift.result as usize] != 1
            || count == 0
            || mask == 0
            || mask > (Self::ones(bits) >> count)
            || (mask << count) > 0x7fffffff
            || (k & !mask) != 0
        {
            return Ok(false);
        }
        let mut moved = make_instruction(Opcode::Binary, ty);
        moved.sub = BinaryOp::And.0;
        moved.ops[0] = shift.ops[0];
        moved.ops[1] = integer_value(
            self.body_mut(),
            normalize_integer(
                ty,
                Literal {
                    low: mask << count,
                    high: 0,
                },
            ),
        )?;
        moved.location = seen.location;
        let made = self.emit(block, prev, &moved)?;
        let field = Value::temp(self.body().instructions[made as usize].result);
        self.body_mut().instructions[id as usize].ops[0] = field;
        let tested = integer_value(
            self.body_mut(),
            normalize_integer(
                ty,
                Literal {
                    low: k << count,
                    high: 0,
                },
            ),
        )?;
        self.body_mut().instructions[id as usize].ops[1] = tested;
        Ok(true)
    }
    fn whole_shift(&mut self, id: InstId) -> bool {
        // No growth; copy the source before the replacement, ending all
        // borrows before producer traversal.
        let conj = self.body().instructions[id as usize];
        if conj.op != Opcode::Binary
            || BinaryOp(conj.sub) != BinaryOp::And
            || !conj.r#type.is_integer()
        {
            return false;
        }
        let bits = integer_bits(conj.r#type.kind());
        let (mut mask, mut count, mut arithmetic) = (0, 0, false);
        if bits == 0 || bits > 64 || !self.literal(conj.ops[1], bits, &mut mask) {
            return false;
        }
        let shift = self.right_shift(conj.ops[0], conj.r#type, &mut count, &mut arithmetic);
        if shift.is_none() || count == 0 || mask != (Self::ones(bits) >> count) {
            return false;
        }
        let shift = shift.unwrap();
        let conj = &mut self.body_mut().instructions[id as usize];
        conj.sub = BinaryOp::UShr.0;
        conj.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
        conj.ops[1] = shift.ops[1];
        conj.ops[0] = shift.ops[0];
        true
    }
    fn field_store(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        // IDs and snapshots cross appends; no graph reference spans a demand.
        let store = self.body().instructions[id as usize];
        let bits = if store.op == Opcode::Store && store.flags & IF_VOLATILE.0 == 0 {
            Self::word_bits(store.r#type)
        } else {
            0
        };
        if bits == 0 || !store.ops[1].is(ValueKind::Temp) {
            return Ok(false);
        }
        let ty = store.r#type;
        let merged = self.producer(store.ops[0]);
        if merged.is_none() {
            return Ok(false);
        }
        let merged = merged.unwrap();
        if merged.op != Opcode::Binary || merged.r#type != ty {
            return Ok(false);
        }
        let mut inserted = Value::none();
        let mut kept = store.ops[0];
        if BinaryOp(merged.sub) == BinaryOp::Or {
            let mut k = 0;
            let side = if self
                .binary(merged.ops[0], BinaryOp::And, ty, &mut k)
                .is_some()
                && self
                    .word_load(self.producer(merged.ops[0]).unwrap().ops[0], bits)
                    .is_some()
            {
                0
            } else {
                1
            };
            kept = merged.ops[side];
            inserted = merged.ops[1 - side];
        }
        let mut keep = 0;
        let conj = self.binary(kept, BinaryOp::And, ty, &mut keep);
        let loaded = conj.and_then(|d| self.word_load(d.ops[0], bits));
        if loaded.is_none()
            || loaded.unwrap().ops[0] != store.ops[1]
            || self.block_of[self.body().temps[conj.unwrap().ops[0].index as usize].def as usize]
                != block
        {
            return Ok(false);
        }
        let conj = conj.unwrap();
        let written = !keep & Self::ones(bits);
        if written == 0 {
            return Ok(false);
        }
        let lo = written.trailing_zeros() / 8;
        let hi = (64 - written.leading_zeros()).div_ceil(8);
        let width = 8 * (hi - lo);
        if (width != 8 && width != 16 && width != 32)
            || width >= bits
            || written != (Self::ones(width) << (8 * lo))
            || (!inserted.is(ValueKind::None)
                && (self.possible_ones(inserted, ty, kFieldDepth) & !written) != 0)
        {
            return Ok(false);
        }
        let body = self.body();
        let mut i = body.instructions[body.temps[conj.ops[0].index as usize].def as usize].next;
        while i != kNoId && i != id {
            if may_write_memory(self.c.context().program(), &body.instructions[i as usize]) {
                return Ok(false);
            }
            i = body.instructions[i as usize].next;
        }
        if i != id {
            return Ok(false);
        }
        let mut value = inserted;
        let mut shift = 8 * lo;
        let mut k = 0;
        if value.is(ValueKind::None) {
            value = integer_value(self.body_mut(), Literal { low: 0, high: 0 })?;
        } else if self.literal(value, bits, &mut k) {
            value = integer_value(
                self.body_mut(),
                Literal {
                    low: (k >> shift) & Self::ones(width),
                    high: 0,
                },
            )?;
        } else {
            if let Some(left) = self.binary(value, BinaryOp::Shl, ty, &mut k)
                && k == u64::from(shift)
            {
                value = left.ops[0];
                shift = 0;
            }
            if shift != 0 {
                let mut down = make_instruction(Opcode::Binary, ty);
                down.sub = BinaryOp::UShr.0;
                down.ops[0] = value;
                down.ops[1] = integer_value(
                    self.body_mut(),
                    Literal {
                        low: u64::from(shift),
                        high: 0,
                    },
                )?;
                down.location = store.location;
                let made = self.emit(block, prev, &down)?;
                value = Value::temp(self.body().instructions[made as usize].result);
            }
            loop {
                let m = self.binary(value, BinaryOp::And, ty, &mut k);
                if m.is_none() || (k & Self::ones(width)) != Self::ones(width) {
                    break;
                }
                value = m.unwrap().ops[0];
            }
            let mut cut = make_instruction(Opcode::Convert, Self::field_type(width));
            cut.sub = ConvertOp::Trunc.0;
            cut.ops[0] = value;
            cut.location = store.location;
            set_convert_source_type(&mut cut, ty);
            let made = self.emit(block, prev, &cut)?;
            value = Value::temp(self.body().instructions[made as usize].result);
        }
        let address = self.displaced(block, prev, store.ops[1], u64::from(lo), store.location)?;
        let out = &mut self.body_mut().instructions[id as usize];
        out.r#type = Self::field_type(width);
        out.flags &= !IF_TYPED.0;
        out.ops[0] = value;
        out.ops[1] = address;
        Ok(true)
    }
    // A short byte copy into a scalar temporary can become straight-line
    // code only after unrolling, too late for ordinary slot promotion.
    fn copied_word(&mut self, block: BlockId, prev: InstId, first: InstId) -> Option<InstId> {
        let body = self.body();
        let init = &body.instructions[first as usize];
        let (slot, word_type, expected_refs, start_unlink, start_prev) = if init.op == Opcode::Store
        {
            if !init.ops[1].is(ValueKind::Slot) || init.flags & IF_VOLATILE.0 != 0 {
                return None;
            }
            (init.ops[1], init.r#type, 3u32, first, prev)
        } else if init.op == Opcode::Addr && init.ops[0].is(ValueKind::Slot) {
            let slot = init.ops[0];
            let ty = body.slots[slot.index as usize].r#type;
            (slot, ty, 2u32, init.next, first)
        } else {
            return None;
        };
        let bytes = storage_bytes(word_type);
        if !matches!(bytes, 2 | 4 | 8)
            || body.slots[slot.index as usize].r#type != word_type
            || !word_type.is_integer()
        {
            return None;
        }
        let mut i = init.next;
        let mut source = Value::none();
        let mut dest = Value::none();
        let instructions = chain!(body);
        for offset in 0..bytes {
            let mut load = instructions.get(i as usize)?;
            while is_pure(load) {
                i = load.next;
                load = instructions.get(i as usize)?;
            }
            if load.op != Opcode::Load
                || !matches!(load.r#type.kind(), TypeKind::I8 | TypeKind::U8)
                || load.flags & IF_VOLATILE.0 != 0
            {
                return None;
            }
            let store = instructions.get(load.next as usize)?;
            if store.op != Opcode::Store
                || store.flags & IF_VOLATILE.0 != 0
                || store.r#type != load.r#type
                || store.ops[0] != Value::temp(load.result)
            {
                return None;
            }
            i = store.next;
            if offset == 0 {
                source = load.ops[0];
                dest = store.ops[1];
                let addr = self.producer(dest)?;
                if addr.op != Opcode::Addr
                    || addr.ops[0] != slot
                    || u64::from(*self.uses.get(dest.index as usize)?) != bytes
                {
                    return None;
                }
            } else {
                let at = |v: Value, base: Value| {
                    self.producer(v).is_some_and(|idx| {
                        idx.op == Opcode::Index
                            && idx.ops[0] == base
                            && storage_bytes(idx.r#type) == 1
                            && idx.ops[1].is(ValueKind::Integer)
                            && body.literals[idx.ops[1].index as usize].low == offset
                    })
                };
                if !at(load.ops[0], source)
                    || !at(store.ops[1], dest)
                    || self.uses.get(store.ops[1].index as usize) != Some(&1)
                {
                    return None;
                }
            }
        }
        // The accumulator can be read before the copied word. No writes
        // may intervene, and the use checks below keep the slot private.
        let mut read = instructions.get(i as usize)?;
        while is_pure(read)
            || (read.op == Opcode::Load && read.flags & IF_VOLATILE.0 == 0 && read.ops[0] != slot)
        {
            i = read.next;
            read = instructions.get(i as usize)?;
        }
        if read.op != Opcode::Load
            || read.flags & IF_VOLATILE.0 != 0
            || read.ops[0] != slot
            || read.r#type != word_type
        {
            return None;
        }
        // The initializer (if present), address and final read must account
        // for every direct use. All uses of the address and offsets were checked above.
        let mut refs = 0;
        for &b in &body.layout {
            let mut j = body.blocks[b as usize].first;
            while let Some(inst) = instructions.get(j as usize) {
                if matches!(inst.op, Opcode::FrameAddress | Opcode::Asm) {
                    return None;
                }
                let Ok(()) = for_each_operand_const(body, inst, |v| {
                    refs += u32::from(*v == slot);
                    Ok::<(), std::convert::Infallible>(())
                });
                j = inst.next;
            }
        }
        if refs != expected_refs {
            return None;
        }
        // Keep any other uses of the byte values. DCE removes unused
        // loads and address computations after this pass.
        let body = self.body_mut();
        let mut j = start_unlink;
        let mut previous = start_prev;
        while j != i {
            let next = body.instructions[j as usize].next;
            if body.instructions[j as usize].op == Opcode::Store {
                unlink_after(body, block, previous, j);
            } else {
                previous = j;
            }
            j = next;
        }
        body.instructions[i as usize].ops[0] = source;
        body.instructions[i as usize].flags &= !IF_TYPED.0;
        Some(i)
    }
    fn run(&mut self, loads: bool, branches: bool) -> Result<bool, BadAlloc> {
        // Both passes recognize masks. The other possible roots are
        // truncations on reads and direct slot writes for copied_word.
        // Rule out functions with none before building block and use maps.
        if !self.body().instructions.iter().any(|inst| {
            (inst.op == Opcode::Binary && BinaryOp(inst.sub) == BinaryOp::And)
                || if loads {
                    inst.op == Opcode::Convert && ConvertOp(inst.sub) == ConvertOp::Trunc
                } else {
                    (inst.op == Opcode::Store && inst.ops[1].is(ValueKind::Slot))
                        || (inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot))
                }
        }) {
            return Ok(false);
        }
        // Use IDs to walk the growing instruction lists. Callbacks borrow
        // only disjoint scratch. No in-place instruction view or record
        // reference spans a rewrite.
        map_instruction_blocks(self.c.lent_body(), &mut self.block_of)?;
        let mut changed = false;
        if !loads {
            count_uses(self.c.lent_body(), &mut self.uses)?;
        }
        // The source walks layout through iterators taken once: no rewrite
        // of this pass resizes or replaces layout.
        if loads {
            for n in 0..self.body().layout.len() {
                let block = self.body().layout[n];
                let mut id = self.body().blocks[block as usize].first;
                let mut instructions = chain!(self.body());
                loop {
                    let Some(inst) = instructions.get(id as usize) else {
                        assert!(id == kNoId, "invalid instruction link");
                        break;
                    };
                    if inst.op == Opcode::Convert {
                        changed = self.field_of_phi(id)? || changed;
                        instructions = chain!(self.body());
                        id = self.body().instructions[id as usize].next;
                    } else {
                        id = inst.next;
                    }
                }
            }
        }
        for n in 0..self.body().layout.len() {
            let block = self.body().layout[n];
            let mut prev = kNoId;
            let mut id = self.body().blocks[block as usize].first;
            loop {
                // The rewrites below may append instructions, so the view is
                // taken anew for each record.
                let Some(&seen) = chain!(self.body()).get(id as usize) else {
                    assert!(id == kNoId, "invalid instruction link");
                    break;
                };
                let mut zero = 0;
                if loads {
                    if seen.op == Opcode::Binary {
                        changed = self.field_load(id)? || self.whole_shift(id) || changed;
                    } else if seen.op == Opcode::Convert {
                        changed = self.field_cut(id, branches)? || changed;
                    }
                } else {
                    let equality = seen.op == Opcode::Compare
                        && seen.r#type.is_integer()
                        && (ComparePredicate(seen.sub) == ComparePredicate::Eq
                            || ComparePredicate(seen.sub) == ComparePredicate::Ne)
                        && self.literal(seen.ops[1], 64, &mut zero);
                    let test = seen.op == Opcode::Branch || (equality && zero == 0);
                    let mut tested = seen.ops[0];
                    if test
                        && tested.is(ValueKind::Temp)
                        && self.shifted_test(block, &mut prev, &mut tested, seen.location)?
                    {
                        self.body_mut().instructions[id as usize].ops[0] = tested;
                        changed = true;
                    } else if equality && zero != 0 && self.shifted_compare(block, &mut prev, id)? {
                        changed = true;
                    } else if seen.op == Opcode::Addr
                        && seen.ops[0].is(ValueKind::Slot)
                        && self.c.context().level >= 2
                        && let Some(read) = self.copied_word(block, prev, id)
                    {
                        changed = true;
                        id = read;
                    } else if seen.op == Opcode::Store {
                        if seen.ops[1].is(ValueKind::Slot)
                            && self.c.context().level >= 2
                            && let Some(read) = self.copied_word(block, prev, id)
                        {
                            changed = true;
                            id = read;
                        } else {
                            changed = self.field_store(block, &mut prev, id)? || changed;
                        }
                    }
                }
                prev = id;
                id = self.body().instructions[id as usize].next;
            }
        }
        Ok(changed)
    }
}
impl Drop for FieldAccess<'_, '_> {
    fn drop(&mut self) {
        // C++ destroys members in reverse declaration order.
        let fields = std::mem::replace(&mut self.fields, OrderedMap::new());
        drop(fields);
        self.uses = Vec::new();
        self.block_of = Vec::new();
    }
}
const kMoveScan: u32 = 48;
#[derive(Clone, Copy)]
struct Place {
    root: Value,
    index: Value,
    scale: u64,
    offset: i64,
}
struct FieldMoves<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    // The source points at the context's block_of once it is mapped (at the
    // first pair of loads); the context is reached through c, so a flag
    // records the mapping.
    block_of: bool,
    uses_ready: bool,
    snapshot: Option<(BlockId, InstId, InstId)>,
}
impl<'a, 'ctx> FieldMoves<'a, 'ctx> {
    fn new(c: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(c),
            block_of: false,
            uses_ready: false,
            snapshot: None,
        }
    }

    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        self.c.body_mut()
    }
    fn producer(&self, v: Value) -> Option<Instruction> {
        // Snapshots do not retain borrows.
        let body = self.body();
        if v.is(ValueKind::Temp)
            && v.index >= body.parameter_count
            && body.temps[v.index as usize].def != kNoId
        {
            Some(body.instructions[body.temps[v.index as usize].def as usize])
        } else {
            None
        }
    }
    fn narrow(inst: &Instruction) -> bool {
        inst.flags & IF_VOLATILE.0 == 0
            && storage_bytes(inst.r#type) == 4
            && (inst.r#type.is_integer() || inst.r#type.kind() == TypeKind::F32)
    }
    fn place_of(&self, address: Value) -> Place {
        let mut place = Place {
            root: address,
            index: Value::none(),
            scale: 0,
            offset: 0,
        };
        for _depth in 0..6 {
            let def = self.producer(place.root);
            if let Some(def) = def {
                if def.op == Opcode::Copy && def.r#type.is_pointer() {
                    place.root = def.ops[0];
                } else if def.op == Opcode::Index && def.ops[1].is(ValueKind::Integer) {
                    // A guarded literal, copied before the next query.
                    let low = self.body().literals[def.ops[1].index as usize].low;
                    place.offset = place
                        .offset
                        .wrapping_add(low.wrapping_mul(storage_bytes(def.r#type)) as i64);
                    place.root = def.ops[0];
                } else if def.op == Opcode::Index && place.index.is(ValueKind::None) {
                    place.index = def.ops[1];
                    place.scale = storage_bytes(def.r#type);
                    place.root = def.ops[0];
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        // An index that is a sum with a literal names the same place moved
        // by the literal.
        for _depth in 0..4 {
            let Some(sum) = self.producer(place.index) else {
                break;
            };
            if sum.op != Opcode::Binary
                || sum.r#type.kind() != TypeKind::I64
                || !sum.ops[0].is(ValueKind::Temp)
                || !sum.ops[1].is(ValueKind::Integer)
            {
                break;
            }
            let by = self.body().literals[sum.ops[1].index as usize].low;
            let by = if BinaryOp(sum.sub) == BinaryOp::Add {
                by
            } else if BinaryOp(sum.sub) == BinaryOp::Sub {
                by.wrapping_neg()
            } else {
                break;
            };
            place.offset = place
                .offset
                .wrapping_add(by.wrapping_mul(place.scale) as i64);
            place.index = sum.ops[0];
        }
        place
    }
    fn beside(low: &Place, high: &Place, bytes: i64) -> bool {
        low.root == high.root
            && low.index == high.index
            && low.scale == high.scale
            && high.offset == low.offset.wrapping_add(bytes)
    }
    fn halves(&self, low: Value, high: Value, whole: &mut Value) -> bool {
        let half = |v| {
            let d = self.producer(v)?;
            if d.op == Opcode::Convert
                && ConvertOp(d.sub) == ConvertOp::Trunc
                && d.r#type.is_integer()
                && storage_bytes(d.r#type) == 4
                && convert_source_type(&d).is_integer()
                && storage_bytes(convert_source_type(&d)) == 8
            {
                Some(d)
            } else {
                None
            }
        };
        let bottom = half(low);
        let top = half(high);
        let shift = top.and_then(|d| self.producer(d.ops[0]));
        if bottom.is_none() || shift.is_none() {
            return false;
        }
        let bottom = bottom.unwrap();
        let shift = shift.unwrap();
        if shift.op != Opcode::Binary
            || (BinaryOp(shift.sub) != BinaryOp::UShr && BinaryOp(shift.sub) != BinaryOp::Shr)
            || !shift.ops[1].is(ValueKind::Integer)
        {
            return false;
        }
        if self.body().literals[shift.ops[1].index as usize].low != 32
            || shift.ops[0] != bottom.ops[0]
            || !shift.ops[0].is(ValueKind::Temp)
        {
            return false;
        }
        *whole = shift.ops[0];
        true
    }
    fn reaches(&mut self, from: InstId, to: InstId) -> Result<bool, BadAlloc> {
        // wide_load maps block_of before this query; ensure_cfg_light may
        // grow CFG tables, never block_of.
        let map = &self.c.context().block_of;
        let from_block = map[from as usize];
        let to_block = map[to as usize];
        let mut entered = from_block == to_block;
        let mut steps = 0u32;
        let mut last = from;
        let mut i = self.body().instructions[from as usize].next;
        loop {
            if i == kNoId {
                self.c.ensure_cfg_light()?;
                let cfg = &self.c.context().cfg;
                if entered
                    || cfg.pred_count(to_block) != 1
                    || cfg.pred.targets()[cfg.pred.offsets()[to_block as usize] as usize]
                        != from_block
                    || self.body().blocks[from_block as usize].last != last
                {
                    return Ok(false);
                }
                entered = true;
                i = self.body().blocks[to_block as usize].first;
            }
            if i == to {
                return Ok(entered);
            }
            steps = steps.wrapping_add(1);
            if steps > kMoveScan
                || may_write_memory(
                    self.c.context().program(),
                    &self.body().instructions[i as usize],
                )
                || self.body().instructions[i as usize].op == Opcode::Phi
            {
                return Ok(false);
            }
            last = i;
            i = self.body().instructions[i as usize].next;
        }
    }
    fn wide_load(&mut self, low: Value, high: Value) -> Result<InstId, BadAlloc> {
        let low_load = self.producer(low);
        let high_load = self.producer(high);
        if low_load.is_none() || high_load.is_none() {
            return Ok(kNoId);
        }
        let low_load = low_load.unwrap();
        let high_load = high_load.unwrap();
        if low_load.op != Opcode::Load
            || high_load.op != Opcode::Load
            || !Self::narrow(&low_load)
            || !Self::narrow(&high_load)
            || !Self::beside(
                &self.place_of(low_load.ops[0]),
                &self.place_of(high_load.ops[0]),
                4,
            )
        {
            return Ok(kNoId);
        }
        // Element borrows end before graph growth and CFG demands.
        if !self.block_of {
            let pass = self.c.context().running;
            self.c.entry_block_of(pass, true)?;
            self.block_of = true;
        }
        let low_id = self.body().temps[low.index as usize].def;
        let high_id = self.body().temps[high.index as usize].def;
        if low_id as usize >= self.c.context().block_of.len()
            || high_id as usize >= self.c.context().block_of.len()
        {
            return Ok(kNoId);
        }
        let later = if self.reaches(low_id, high_id)? {
            high_id
        } else if self.reaches(high_id, low_id)? {
            low_id
        } else {
            kNoId
        };
        if later == kNoId {
            return Ok(kNoId);
        }
        let mut load = make_instruction(Opcode::Load, Type::scalar(TypeKind::I64));
        load.ops[0] = self.body().instructions[low_id as usize].ops[0];
        load.location = self.body().instructions[later as usize].location;
        let (body, block_of) = self.c.body_with_block_map();
        let at = append_instruction(&mut *body, load)?;
        let t = append_temp(body, load.r#type, at)?;
        body.instructions[at as usize].result = t;
        insert_after(body, block_of[later as usize], later, at);
        Ok(at)
    }
    // A caller often reads the returned object a word at a time. A load
    // spanning two stores then has to wait for both to drain on x86.
    fn pack_return_word(
        &mut self,
        block: BlockId,
        mut prev: InstId,
        low: Instruction,
        high: Instruction,
        place: Place,
    ) -> Result<Value, BadAlloc> {
        if !matches!(low.r#type.kind(), TypeKind::U32 | TypeKind::I32)
            || !matches!(high.r#type.kind(), TypeKind::U32 | TypeKind::I32)
            || place.root != Value::temp(0)
            || !place.index.is(ValueKind::None)
            || place.offset < 0
            || place.offset & 7 != 0
        {
            return Ok(Value::none());
        }
        let context = self.c.context();
        let target = context.program().target;
        if is_aarch64(target)
            || is_i386(target)
            || is_wasm(target)
            || exclusive_result_bytes(context.program(), context.symbol) < place.offset as u64 + 8
        {
            return Ok(Value::none());
        }
        let body = self.body_mut();
        let ty = Type::scalar(TypeKind::I64);
        let count = integer_value(body, Literal { low: 32, high: 0 })?;
        let mut emit = |mut inst: Instruction| -> Result<Value, BadAlloc> {
            inst.location = low.location;
            let id = append_instruction(body, inst)?;
            let tmp = append_temp(body, ty, id)?;
            body.instructions[id as usize].result = tmp;
            insert_after(body, block, prev, id);
            prev = id;
            Ok(Value::temp(tmp))
        };
        let mut a = make_instruction(Opcode::Convert, ty);
        a.sub = ConvertOp::ZExt.0;
        a.ops[0] = low.ops[0];
        set_convert_source_type(&mut a, low.r#type);
        let bottom = emit(a)?;
        a.ops[0] = high.ops[0];
        set_convert_source_type(&mut a, high.r#type);
        let top = emit(a)?;
        let mut b = make_instruction(Opcode::Binary, ty);
        b.sub = BinaryOp::Shl.0;
        b.ops[0] = top;
        b.ops[1] = count;
        let shifted = emit(b)?;
        b.sub = BinaryOp::Or.0;
        b.ops[0] = bottom;
        b.ops[1] = shifted;
        emit(b)
    }
    // Widen only two ordinary reads separated by pure operations or
    // other ordinary reads. Neither half may cross a call or a store.
    fn reads_reach(&self, from: InstId, to: InstId) -> bool {
        let body = self.body();
        let mut i = body.instructions[from as usize].next;
        for _ in 0..kMoveScan {
            if i == to {
                return true;
            }
            if i == kNoId {
                break;
            }
            let inst = &body.instructions[i as usize];
            if !(is_pure(inst) || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0)) {
                break;
            }
            i = inst.next;
        }
        false
    }
    fn load_pair(&mut self, block: BlockId, lo: InstId, hi: InstId) -> Result<Value, BadAlloc> {
        let low = self.body().instructions[lo as usize].ops[0];
        let high = self.body().instructions[hi as usize].ops[0];
        let (Some(a), Some(b)) = (self.producer(low), self.producer(high)) else {
            return Ok(Value::none());
        };
        if a.op != Opcode::Load
            || b.op != Opcode::Load
            || (a.flags | b.flags) & IF_VOLATILE.0 != 0
            || !Self::beside(&self.place_of(a.ops[0]), &self.place_of(b.ops[0]), 8)
        {
            return Ok(Value::none());
        }
        let x = self.body().temps[low.index as usize].def;
        let y = self.body().temps[high.index as usize].def;
        let later = if self.reads_reach(x, y) {
            y
        } else if self.reads_reach(y, x) {
            x
        } else {
            return Ok(Value::none());
        };
        // Each word is consumed by just its store. Widen the later read
        // in place, where the low address is available in either order.
        // Only the two consumed values lose uses. Later pairs always
        // refer to original loads, so one count suffices for the pass.
        if !self.uses_ready {
            self.c.entry_uses(Some(&JOIN_VECTOR_FIELD_MOVES), true)?;
            self.uses_ready = true;
        }
        let uses = &self.c.context().uses;
        let single_low = uses[low.index as usize] == 1;
        let single_high = uses[high.index as usize] == 1;
        if !single_low || !single_high {
            // If one word stays live, keep its scalar load. Check at most
            // one candidate after the walk, with the use counts still valid.
            if single_low || single_high {
                self.snapshot = Some((block, lo, hi));
            }
            return Ok(Value::none());
        }
        let body = self.body_mut();
        let load = &mut body.instructions[later as usize];
        load.r#type = Type::scalar(TypeKind::V128);
        load.ops[0] = a.ops[0];
        load.flags = 0;
        body.temps[load.result as usize].r#type = load.r#type;
        Ok(Value::temp(load.result))
    }
    fn join(
        &mut self,
        block: BlockId,
        mut before: InstId,
        first: InstId,
        prev: InstId,
        second: InstId,
    ) -> Result<bool, BadAlloc> {
        // The stores and addresses are snapshots and no reference crosses
        // wide_load growth.
        let one = self.body().instructions[first as usize];
        let two = self.body().instructions[second as usize];
        let words = one.r#type.kind() == TypeKind::I64;
        if words != (two.r#type.kind() == TypeKind::I64) {
            return Ok(false);
        }
        let bytes = if words { 8 } else { 4 };
        let place_one = self.place_of(one.ops[1]);
        let place_two = self.place_of(two.ops[1]);
        let ascending = Self::beside(&place_one, &place_two, bytes);
        if !ascending && !Self::beside(&place_two, &place_one, bytes) {
            return Ok(false);
        }
        let low = if ascending { one } else { two };
        let high = if ascending { two } else { one };
        let mut whole = Value::none();
        if words {
            let (lo, hi) = if ascending {
                (first, second)
            } else {
                (second, first)
            };
            whole = self.load_pair(block, lo, hi)?;
            if whole.is(ValueKind::None) {
                return Ok(false);
            }
        } else if !self.halves(low.ops[0], high.ops[0], &mut whole) {
            let at = self.wide_load(low.ops[0], high.ops[0])?;
            if at == kNoId {
                whole = self.pack_return_word(
                    block,
                    prev,
                    low,
                    high,
                    if ascending { place_one } else { place_two },
                )?;
                if whole.is(ValueKind::None) {
                    return Ok(false);
                }
            } else {
                if self.body().instructions[at as usize].next == first {
                    before = at;
                }
                whole = Value::temp(self.body().instructions[at as usize].result);
            }
        }
        let address = low.ops[1];
        let body = self.body_mut();
        let ty = body.temps[whole.index as usize].r#type;
        let store = &mut body.instructions[second as usize];
        store.r#type = ty;
        store.ops[0] = whole;
        store.ops[1] = address;
        store.flags &= !IF_TYPED.0;
        unlink_after(body, block, before, first);
        Ok(true)
    }
    fn run(&mut self, words: bool) -> Result<bool, BadAlloc> {
        // The graph is traversed by IDs, reloading next after join; no
        // instruction or layout element reference spans a graph mutation.
        let mut changed = self.join_parts()?;
        for n in 0..self.body().layout.len() {
            let block = self.body().layout[n];
            let (mut first, mut before_first, mut prev) = (kNoId, kNoId, kNoId);
            let mut i = self.body().blocks[block as usize].first;
            let mut instructions = chain!(self.body());
            loop {
                let Some(inst) = instructions.get(i as usize) else {
                    assert!(i == kNoId, "invalid instruction link");
                    break;
                };
                if inst.op == Opcode::Store
                    && (Self::narrow(inst)
                        || (words
                            && inst.r#type.kind() == TypeKind::I64
                            && inst.flags & IF_VOLATILE.0 == 0
                            && inst.ops[0].is(ValueKind::Temp)
                            && inst.ops[0].index >= self.body().parameter_count))
                {
                    if first != kNoId && self.join(block, before_first, first, prev, i)? {
                        changed = true;
                        first = kNoId;
                    } else {
                        first = i;
                        before_first = prev;
                    }
                    // join may have rewritten the graph: renew the view and
                    // reload the link, as the source does.
                    instructions = chain!(self.body());
                    prev = i;
                    i = self.body().instructions[i as usize].next;
                    continue;
                } else if !is_pure(inst) || inst.op == Opcode::Phi {
                    first = kNoId;
                }
                prev = i;
                i = inst.next;
            }
        }
        if !changed && let Some((block, lo, hi)) = self.snapshot {
            return self.delay_snapshot(block, lo, hi);
        }
        Ok(changed)
    }
}
pub(super) static JOIN_VECTOR_FIELD_MOVES: PassFunction = PassFunction {
    run: |context| FieldMoves::new(context).run(true),
};
pub static JOIN_FIELD_MOVES: PassFunction = PassFunction {
    run: join_field_moves,
};
pub static NARROW_FIELD_STORES: PassFunction = PassFunction {
    run: narrow_field_stores,
};
pub(super) static NARROW_BRANCH_LOADS: PassFunction = PassFunction {
    run: |context| FieldAccess::new(context).run(true, true),
};
pub static NARROW_FIELD_LOADS: PassFunction = PassFunction {
    run: narrow_field_loads,
};
pub fn join_field_moves(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    FieldMoves::new(context).run(false)
}
pub fn narrow_field_stores(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    FieldAccess::new(context).run(false, false)
}
pub fn narrow_field_loads(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    FieldAccess::new(context).run(true, false)
}

#[path = "field_access/compare.rs"]
mod compare;
pub(super) use compare::JOIN_FIELD_TESTS;

#[path = "field_access/packed.rs"]
mod packed;
pub(super) use packed::READ_PACKED_FIELDS;

#[path = "field_access/snapshot.rs"]
mod snapshot;
#[path = "field_access/store_runs.rs"]
mod store_runs;
