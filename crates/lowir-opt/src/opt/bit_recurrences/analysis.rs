use super::bit_recurrences_h::{BitTableHash, BitTableKey, BitTablePool};
use super::flat_map_h::FlatMapHash;
use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_h::OptimizerStats;
use super::passes_h::{FunctionContext, GlobalDataEdit, PassFunction, remove_dead_code};
use crate::compat::{BadAlloc, decimal, vector};

impl PartialEq for BitTableKey {
    fn eq(&self, other: &Self) -> bool {
        self.polynomial == other.polynomial
            && self.width == other.width
            && self.steps == other.steps
            && self.inverted == other.inverted
    }
}

impl FlatMapHash<BitTableKey> for BitTableHash {
    fn hash(&self, key: &BitTableKey) -> u64 {
        let mut hash = key.polynomial
            ^ ((key.width as u64) << 48)
            ^ ((key.steps as u64) << 40)
            ^ ((key.inverted as u64) << 32);
        hash ^= hash >> 30;
        hash = hash.wrapping_mul(0xbf58476d1ce4e5b9);
        hash ^= hash >> 27;
        hash ^ (hash >> 31)
    }
}

impl BitTablePool {
    pub fn table(
        &mut self,
        program: &mut Program,
        key: &BitTableKey,
        stats: &mut OptimizerStats,
    ) -> Result<SymbolId, BadAlloc> {
        self.table_with_edit(&mut GlobalDataEdit::new(program), key, stats)
    }

    fn table_with_edit(
        &mut self,
        program: &mut GlobalDataEdit<'_>,
        key: &BitTableKey,
        stats: &mut OptimizerStats,
    ) -> Result<SymbolId, BadAlloc> {
        // The tables that earlier functions made decide.
        program.in_turn()?;
        if let Some(known) = self.tables.find_mut(key) {
            return Ok(*known);
        }
        let entries = 1u32 << key.steps;
        let bytes = entries.wrapping_mul(key.width / 8);
        if bytes > self.remaining {
            return Ok(kNoId);
        }
        let name = loop {
            let ordinal = self.names;
            self.names = self.names.wrapping_add(1);
            let mut spelling = decimal::unsigned(ordinal as u64).map_err(|_| BadAlloc)?;
            spelling
                .insert_prefix(b"__bit_table_")
                .map_err(|_| BadAlloc)?;
            let name = program.intern(spelling.as_bytes())?;
            // The C++ do-body ends before its while-condition queries symbols.
            drop(spelling);
            if program.find_symbol(name) == kNoId {
                break name;
            }
        };
        let symbol = program.symbol_for(name)?;
        let kind = if key.width == 8 {
            TypeKind::U8
        } else if key.width == 16 {
            TypeKind::U16
        } else if key.width == 32 {
            TypeKind::U32
        } else {
            TypeKind::I64
        };
        let empty_constant = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut global = Global {
            typed: false,
            r#type: Type::scalar(TypeKind::Void),
            init: GlobalInit(0),
            constant: empty_constant,
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        global.typed = true;
        global.r#type = Type::object(
            bytes as u64,
            if key.width == 8 {
                0
            } else if key.width == 16 {
                1
            } else if key.width == 32 {
                2
            } else {
                3
            },
        );
        global.init = GlobalInit::Data;
        global.first_item = program.data_len() as u32;
        global.item_count = entries;
        for i in 0..entries {
            let mut value = i as u64;
            for step in 0..key.steps {
                value = (value >> 1)
                    ^ if ((value & 1) ^ (((key.inverted >> step) & 1) as u64)) != 0 {
                        key.polynomial
                    } else {
                        0
                    };
            }
            let mut item = DataItem {
                kind: DataItemKind(0),
                r#type: Type::scalar(TypeKind::Void),
                constant: empty_constant,
                address: 0,
                amount: 0,
            };
            item.kind = DataItemKind::Scalar;
            item.r#type = Type::scalar(kind);
            item.constant.kind = ValueKind::Integer;
            item.constant.float_kind = TypeKind::Void;
            item.constant.bits = integer_literal(value as i64);
            item.address = kNoId;
            program.push_data(item)?;
        }
        program.publish(symbol, &global)?;
        self.tables.insert(key, &symbol)?;
        self.remaining = self.remaining.wrapping_sub(bytes);
        #[cfg(not(feature = "telemetry-off"))]
        {
            stats.bit_table_bytes = stats.bit_table_bytes.wrapping_add(bytes as u64);
        }
        #[cfg(feature = "telemetry-off")]
        {
            stats.bit_table_bytes.add_value(bytes as u64);
        }
        Ok(symbol)
    }
}

