use super::*;

// A small record travels as one integer: a function packs the fields and its
// caller cuts them out again. Once both are in one body, follow each field
// from its cut to where it was packed.
//
// A field that comes from memory is read from its own place. The store of the
// field then reaches the read, while a word over two stores waits for both.
// The words need not follow the fields. A tag and the four bytes after it are
// read as a word of four bytes and one more, so the four bytes lie in both.
//
// A field that comes through a phi or a select gets one of its own, and a tag
// that is a literal on each way in decides the test that follows.
const kPackDepth: u32 = 12;
const kPartDepth: u32 = 4;

// Some bits of a value, by the first of them.
#[derive(Clone, Copy)]
struct Bits {
    of: Value,
    first: u32,
}

// What the bits of a value are made of, one instruction up.
enum Made {
    Zero,
    From(Bits),
    // The bits below and from the given one, counted from the first.
    Two(Bits, Bits, u32),
    // Nothing that packs.
    Whole,
}

// Bits that lie together in memory.
#[derive(Clone, Copy)]
struct Bytes {
    // The load of the first byte, and which of its bytes it is.
    load: InstId,
    byte: u64,
    // The last load of the bytes in their block.
    last: InstId,
    root: Value,
    offset: i64,
    // How many loads there are, and their bits together.
    loads: u32,
    loaded: u32,
}

struct PackedFields<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    uses: Vec<u32>,
    // How many of the uses only pass on some bits of the value.
    cuts: Vec<u32>,
    // The instructions that pack, join or cut, in layout order.
    steps: Vec<InstId>,
    // Whether a step puts together a field that lies in more than one load.
    gathers: Vec<bool>,
    block_of: Vec<BlockId>,
    // The fields made so far, by value or load, first bit and width.
    fields: OrderedMap<u64, Value>,
    // Phis of fields whose inputs are still to be found, with the phis of
    // the whole values.
    open: Vec<(InstId, InstId, u32, u32)>,
}