const kMinSteps: u32 = 4;
const kMaxSteps: u32 = 8;

struct BitRecurrences<'a, 'ctx> {
    c_: &'a mut FunctionContext<'ctx>,
    pool_: &'a mut BitTablePool,
    prepared_: bool,
    cleaned_: bool,
    blocks_: *const Vec<BlockId>,
    uses_: *const Vec<u32>,
}

impl<'a, 'ctx> BitRecurrences<'a, 'ctx> {
    fn new(c: &'a mut FunctionContext<'ctx>, pool: &'a mut BitTablePool) -> Self {
        Self {
            c_: c,
            pool_: pool,
            prepared_: false,
            cleaned_: false,
            blocks_: std::ptr::null(),
            uses_: std::ptr::null(),
        }
    }

    fn definition(&self, value: Value) -> Option<Instruction> {
        let body_ref = &*self.c_.body;
        if !value.is(ValueKind::Temp) || (&body_ref.temps)[value.index as usize].def == kNoId {
            return None;
        }
        Some((&body_ref.instructions)[(&body_ref.temps)[value.index as usize].def as usize])
    }

    fn literal(&self, value: Value, bits: &mut u64) -> bool {
        if !value.is(ValueKind::Integer) {
            return false;
        }
        let literal = (&self.c_.body.literals)[value.index as usize];
        *bits = literal.low;
        let high = literal.high;
        high == 0 || (high == !0u64 && (*bits >> 63) != 0)
    }

    fn binary(&self, inst: Option<Instruction>, op: BinaryOp) -> bool {
        inst.is_some_and(|inst| inst.op == Opcode::Binary && inst.sub == op.0)
    }

    fn blocks(&mut self) -> Result<&Vec<BlockId>, BadAlloc> {
        if self.blocks_.is_null() {
            self.c_.entry_block_of(Some(&FOLD_BIT_RECURRENCES), true)?;
            self.blocks_ = std::ptr::addr_of!(self.c_.block_of);
        }
        // Reborrow the same retained vector through its owner. Dereferencing a
        // cached field pointer after a later &mut FunctionContext demand could
        // otherwise reuse provenance invalidated by that temporary reborrow.
        Ok(&self.c_.block_of)
    }

    fn own_id(&mut self, id: InstId) -> Result<(), BadAlloc> {
        if !self.pool_.owned.contains(&id) {
            vector::push(&mut self.pool_.owned, id)?;
        }
        Ok(())
    }

    fn own_value(&mut self, value: Value) -> Result<(), BadAlloc> {
        let body_ref = &*self.c_.body;
        if value.is(ValueKind::Temp) && (&body_ref.temps)[value.index as usize].def != kNoId {
            self.own_id((&body_ref.temps)[value.index as usize].def)?;
        }
        Ok(())
    }

    fn condition_value(&mut self, value: &mut Value) -> Result<Option<Instruction>, BadAlloc> {
        let mut inst = self.definition(*value);
        let mut depth = 0;
        while depth < 6
            && inst.is_some_and(|inst| {
                inst.op == Opcode::Convert
                    && inst.r#type.is_integer()
                    && convert_source_type(&inst).is_integer()
                    && inst.sub == ConvertOp::ZExt.0
            })
        {
            self.own_value(*value)?;
            *value = inst.unwrap().ops[0];
            inst = self.definition(*value);
            depth += 1;
        }
        Ok(inst)
    }

    fn condition(
        &mut self,
        mut value: Value,
        input: Value,
        true_bit: &mut bool,
    ) -> Result<bool, BadAlloc> {
        *true_bit = true;
        let mut inst = self.condition_value(&mut value)?;
        if inst.is_some_and(|inst| inst.op == Opcode::Compare) {
            let compare = inst.unwrap();
            let mut constant = 0;
            let mut test = compare.ops[0];
            if !self.literal(compare.ops[1], &mut constant) {
                test = compare.ops[1];
                if !self.literal(compare.ops[0], &mut constant) {
                    return Ok(false);
                }
            }
            if constant > 1
                || (compare.sub != ComparePredicate::Eq.0 && compare.sub != ComparePredicate::Ne.0)
            {
                return Ok(false);
            }
            *true_bit = (compare.sub == ComparePredicate::Eq.0) == (constant == 1);
            self.own_value(value)?;
            value = test;
            inst = self.condition_value(&mut value)?;
        }
        if !self.binary(inst, BinaryOp::And) {
            return Ok(false);
        }
        let inst = inst.unwrap();
        let mut mask = 0;
        if !((inst.ops[0] == input && self.literal(inst.ops[1], &mut mask) && mask == 1)
            || (inst.ops[1] == input && self.literal(inst.ops[0], &mut mask) && mask == 1))
        {
            return Ok(false);
        }
        self.own_value(value)?;
        Ok(true)
    }

    fn phi_arms(
        &mut self,
        id: InstId,
        cond: &mut Value,
        yes: &mut Value,
        no: &mut Value,
        left: &mut BlockId,
        right: &mut BlockId,
    ) -> Result<bool, BadAlloc> {
        {
            let phi = (&self.c_.body.instructions)[id as usize];
            if phi.extra_count != 4 {
                return Ok(false);
            }
            let merge = self.blocks()?[id as usize];
            let mut p = (&self.c_.body.blocks)[merge as usize].first;
            let body_ref = &*self.c_.body;
            while p != kNoId && (&body_ref.instructions)[p as usize].op == Opcode::Phi {
                if p != id {
                    return Ok(false);
                }
                p = (&body_ref.instructions)[p as usize].next;
            }
            *left = (&self.c_.body.operands)[phi.extra_first as usize].index;
            *right = (&self.c_.body.operands)[phi.extra_first.wrapping_add(2) as usize].index;
            if *left == *right || *left == merge || *right == merge {
                return Ok(false);
            }
            let cfg = self.c_.ensure_cfg_light()?;
            if cfg.pred_count(*left) != 1 || cfg.pred_count(*right) != 1 {
                return Ok(false);
            }
            let head = cfg.pred.targets()[cfg.pred.offsets()[*left as usize] as usize];
            if cfg.pred.targets()[cfg.pred.offsets()[*right as usize] as usize] != head {
                return Ok(false);
            }
            let branch =
                (&self.c_.body.instructions)[(&self.c_.body.blocks)[head as usize].last as usize];
            if branch.op != Opcode::Branch
                || !((branch.ops[1].index == *left && branch.ops[2].index == *right)
                    || (branch.ops[1].index == *right && branch.ops[2].index == *left))
            {
                return Ok(false);
            }
            let body_ref = &*self.c_.body;
            for b in [*left, *right] {
                let jump = (&body_ref.instructions)[(&body_ref.blocks)[b as usize].last as usize];
                if jump.op != Opcode::Jump || jump.ops[0].index != merge {
                    return Ok(false);
                }
            }
            let forward = branch.ops[1].index == *left;
            *yes = (&self.c_.body.operands)
                [phi.extra_first.wrapping_add(if forward { 1 } else { 3 }) as usize];
            *no = (&self.c_.body.operands)
                [phi.extra_first.wrapping_add(if forward { 3 } else { 1 }) as usize];
            *cond = branch.ops[0];
            self.own_id((&self.c_.body.blocks)[head as usize].last)?;
        }
        Ok(true)
    }