impl<'a, 'ctx> PackedFields<'a, 'ctx> {
    fn new(c: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(c),
            uses: Vec::new(),
            cuts: Vec::new(),
            steps: Vec::new(),
            gathers: Vec::new(),
            block_of: Vec::new(),
            fields: OrderedMap::new(),
            open: Vec::new(),
        }
    }
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }
    fn producer(&self, v: Value) -> Option<(InstId, &Instruction)> {
        if !v.is(ValueKind::Temp) {
            return None;
        }
        let id = self.body().temps[v.index as usize].def;
        self.body()
            .instructions
            .get(id as usize)
            .map(|inst| (id, inst))
    }
    fn literal(&self, v: Value) -> Option<u128> {
        v.is(ValueKind::Integer).then(|| {
            let literal = &self.body().literals[v.index as usize];
            u128::from(literal.low) | u128::from(literal.high) << 64
        })
    }
    // A shift by whole bytes, in bits.
    fn shift(&self, inst: &Instruction) -> Option<u32> {
        let by = self.literal(inst.ops[1])?;
        (by.is_multiple_of(8) && by < u128::from(bits_of(inst.r#type))).then_some(by as u32)
    }
    // Whether an instruction only moves bits of its operands.
    fn is_step(&self, inst: &Instruction) -> bool {
        match inst.op {
            Opcode::Convert => {
                (ConvertOp(inst.sub) == ConvertOp::Trunc || ConvertOp(inst.sub) == ConvertOp::ZExt)
                    && bits_of(inst.r#type) >= 8
                    && bits_of(convert_source_type(inst)) >= 8
            }
            Opcode::Binary => match BinaryOp(inst.sub) {
                BinaryOp::Or => bits_of(inst.r#type) >= 8,
                BinaryOp::And => inst.ops[1].is(ValueKind::Integer) && bits_of(inst.r#type) >= 8,
                BinaryOp::Shl | BinaryOp::UShr => {
                    inst.ops[1].is(ValueKind::Integer)
                        && bits_of(inst.r#type) >= 8
                        && self.shift(inst).is_some()
                }
                _ => false,
            },
            Opcode::Phi | Opcode::Select => bits_of(inst.r#type) > 8,
            _ => false,
        }
    }
    // The bits of its first operand that an instruction needs, if it is a
    // cut: a truncation, a mask, or a shift that drops the others.
    fn needs(&self, inst: &Instruction) -> Option<(Bits, u32)> {
        let bits = bits_of(inst.r#type);
        let (first, width) = match inst.op {
            Opcode::Convert if is_cut(inst) => (0, bits),
            Opcode::Binary if self.is_step(inst) => match (BinaryOp(inst.sub), self.shift(inst)) {
                (BinaryOp::Shl, Some(by)) => (0, bits - by),
                (BinaryOp::UShr, Some(by)) => (by, bits - by),
                (BinaryOp::And, _) => {
                    let mask = self.literal(inst.ops[1])?;
                    if mask & mask.wrapping_add(1) != 0 {
                        return None;
                    }
                    (0, 128 - mask.leading_zeros())
                }
                _ => return None,
            },
            _ => return None,
        };
        let from = Bits {
            of: inst.ops[0],
            first,
        };
        (matches!(width, 8 | 16 | 32 | 64) && (is_cut(inst) || width < bits))
            .then_some((from, width))
    }
    fn only_cut(&self, v: Value) -> bool {
        let at = v.index as usize;
        v.is(ValueKind::Temp) && self.uses[at] != 0 && self.uses[at] == self.cuts[at]
    }
    // Counts the operands of a step whose value is only cut.
    fn pass_on(&mut self, id: InstId) {
        let inst = self.body().instructions[id as usize];
        let mut count = |v: Value| {
            if v.is(ValueKind::Temp) {
                self.cuts[v.index as usize] += 1;
            }
        };
        match inst.op {
            Opcode::Convert => count(inst.ops[0]),
            Opcode::Binary if BinaryOp(inst.sub) != BinaryOp::Or => count(inst.ops[0]),
            Opcode::Binary => {
                count(inst.ops[0]);
                count(inst.ops[1]);
            }
            Opcode::Select => {
                count(inst.ops[1]);
                count(inst.ops[2]);
            }
            _ => {
                for k in (1..inst.extra_count).step_by(2) {
                    let v = self.body().operands[(inst.extra_first + k) as usize];
                    if v.is(ValueKind::Temp) {
                        self.cuts[v.index as usize] += 1;
                    }
                }
            }
        }
    }
    // Finds the steps and what is only cut. Returns whether anything is.
    fn collect(&mut self) -> Result<bool, BadAlloc> {
        let (mut sources, mut cuts, mut phis) = (false, false, false);
        for n in 0..self.body().layout.len() {
            let block = self.body().layout[n];
            let mut id = self.body().blocks[block as usize].first;
            while let Some(inst) = self.c.body().instructions.get(id as usize) {
                let next = inst.next;
                match inst.op {
                    Opcode::Load => sources = sources || bits_of(inst.r#type) > 8,
                    Opcode::Convert | Opcode::Binary | Opcode::Phi | Opcode::Select
                        if self.is_step(inst) =>
                    {
                        phis = phis || inst.op == Opcode::Phi;
                        sources = sources || matches!(inst.op, Opcode::Phi | Opcode::Select);
                        cuts = cuts || self.needs(inst).is_some();
                        vector::push(&mut self.steps, id)?;
                    }
                    _ => {}
                }
                id = next;
            }
        }
        if !sources || !cuts {
            return Ok(false);
        }
        count_uses(self.c.lent_body(), &mut self.uses)?;
        vector::assign(&mut self.gathers, self.steps.len(), false)?;
        // The uses of a value come after it, so its count is complete where
        // it is made. Only the phi of a loop is a use before that: a second
        // round begins with the phis the first found to be only cut.
        let mut joined = Vec::new();
        for _round in 0..if phis { 2 } else { 1 } {
            vector::assign(&mut self.cuts, self.uses.len(), 0)?;
            for &phi in &joined {
                self.pass_on(phi);
            }
            for n in (0..self.steps.len()).rev() {
                let id = self.steps[n];
                let inst = self.body().instructions[id as usize];
                let result = Value::temp(inst.result);
                let mut passes =
                    is_cut(&inst) || self.only_cut(result) || self.needs(&inst).is_some();
                if !passes && inst.op == Opcode::Binary && BinaryOp(inst.sub) == BinaryOp::Or {
                    passes = self.gathers(result, bits_of(inst.r#type));
                    self.gathers[n] = passes;
                }
                if inst.op == Opcode::Phi {
                    let known = joined.binary_search(&id).is_ok();
                    if passes && !known {
                        self.pass_on(id);
                    }
                } else if passes {
                    self.pass_on(id);
                }
            }
            if phis && joined.is_empty() {
                for n in 0..self.steps.len() {
                    let id = self.steps[n];
                    let inst = &self.body().instructions[id as usize];
                    if inst.op == Opcode::Phi && self.only_cut(Value::temp(inst.result)) {
                        vector::push(&mut joined, id)?;
                    }
                }
                joined.sort_unstable();
                if joined.is_empty() {
                    break;
                }
            }
        }
        Ok(true)
    }
    // Whether an or that is needed whole can be one load. Two loads that end
    // where the field ends are left alone, and in a slot any number: each may
    // match a store.
    fn gathers(&self, v: Value, width: u32) -> bool {
        matches!(width, 16 | 32 | 64)
            && self
                .bytes_of(Bits { of: v, first: 0 }, width, kPackDepth)
                .is_some_and(|bytes| {
                    bytes.loaded != width || (bytes.loads > 2 && !bytes.root.is(ValueKind::Slot))
                })
    }
    // The bits of a value that can be set: the first and the end.
    fn extent(&self, v: Value, depth: u32) -> (u32, u32) {
        if let Some(bits) = self.literal(v) {
            return (bits.trailing_zeros().min(127), 128 - bits.leading_zeros());
        }
        let Some((_, inst)) = self.producer(v) else {
            return (0, 128);
        };
        let bits = match bits_of(inst.r#type) {
            0 => 128,
            bits => bits,
        };
        if depth == 0 {
            return (0, bits);
        }
        let depth = depth - 1;
        match inst.op {
            Opcode::Convert if ConvertOp(inst.sub) == ConvertOp::ZExt => {
                let (first, end) = self.extent(inst.ops[0], depth);
                match bits_of(convert_source_type(inst)) {
                    0 => (0, bits),
                    from => (first, end.min(from)),
                }
            }
            Opcode::Binary if self.is_step(inst) => {
                let a = self.extent(inst.ops[0], depth);
                match (BinaryOp(inst.sub), self.shift(inst)) {
                    (BinaryOp::Shl, Some(by)) => (a.0 + by, (a.1 + by).min(bits)),
                    (BinaryOp::UShr, Some(by)) => {
                        (a.0.saturating_sub(by), a.1.min(bits).saturating_sub(by))
                    }
                    (op, _) => {
                        let b = self.extent(inst.ops[1], depth);
                        if op == BinaryOp::And {
                            (a.0.max(b.0), a.1.min(b.1))
                        } else {
                            (a.0.min(b.0), a.1.max(b.1).min(bits))
                        }
                    }
                }
            }
            _ => (0, bits),
        }
    }
    fn made(&self, at: Bits, width: u32, depth: u32) -> Made {
        let Some((_, inst)) = self.producer(at.of) else {
            return Made::Whole;
        };
        let (first, end) = (at.first, at.first + width);
        let from = |of, first| Made::From(Bits { of, first });
        match inst.op {
            Opcode::Convert if ConvertOp(inst.sub) == ConvertOp::ZExt => {
                match bits_of(convert_source_type(inst)) {
                    0 => Made::Whole,
                    bits if first >= bits => Made::Zero,
                    bits if end <= bits => from(inst.ops[0], first),
                    _ => Made::Whole,
                }
            }
            Opcode::Convert if self.is_step(inst) => from(inst.ops[0], first),
            Opcode::Binary if self.is_step(inst) => {
                let bits = bits_of(inst.r#type);
                match (BinaryOp(inst.sub), self.shift(inst)) {
                    (BinaryOp::UShr, Some(by)) if first + by >= bits => Made::Zero,
                    (BinaryOp::UShr, Some(by)) if end + by <= bits => from(inst.ops[0], first + by),
                    (BinaryOp::Shl, Some(by)) if end <= by => Made::Zero,
                    (BinaryOp::Shl, Some(by)) if first >= by => from(inst.ops[0], first - by),
                    (BinaryOp::Or, _) => self.either(inst, first, width, depth),
                    (BinaryOp::And, _) => {
                        let mask = self.literal(inst.ops[1]).unwrap_or(0) >> first;
                        let field = (1u128 << width) - 1;
                        match mask & field {
                            0 => Made::Zero,
                            kept if kept == field => from(inst.ops[0], first),
                            _ => Made::Whole,
                        }
                    }
                    _ => Made::Whole,
                }
            }
            _ => Made::Whole,
        }
    }
    // The bits of an or, whose operands may each have a part of them.
    fn either(&self, inst: &Instruction, first: u32, width: u32, depth: u32) -> Made {
        let (mut low, mut high) = (inst.ops[0], inst.ops[1]);
        let (mut a, mut b) = (self.extent(low, depth), self.extent(high, depth));
        if b.0 < a.0 {
            std::mem::swap(&mut low, &mut high);
            std::mem::swap(&mut a, &mut b);
        }
        let end = first + width;
        let (in_low, in_high) = (a.0 < end && first < a.1, b.0 < end && first < b.1);
        let from = |of, first| Bits { of, first };
        match (in_low, in_high) {
            (false, false) => Made::Zero,
            (true, false) => Made::From(from(low, first)),
            (false, true) => Made::From(from(high, first)),
            _ if a.1 <= b.0 && b.0.is_multiple_of(8) && first < b.0 => {
                Made::Two(from(low, first), from(high, b.0), b.0 - first)
            }
            _ => Made::Whole,
        }
    }
    // Whether nothing between two instructions of a block writes.
    fn reads_reach(&self, from: InstId, to: InstId) -> bool {
        let body = self.body();
        let mut id = from;
        for _ in 0..kMoveScan {
            if id == to {
                return true;
            }
            id = body.instructions[id as usize].next;
            if id == kNoId {
                break;
            }
            let inst = &body.instructions[id as usize];
            if !(is_pure(inst) || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0)) {
                break;
            }
        }
        false
    }
    // Where the bits were loaded from.
    fn bytes_of(&self, at: Bits, width: u32, depth: u32) -> Option<Bytes> {
        if depth == 0 {
            return None;
        }
        match self.made(at, width, depth) {
            Made::Zero => None,
            Made::From(bits) => self.bytes_of(bits, width, depth - 1),
            Made::Two(low, high, below) => {
                let low = self.bytes_of(low, below, depth - 1)?;
                let high = self.bytes_of(high, width - below, depth - 1)?;
                if low.root != high.root
                    || low.offset == i64::MIN
                    || low.offset + i64::from(below / 8) != high.offset
                {
                    return None;
                }
                let last = if self.reads_reach(low.last, high.last) {
                    high.last
                } else if self.reads_reach(high.last, low.last) {
                    low.last
                } else {
                    return None;
                };
                Some(Bytes {
                    last,
                    loads: low.loads + high.loads,
                    loaded: low.loaded + high.loaded,
                    ..low
                })
            }
            Made::Whole => {
                let (id, inst) = self.producer(at.of)?;
                let bits = bits_of(inst.r#type);
                if inst.op != Opcode::Load
                    || inst.flags & IF_VOLATILE.0 != 0
                    || !at.first.is_multiple_of(8)
                    || at.first + width > bits
                {
                    return None;
                }
                let place = super::super::loops_cpp::locate(self.body(), inst.ops[0]);
                let byte = u64::from(at.first / 8);
                Some(Bytes {
                    load: id,
                    byte,
                    last: id,
                    root: place.root,
                    offset: if place.known {
                        place.offset + byte as i64
                    } else {
                        i64::MIN
                    },
                    loads: 1,
                    loaded: bits,
                })
            }
        }
    }
    // Whether nothing needs the loads of some bits as they are.
    fn only_parts(&self, at: Bits, width: u32, depth: u32) -> bool {
        if depth == 0 || !self.only_cut(at.of) {
            return false;
        }
        match self.made(at, width, depth) {
            Made::Zero => false,
            Made::From(bits) => self.only_parts(bits, width, depth - 1),
            Made::Two(low, high, below) => {
                self.only_parts(low, below, depth - 1)
                    && self.only_parts(high, width - below, depth - 1)
            }
            Made::Whole => self
                .producer(at.of)
                .is_some_and(|(_, inst)| inst.op == Opcode::Load),
        }
    }
    // Follows some bits to the value they were packed from, a phi, a select,
    // a load or a literal. Zero is None.
    fn source(&self, mut at: Bits, width: u32) -> Option<Bits> {
        for depth in (1..=kPackDepth).rev() {
            match self.made(at, width, depth) {
                Made::Zero => return None,
                Made::From(bits) => at = bits,
                Made::Two(low, high, below) => match self.together(low, high, below, width) {
                    Some(bits) => at = bits,
                    None => break,
                },
                Made::Whole => break,
            }
        }
        Some(at)
    }
    // The value that two neighbouring parts were both cut from.
    fn together(&self, low: Bits, high: Bits, below: u32, width: u32) -> Option<Bits> {
        let way = |mut at: Bits, width: u32| {
            let none = Bits {
                of: Value::none(),
                first: 0,
            };
            let mut way = [none; kPackDepth as usize];
            for step in &mut way {
                *step = at;
                let Made::From(bits) = self.made(at, width, kPartDepth) else {
                    break;
                };
                at = bits;
            }
            way
        };
        let (low, high) = (way(low, below), way(high, width - below));
        low.into_iter().find(|a| {
            a.of.is(ValueKind::Temp)
                && high
                    .iter()
                    .any(|b| a.of == b.of && a.first + below == b.first)
        })
    }
    fn known(&self, at: Bits, width: u32) -> bool {
        self.source(at, width)
            .is_none_or(|bits| bits.of.is(ValueKind::Integer))
    }
    // Whether a value is put together from the words of a record that may end
    // inside a field.
    fn crosses(&self, v: Value, depth: u32) -> bool {
        self.producer(v).is_some_and(|(_, inst)| match inst.op {
            Opcode::Load => {
                let place = super::super::loops_cpp::locate(self.body(), inst.ops[0]);
                self.splits_fields(place.root, bits_of(inst.r#type))
            }
            Opcode::Convert | Opcode::Binary if depth != 0 && self.is_step(inst) => {
                self.crosses(inst.ops[0], depth - 1)
                    || (inst.op == Opcode::Binary
                        && BinaryOp(inst.sub) == BinaryOp::Or
                        && self.crosses(inst.ops[1], depth - 1))
            }
            _ => false,
        })
    }
    // Whether some bits come through a phi or a select that is worth one of
    // their own: the whole one goes, or theirs is of literals alone. The parts
    // of any other packed phi are left to `split_packed_phis`.
    fn joined(&self, at: Bits, width: u32) -> bool {
        let Some(at) = self.source(at, width) else {
            return false;
        };
        let Some((_, inst)) = self.producer(at.of) else {
            return false;
        };
        let part = |of| Bits {
            of,
            first: at.first,
        };
        let packed = |v: Value| self.crosses(v, kPartDepth);
        if !self.is_step(inst) {
            return false;
        }
        let body = self.body();
        match inst.op {
            Opcode::Select => {
                let arms = [inst.ops[1], inst.ops[2]];
                (self.only_cut(at.of) && arms.iter().any(|&v| packed(v)))
                    || arms.iter().all(|&v| self.known(part(v), width))
            }
            Opcode::Phi => {
                let inputs = &body.operands
                    [inst.extra_first as usize..(inst.extra_first + inst.extra_count) as usize];
                let mut inputs = inputs.iter().skip(1).step_by(2);
                if self.only_cut(at.of) {
                    inputs.any(|&v| packed(v))
                } else {
                    inst.extra_count <= 2 * kFieldPhiInputs
                        && inputs.all(|&v| self.known(part(v), width))
                }
            }
            _ => false,
        }
    }

    fn emit(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        inst: &Instruction,
        ty: Type,
    ) -> Result<Value, BadAlloc> {
        let body = self.c.lent_body_mut();
        let id = append_instruction(&mut *body, *inst)?;
        let temp = append_temp(body, ty, id)?;
        body.instructions[id as usize].result = temp;
        insert_after(body, block, *prev, id);
        *prev = id;
        vector::resize(&mut self.block_of, self.c.body().instructions.len(), block)?;
        self.block_of[id as usize] = block;
        Ok(Value::temp(temp))
    }
    fn number(&mut self, bits: u128) -> Result<Value, BadAlloc> {
        integer_value(
            self.c.lent_body_mut(),
            Literal {
                low: bits as u64,
                high: (bits >> 64) as u64,
            },
        )
    }
    fn read(&mut self, at: Bytes, ty: Type) -> Result<Value, BadAlloc> {
        let loaded = self.body().instructions[at.load as usize];
        if at.byte == 0 && loaded.r#type == ty {
            return Ok(Value::temp(loaded.result));
        }
        let key = key(loaded.result, at.byte as u32 * 8, bits_of(ty));
        if let Some(v) = self.fields.find(&key)
            && self.body().temps[v.index as usize].r#type == ty
        {
            return Ok(v);
        }
        let block = self.block_of[at.last as usize];
        let pointer = self.body().pointer_type();
        let (mut prev, mut address) = (at.last, loaded.ops[0]);
        if at.byte != 0 {
            if address.is(ValueKind::Slot) {
                let mut slot = make_instruction(Opcode::Addr, pointer);
                slot.ops[0] = address;
                slot.location = loaded.location;
                address = self.emit(block, &mut prev, &slot, pointer)?;
            }
            let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
            index.ops[0] = address;
            index.ops[1] = self.number(u128::from(at.byte))?;
            index.location = loaded.location;
            address = self.emit(block, &mut prev, &index, pointer)?;
        }
        let mut load = make_instruction(Opcode::Load, ty);
        load.ops[0] = address;
        load.location = loaded.location;
        let v = self.emit(block, &mut prev, &load, ty)?;
        self.fields.insert(key, v, false)?;
        Ok(v)
    }
    // The first place after a value is made: the block, the instruction
    // before it and the line.
    fn after(&self, v: Value) -> (BlockId, InstId, u32) {
        let def = self.body().temps[v.index as usize].def;
        let Some(inst) = self.body().instructions.get(def as usize) else {
            return (self.body().layout[0], kNoId, 0);
        };
        let (location, mut last) = (inst.location, def);
        if inst.op == Opcode::Phi {
            let mut next = inst.next;
            while let Some(after) = self.body().instructions.get(next as usize)
                && after.op == Opcode::Phi
            {
                last = next;
                next = after.next;
            }
        }
        (self.block_of[def as usize], last, location)
    }
    // Cuts the bits out of a value where it is made.
    fn cut(&mut self, at: Bits, width: u32) -> Result<Value, BadAlloc> {
        let wide = self.body().temps[at.of.index as usize].r#type;
        let ty = field_type(width);
        if bits_of(wide) == width && wide == ty {
            return Ok(at.of);
        }
        let key = key(at.of.index, at.first, width);
        if let Some(v) = self.fields.find(&key) {
            return Ok(v);
        }
        let (block, mut prev, location) = self.after(at.of);
        let mut from = at.of;
        if at.first != 0 {
            let mut shift = make_instruction(Opcode::Binary, wide);
            shift.sub = BinaryOp::UShr.0;
            shift.ops[0] = from;
            shift.ops[1] = self.number(u128::from(at.first))?;
            shift.location = location;
            from = self.emit(block, &mut prev, &shift, wide)?;
        }
        let mut field = make_instruction(Opcode::Convert, ty);
        if bits_of(wide) == width {
            field.op = Opcode::Copy;
        } else {
            field.sub = ConvertOp::Trunc.0;
            set_convert_source_type(&mut field, wide);
        }
        field.ops[0] = from;
        field.location = location;
        let v = self.emit(block, &mut prev, &field, ty)?;
        self.fields.insert(key, v, false)?;
        Ok(v)
    }
    // The bits as a value of their own. The inputs of a phi are left open.
    fn field(&mut self, at: Bits, width: u32, depth: u32) -> Result<Value, BadAlloc> {
        let Some(at) = self.source(at, width) else {
            return self.number(0);
        };
        if let Some(bits) = self.literal(at.of) {
            return self.number((bits >> at.first) & ((1u128 << width) - 1));
        }
        let ty = field_type(width);
        let Some((id, &inst)) = self.producer(at.of) else {
            return self.cut(at, width);
        };
        if depth != 0 && self.is_step(&inst) && matches!(inst.op, Opcode::Phi | Opcode::Select) {
            let key = key(at.of.index, at.first, width);
            if let Some(v) = self.fields.find(&key) {
                return Ok(v);
            }
            if self.joined(at, width) {
                let mut narrow = make_instruction(inst.op, ty);
                narrow.location = inst.location;
                if inst.op == Opcode::Phi {
                    narrow.extra_count = inst.extra_count;
                } else {
                    narrow.ops[0] = inst.ops[0];
                    for k in 1..3 {
                        let arm = Bits {
                            of: inst.ops[k],
                            first: at.first,
                        };
                        narrow.ops[k] = self.field(arm, width, depth - 1)?;
                    }
                }
                let mut prev = id;
                let v = self.emit(self.block_of[id as usize], &mut prev, &narrow, ty)?;
                if inst.op == Opcode::Phi {
                    vector::push(&mut self.open, (prev, id, at.first, width))?;
                }
                self.fields.insert(key, v, false)?;
                return Ok(v);
            }
        }
        if let Some(bytes) = self.bytes_of(at, width, kPackDepth)
            && self.only_parts(at, width, kPackDepth)
        {
            return self.read(bytes, ty);
        }
        self.cut(at, width)
    }
    fn may_cross(&self, bytes: &Bytes) -> bool {
        bytes.loads > 1 || self.splits_fields(bytes.root, bytes.loaded)
    }
    // Whether a word of this record may end inside a field: one that is
    // aligned to less than the word. The words of others end where their
    // fields do, so that the slot is split and its loads narrowed as they are.
    fn splits_fields(&self, root: Value, loaded: u32) -> bool {
        root.is(ValueKind::Slot) && {
            let slot = self.body().slots[root.index as usize].r#type;
            slot.is_object() && (8 << slot.align_log2()) < loaded.min(32)
        }
    }
    // Whether a cut already takes its field from a load of just that.
    fn is_field(&self, bytes: &Bytes, from: Bits, width: u32) -> bool {
        let loaded = Value::temp(self.body().instructions[bytes.load as usize].result);
        bytes.loads == 1
            && bytes.loaded == width
            && (from.of == loaded
                || self
                    .producer(from.of)
                    .is_some_and(|(_, inst)| inst.op == Opcode::Convert && inst.ops[0] == loaded))
    }
    fn close_phis(&mut self) -> Result<(), BadAlloc> {
        while let Some((narrow, phi, first, width)) = self.open.pop() {
            let phi = self.body().instructions[phi as usize];
            let mut inputs = Vec::new();
            for k in (0..phi.extra_count).step_by(2) {
                let from = self.body().operands[(phi.extra_first + k) as usize];
                let of = self.body().operands[(phi.extra_first + k + 1) as usize];
                vector::push(&mut inputs, from)?;
                let v = self.field(Bits { of, first }, width, kPackDepth)?;
                vector::push(&mut inputs, v)?;
            }
            let count = inputs.len() as u32;
            let first = append_operands(self.c.lent_body_mut(), &inputs, count)?;
            self.c.lent_body_mut().instructions[narrow as usize].extra_first = first;
        }
        Ok(())
    }
    // Makes a cut use the field in place of the value it was cut from.
    fn replace(&mut self, id: InstId, field: Value, whole: bool) -> Result<(), BadAlloc> {
        let cut = self.body().instructions[id as usize];
        let ty = cut.r#type;
        let mut out = make_instruction(Opcode::Copy, ty);
        out.ops[0] = field;
        out.location = cut.location;
        if !whole && field.is(ValueKind::Temp) {
            out.op = Opcode::Convert;
            out.sub = ConvertOp::ZExt.0;
            let from = self.body().temps[field.index as usize].r#type;
            set_convert_source_type(&mut out, from);
        }
        if cut.op == Opcode::Binary && BinaryOp(cut.sub) == BinaryOp::Shl && !whole {
            if field.is(ValueKind::Temp) {
                let (block, mut prev, _) = self.after(field);
                out.ops[0] = self.emit(block, &mut prev, &out, ty)?;
            }
            self.c.lent_body_mut().instructions[id as usize].ops[0] = out.ops[0];
            return Ok(());
        }
        out.result = cut.result;
        out.next = self.body().instructions[id as usize].next;
        self.c.lent_body_mut().instructions[id as usize] = out;
        Ok(())
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        if !self.collect()? {
            return Ok(false);
        }
        // Each field to read, its bits and where they were loaded from.
        let mut wanted = Vec::new();
        for n in 0..self.steps.len() {
            let id = self.steps[n];
            let cut = &self.body().instructions[id as usize];
            let result = Value::temp(cut.result);
            let (from, width) = match self.needs(cut) {
                Some(needs) if !self.only_cut(result) => needs,
                _ if self.gathers[n] => (
                    Bits {
                        of: result,
                        first: 0,
                    },
                    bits_of(cut.r#type),
                ),
                _ => continue,
            };
            let loads = self.gathers[n] || self.only_parts(from, width, kPackDepth);
            let bytes = loads
                .then(|| self.bytes_of(from, width, kPackDepth))
                .flatten();
            if bytes.is_some() || self.joined(from, width) {
                vector::push(&mut wanted, (n, from, width, bytes))?;
            }
        }
        // A cut stays until every field is found: others lead through it.
        let mut found = Vec::new();
        for (n, from, width, bytes) in wanted {
            if bytes
                .is_some_and(|bytes| !self.may_cross(&bytes) || self.is_field(&bytes, from, width))
            {
                continue;
            }
            if self.block_of.is_empty() {
                map_instruction_blocks(self.c.lent_body(), &mut self.block_of)?;
            }
            let id = self.steps[n];
            let cut = self.body().instructions[id as usize];
            let whole = is_cut(&cut) || self.gathers[n];
            let field = match bytes {
                Some(bytes) if whole => self.read(bytes, cut.r#type)?,
                Some(bytes) => self.read(bytes, field_type(width))?,
                None => self.field(from, width, kPackDepth)?,
            };
            self.close_phis()?;
            vector::push(&mut found, (id, field, whole))?;
        }
        for &(id, field, whole) in &found {
            self.replace(id, field, whole)?;
        }
        Ok(!found.is_empty())
    }
}

fn key(temp: u32, first: u32, width: u32) -> u64 {
    (u64::from(temp) << 16) | u64::from(first << 8) | u64::from(width)
}

fn field_type(width: u32) -> Type {
    Type::scalar(match width {
        8 => TypeKind::U8,
        16 => TypeKind::U16,
        32 => TypeKind::U32,
        _ => TypeKind::I64,
    })
}

fn bits_of(ty: Type) -> u32 {
    if ty.is_integer() {
        integer_bits(ty.kind())
    } else {
        0
    }
}

fn is_cut(inst: &Instruction) -> bool {
    inst.op == Opcode::Convert && ConvertOp(inst.sub) == ConvertOp::Trunc
}

pub(in super::super) static READ_PACKED_FIELDS: PassFunction = PassFunction {
    run: |context| PackedFields::new(context).run(),
};