    // Widening the input for a logical right shift preserves the narrow
    // result after truncation.
    fn shift(&mut self, result: Value, ty: Type, input: &mut Value) -> Result<bool, BadAlloc> {
        let Some(inst) = self.definition(result) else {
            return Ok(false);
        };
        if inst.r#type != ty {
            return Ok(false);
        }
        let widened = inst.op == Opcode::Convert && inst.sub == ConvertOp::Trunc.0;
        let shifted = if widened { inst.ops[0] } else { result };
        let operation = self.definition(shifted);
        let mut amount = 0;
        if !self.binary(operation, BinaryOp::UShr)
            || !self.literal(operation.unwrap().ops[1], &mut amount)
            || amount != 1
        {
            return Ok(false);
        }
        *input = operation.unwrap().ops[0];
        if widened {
            let Some(extension) = self.definition(*input) else {
                return Ok(false);
            };
            if extension.op != Opcode::Convert
                || extension.sub != ConvertOp::ZExt.0
                || convert_source_type(&extension) != ty
            {
                return Ok(false);
            }
            self.own_value(*input)?;
            self.own_value(shifted)?;
            *input = extension.ops[0];
        }
        self.own_value(result)?;
        Ok(true)
    }

    fn step(
        &mut self,
        id: InstId,
        input: &mut Value,
        polynomial: &mut u64,
        inverted: &mut bool,
    ) -> Result<bool, BadAlloc> {
        let root = (&self.c_.body.instructions)[id as usize];
        let (mut cond, mut yes, mut no) = (Value::none(), Value::none(), Value::none());
        let (mut left, mut right) = (kNoId, kNoId);
        if root.op == Opcode::Select {
            cond = root.ops[0];
            yes = root.ops[1];
            no = root.ops[2];
        } else if root.op != Opcode::Phi
            || !self.phi_arms(id, &mut cond, &mut yes, &mut no, &mut left, &mut right)?
        {
            return Ok(false);
        }
        let xor_true = self.binary(self.definition(yes), BinaryOp::Xor);
        let mixed = if xor_true { yes } else { no };
        let plain = if xor_true { no } else { yes };
        let x = self.definition(mixed);
        if !self.binary(x, BinaryOp::Xor) || x.unwrap().r#type != root.r#type {
            return Ok(false);
        }
        let x = x.unwrap();
        let mut shifted = x.ops[0];
        if !self.literal(x.ops[1], polynomial) {
            shifted = x.ops[1];
            if !self.literal(x.ops[0], polynomial) {
                return Ok(false);
            }
        }
        let mut plain_input = Value::none();
        if !self.shift(shifted, root.r#type, input)?
            || !self.shift(plain, root.r#type, &mut plain_input)?
            || *input != plain_input
        {
            return Ok(false);
        }
        let mut true_bit = false;
        if !self.condition(cond, *input, &mut true_bit)? {
            return Ok(false);
        }
        *inverted = xor_true != true_bit;
        self.own_id(id)?;
        self.own_value(mixed)?;
        if left != kNoId {
            let body_ref = &*self.c_.body;
            for block in [left, right] {
                let mut i = (&body_ref.blocks)[block as usize].first;
                while i != (&body_ref.blocks)[block as usize].last {
                    if !self.pool_.owned.contains(&i) {
                        return Ok(false);
                    }
                    i = (&body_ref.instructions)[i as usize].next;
                }
            }
        }
        Ok(true)
    }

    fn closed(&mut self, root: TempId) -> Result<bool, BadAlloc> {
        if self.uses_.is_null() {
            self.c_.entry_uses(Some(&FOLD_BIT_RECURRENCES), true)?;
            self.uses_ = std::ptr::addr_of!(self.c_.uses);
        }
        let uses = &self.c_.uses;
        vector::assign(&mut self.pool_.internal, self.pool_.owned.len(), 0)?;
        {
            let body = &*self.c_.body;
            for &id in &self.pool_.owned {
                for_each_operand_const(body, &body.instructions[id as usize], |value| {
                    if !value.is(ValueKind::Temp) {
                        return Ok::<(), BadAlloc>(());
                    }
                    for n in 0..self.pool_.owned.len() {
                        if body.instructions[self.pool_.owned[n] as usize].result == value.index {
                            self.pool_.internal[n] = self.pool_.internal[n].wrapping_add(1);
                        }
                    }
                    Ok(())
                })?;
            }
            for n in 0..self.pool_.owned.len() {
                let temp = body.instructions[self.pool_.owned[n] as usize].result;
                if temp != kNoId && temp != root && uses[temp as usize] != self.pool_.internal[n] {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn number(&mut self, value: u64) -> Result<Value, BadAlloc> {
        let bits = Literal {
            low: value,
            high: 0,
        };
        integer_value(&mut self.c_.body, bits)
    }

    fn emit(
        &mut self,
        block: BlockId,
        after: &mut InstId,
        mut inst: Instruction,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        let body_ref = &mut *self.c_.body;
        inst.location = location;
        {
            let id = append_instruction(&mut *body_ref, inst)?;
            let result = append_temp(&mut *body_ref, inst.r#type, id)?;
            (&mut body_ref.instructions)[id as usize].result = result;
            insert_after(&mut *body_ref, block, *after, id);
            *after = id;
            Ok(Value::temp((&body_ref.instructions)[id as usize].result))
        }
    }

    fn rewrite(
        &mut self,
        root: InstId,
        input: Value,
        key: &BitTableKey,
        table: SymbolId,
    ) -> Result<(), BadAlloc> {
        let inst = (&self.c_.body.instructions)[root as usize];
        let r#type = inst.r#type;
        let result = inst.result;
        let location = inst.location;
        let block = self.blocks()?[root as usize];
        let mut after = if inst.op == Opcode::Phi {
            root
        } else {
            self.pool_.previous[root as usize]
        };
        // The source lambda captures the insertion cursor by reference. Passing
        // this pass/cursor explicitly permits interleaved number/emit demands
        // without a Rust closure retaining an exclusive borrow of the pass.
        let operation = |this: &mut Self, after: &mut InstId, op: BinaryOp, a: Value, b: Value| {
            let mut inst = make_instruction(Opcode::Binary, r#type);
            inst.sub = op.0;
            inst.ops[0] = a;
            inst.ops[1] = b;
            this.emit(block, after, inst, location)
        };
        let mask = self.number(((1u32 << key.steps) - 1) as u64)?;
        let mut index = operation(self, &mut after, BinaryOp::And, input, mask)?;
        if key.width < 64 {
            let mut convert = make_instruction(Opcode::Convert, Type::scalar(TypeKind::I64));
            convert.sub = ConvertOp::ZExt.0;
            set_convert_source_type(&mut convert, r#type);
            convert.ops[0] = index;
            index = self.emit(block, &mut after, convert, location)?;
        }
        let pointer_type = (*self.c_.body).pointer_type();
        let mut base = make_instruction(Opcode::Addr, pointer_type);
        base.ops[0] = Value::symbol(table);
        let pointer = self.emit(block, &mut after, base, location)?;
        let mut address = make_instruction(Opcode::Index, r#type);
        address.ops[0] = pointer;
        address.ops[1] = index;
        let a = {
            let a = append_instruction(&mut self.c_.body, address)?;
            (&mut self.c_.body.instructions)[a as usize].location = location;
            let result = append_temp(&mut self.c_.body, pointer_type, a)?;
            (&mut self.c_.body.instructions)[a as usize].result = result;
            insert_after(&mut self.c_.body, block, after, a);
            a
        };
        after = a;
        let mut load = make_instruction(Opcode::Load, r#type);
        load.ops[0] = Value::temp((&self.c_.body.instructions)[a as usize].result);
        let low = self.emit(block, &mut after, load, location)?;
        let high = if key.steps == key.width {
            self.number(0)?
        } else {
            let count = self.number(key.steps as u64)?;
            operation(self, &mut after, BinaryOp::UShr, input, count)?
        };
        let folded = operation(self, &mut after, BinaryOp::Xor, high, low)?;
        self.pool_.replacements[result as usize] = folded.index;
        Ok(())
    }

    fn fold(&mut self, root: InstId) -> Result<bool, BadAlloc> {
        let inst = (&self.c_.body.instructions)[root as usize];
        if !inst.r#type.is_integer() {
            return Ok(false);
        }
        let width = integer_bits(inst.r#type.kind());
        if !(8..=64).contains(&width) {
            return Ok(false);
        }
        self.pool_.owned.clear();
        let mut key = BitTableKey {
            width,
            ..BitTableKey::default()
        };
        let mut next = root;
        let mut input = Value::none();
        let mut reverse = 0u32;
        while key.steps < kMaxSteps && key.steps < width {
            if !self.pool_.covered.is_empty() && self.pool_.covered[next as usize] != 0 {
                break;
            }
            let before = self.pool_.owned.len();
            let mut polynomial = 0;
            let mut inverted = false;
            let mut from = Value::none();
            let matched = (&self.c_.body.instructions)[next as usize].r#type == inst.r#type
                && self.step(next, &mut from, &mut polynomial, &mut inverted)?;
            if matched && width < 64 {
                polynomial &= (1u64 << width) - 1;
            }
            if !matched || (key.steps != 0 && polynomial != key.polynomial) {
                self.pool_.owned.truncate(before);
                break;
            }
            key.polynomial = polynomial;
            reverse |= u32::from(inverted) << key.steps;
            key.steps += 1;
            input = from;
            if !input.is(ValueKind::Temp)
                || (&self.c_.body.temps)[input.index as usize].def == kNoId
            {
                break;
            }
            next = (&self.c_.body.temps)[input.index as usize].def;
            if self.pool_.owned.contains(&next) {
                return Ok(false);
            }
        }
        if key.steps < kMinSteps {
            return Ok(false);
        }
        if !self.prepared_ {
            self.prepared_ = true;
            self.cleaned_ = remove_dead_code(self.c_)?;
            if self.cleaned_ {
                self.c_.invalidate_uses();
                self.c_.invalidate_block_of();
                self.blocks_ = std::ptr::null();
            }
        }
        if self.blocks()?[root as usize] == kNoId || !self.closed(inst.result)? {
            return Ok(false);
        }
        for i in 0..key.steps {
            key.inverted |= ((reverse >> i) & 1) << (key.steps - i - 1);
        }
        if width < 64 {
            key.polynomial &= (1u64 << width) - 1;
        }
        let (mut program, stats) = self.c_.edit_global_data_and_stats();
        let table = self.pool_.table_with_edit(&mut program, &key, stats)?;
        if table == kNoId {
            return Ok(false);
        }
        if self.pool_.covered.is_empty() {
            {
                vector::assign(&mut self.pool_.covered, self.c_.body.instructions.len(), 0)?;
                vector::assign(
                    &mut self.pool_.replacements,
                    self.c_.body.temps.len(),
                    kNoId,
                )?;
                vector::assign(
                    &mut self.pool_.previous,
                    self.c_.body.instructions.len(),
                    kNoId,
                )?;
                let body_ref = &*self.c_.body;
                for &b in &body_ref.layout {
                    let mut prev = kNoId;
                    let mut i = (&body_ref.blocks)[b as usize].first;
                    while i != kNoId {
                        self.pool_.previous[i as usize] = prev;
                        prev = i;
                        i = (&body_ref.instructions)[i as usize].next;
                    }
                }
            }
        }
        for &id in &self.pool_.owned {
            self.pool_.covered[id as usize] = 1;
        }
        self.rewrite(root, input, &key, table)?;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c_.stats.bit_recurrences_folded =
                self.c_.stats.bit_recurrences_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c_.stats.bit_recurrences_folded.pre_increment();
        }
        Ok(true)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        self.pool_.candidates.clear();
        self.pool_.covered.clear();
        self.pool_.replacements.clear();
        let body_ref = &*self.c_.body;
        for &b in &body_ref.layout {
            let mut i = (&body_ref.blocks)[b as usize].first;
            while i != kNoId {
                let op = (&body_ref.instructions)[i as usize].op;
                if op == Opcode::Select || op == Opcode::Phi {
                    vector::push(&mut self.pool_.candidates, i)?;
                }
                i = (&body_ref.instructions)[i as usize].next;
            }
        }
        let mut changed = false;
        let mut n = self.pool_.candidates.len();
        while n > 0 {
            n -= 1;
            let id = self.pool_.candidates[n];
            if (self.pool_.covered.is_empty() || self.pool_.covered[id as usize] == 0)
                && self.fold(id)?
            {
                changed = true;
            }
        }
        if changed {
            let taken = self.number(1)?;
            let body = &mut *self.c_.body;
            let replacements = &self.pool_.replacements;
            let mut at = 0;
            while at < body.layout.len() {
                let b = body.layout[at];
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    // Either pure phi arm can be taken once its uses are replaced.
                    if (i as usize) < self.pool_.covered.len()
                        && self.pool_.covered[i as usize] != 0
                        && body.instructions[i as usize].op == Opcode::Branch
                    {
                        body.instructions[i as usize].ops[0] = taken;
                    }
                    let inst = &mut body.instructions[i as usize];
                    for_each_operand_mut(&mut body.operands, inst, |value| {
                        if value.is(ValueKind::Temp)
                            && (value.index as usize) < replacements.len()
                            && replacements[value.index as usize] != kNoId
                        {
                            *value = Value::temp(replacements[value.index as usize]);
                        }
                        Ok::<(), BadAlloc>(())
                    })?;
                    i = inst.next;
                }
                at += 1;
            }
        }
        Ok(changed || self.cleaned_)
    }
}

pub static FOLD_BIT_RECURRENCES: PassFunction = PassFunction {
    run: fold_bit_recurrences,
};

pub fn fold_bit_recurrences(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    context.run_bit_recurrences()
}

pub(super) fn run_with_pool(
    context: &mut FunctionContext,
    pool: &mut BitTablePool,
) -> Result<bool, BadAlloc> {
    let mut pass = BitRecurrences::new(context, pool);
    pass.run()
}
