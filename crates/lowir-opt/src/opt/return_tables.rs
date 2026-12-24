use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_model_h::BlockKind;
use super::lowir_model_h::IF_NONNULL;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::{
    fold_binary, fold_compare, fold_convert, fold_copy, integer_constant, literal_constant,
    normalize_integer,
};
use super::target_model_h::is_aarch64;
use crate::compat::{BadAlloc, sort, vector};

const kMinCases: u32 = 4;
const kMaxEntries: u32 = 512;
#[repr(C)]
#[derive(Clone, Copy)]
struct ReturnResult {
    r#type: Type,
    base: Value,
    bits: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Case {
    key: u64,
    order: u64,
    result: ReturnResult,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct PhiIncoming {
    position: u32,
    from: BlockId,
    key: u64,
    bits: u64,
}
struct PhiTable<'a> {
    from: BlockId,
    join: BlockId,
    phi: InstId,
    selector: Type,
    result: Type,
    inputs: &'a Vec<PhiIncoming>,
    values: &'a Vec<u64>,
    powers: bool,
    byte: bool,
    nonnull: bool,
}
// A byte expression has one dynamic operand. Evaluate it for every byte
// with the same scalar folders used by the optimizer.
const kByteExpressionNodes: usize = 28;
const kByteLiteral: u8 = 255;
const EMPTY_BYTE_CONSTANT: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};

#[derive(Clone, Copy)]
struct ByteOperand {
    literal: Constant,
    index: u8, // Zero is the byte input.
}

impl ByteOperand {
    const EMPTY: Self = Self {
        literal: EMPTY_BYTE_CONSTANT,
        index: 0,
    };
}

#[derive(Clone, Copy)]
struct ByteNode {
    inst: InstId,
    operands: [ByteOperand; 3],
}

type ByteValues = [u8; 256];
type ByteEvaluation = [Constant; kByteExpressionNodes + 1];

struct ByteExpression {
    input: Value,
    nodes: [ByteNode; kByteExpressionNodes],
    size: usize,
}

fn byte_value<'a>(operand: &'a ByteOperand, computed: &'a ByteEvaluation) -> &'a Constant {
    if operand.index == kByteLiteral {
        &operand.literal
    } else {
        &computed[operand.index as usize]
    }
}

fn byte_expression_operands(inst: &Instruction) -> usize {
    if !inst.r#type.is_integer() {
        return 0;
    }
    match inst.op {
        Opcode::Select => 3,
        Opcode::Compare => 2,
        Opcode::Binary
            if matches!(
                BinaryOp(inst.sub),
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::UShr
            ) =>
        {
            2
        }
        Opcode::Copy | Opcode::Convert => 1,
        _ => 0,
    }
}

impl ByteExpression {
    fn new() -> Self {
        Self {
            input: Value::none(),
            nodes: [ByteNode {
                inst: kNoId,
                operands: [ByteOperand::EMPTY; 3],
            }; kByteExpressionNodes],
            size: 0,
        }
    }

    fn collect(
        &mut self,
        body: &FunctionBody,
        value: Value,
        operand: &mut ByteOperand,
        depth: usize,
    ) -> bool {
        if value.is(ValueKind::Integer) {
            operand.index = kByteLiteral;
            return literal_constant(body, value, &mut operand.literal);
        }
        if !value.is(ValueKind::Temp) || depth == 16 {
            return false;
        }
        let temp = &body.temps[value.index as usize];
        let id = temp.def;
        let operands = if id == kNoId {
            0
        } else {
            byte_expression_operands(&body.instructions[id as usize])
        };
        if operands == 0 {
            if temp.r#type.kind() != TypeKind::U8
                || (!self.input.is(ValueKind::None) && self.input != value)
            {
                return false;
            }
            self.input = value;
            operand.index = 0;
            return true;
        }
        for (i, node) in self.nodes[..self.size].iter().enumerate() {
            if node.inst == id {
                operand.index = (i + 1) as u8;
                return true;
            }
        }
        let mut node = ByteNode {
            inst: id,
            operands: [ByteOperand::EMPTY; 3],
        };
        for k in 0..operands {
            if !self.collect(
                body,
                body.instructions[id as usize].ops[k],
                &mut node.operands[k],
                depth + 1,
            ) {
                return false;
            }
        }
        if self.size == self.nodes.len() {
            return false;
        }
        self.nodes[self.size] = node;
        self.size += 1;
        operand.index = self.size as u8;
        true
    }

    fn evaluate(
        body: &FunctionBody,
        node: &ByteNode,
        computed: &ByteEvaluation,
        out: &mut Constant,
    ) -> Result<bool, BadAlloc> {
        let inst = &body.instructions[node.inst as usize];
        let a = byte_value(&node.operands[0], computed);
        match inst.op {
            Opcode::Copy => Ok(fold_copy(inst.r#type, a, out)),
            Opcode::Convert => fold_convert(
                ConvertOp(inst.sub),
                inst.r#type,
                convert_source_type(inst),
                a,
                out,
            ),
            Opcode::Binary => fold_binary(
                BinaryOp(inst.sub),
                inst.r#type,
                a,
                byte_value(&node.operands[1], computed),
                out,
            ),
            Opcode::Compare => fold_compare(
                ComparePredicate(inst.sub),
                inst.r#type,
                a,
                byte_value(&node.operands[1], computed),
                out,
            ),
            Opcode::Select => {
                let chosen = if a.bits.low == 0 && a.bits.high == 0 {
                    2
                } else {
                    1
                };
                *out = *byte_value(&node.operands[chosen], computed);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn evaluate_byte(
        &self,
        body: &FunctionBody,
        byte: u32,
        computed: &mut ByteEvaluation,
    ) -> Result<bool, BadAlloc> {
        computed[0] =
            integer_constant(Type::scalar(TypeKind::U8), integer_literal(i64::from(byte)));
        for (i, node) in self.nodes[..self.size].iter().enumerate() {
            let mut output = EMPTY_BYTE_CONSTANT;
            if !Self::evaluate(body, node, computed, &mut output)? {
                return Ok(false);
            }
            computed[i + 1] = output;
        }
        Ok(true)
    }
}

#[derive(Clone, Copy)]
struct ByteTable {
    values: ByteValues,
    symbol: SymbolId,
}

struct ByteTables {
    entries: [ByteTable; 4],
    size: usize,
}

struct ByteDispatch {
    head: BlockId,
    split: BlockId,
    join: BlockId,
    split_phi: InstId,
    join_phi: InstId,
}

#[derive(Clone, Copy)]
struct ByteDecision {
    block: BlockId,
    condition: ByteOperand,
    result: [i32; 2], // -1 continues to the next test.
}

struct ReturnTables<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
}
impl<'a, 'ctx> ReturnTables<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self { c: context }
    }
    fn number(&mut self, bits: u64) -> Result<Value, BadAlloc> {
        integer_value(&mut self.c.body, integer_literal(bits as i64))
    }
    fn returned(&self, block: BlockId, result: &mut ReturnResult) -> bool {
        {
            let b = &*self.c.body;
            let last = b.blocks[block as usize].last;
            if last == kNoId || b.instructions[last as usize].op != Opcode::Return {
                return false;
            }
            let ret = b.instructions[last as usize];
            if (!ret.r#type.is_integer() || integer_bits(ret.r#type.kind()) > 64)
                && !ret.r#type.is_pointer()
            {
                return false;
            }
            let mut i = b.blocks[block as usize].first;
            while i != last {
                let op = b.instructions[i as usize].op;
                if !matches!(
                    op,
                    Opcode::Const | Opcode::Copy | Opcode::Addr | Opcode::Index
                ) {
                    return false;
                }
                i = b.instructions[i as usize].next;
            }
            result.r#type = ret.r#type;
            let mut value = ret.ops[0];
            if ret.r#type.is_integer() {
                if !value.is(ValueKind::Integer) {
                    return false;
                }
                let width = integer_bits(ret.r#type.kind());
                let raw = normalize_integer(ret.r#type, b.literals[value.index as usize]).low;
                let sign = 1u64 << (width - 1);
                result.bits = if width == 64 {
                    raw
                } else {
                    ((raw & ((sign << 1) - 1)) ^ sign).wrapping_sub(sign)
                };
                return true;
            }
            let mut steps = 0;
            while steps < 8 && value.is(ValueKind::Temp) && value.index >= b.parameter_count {
                let id = b.temps[value.index as usize].def;
                if id == kNoId {
                    break;
                }
                let inst = b.instructions[id as usize];
                if inst.op == Opcode::Addr || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
                {
                    value = inst.ops[0];
                } else if inst.op == Opcode::Index && inst.ops[1].is(ValueKind::Integer) {
                    result.bits = result.bits.wrapping_add(
                        b.literals[inst.ops[1].index as usize]
                            .low
                            .wrapping_mul(storage_bytes(inst.r#type)),
                    );
                    value = inst.ops[0];
                } else {
                    break;
                }
                steps += 1;
            }
            result.base = value;
            value.is(ValueKind::Symbol)
                || (value.is(ValueKind::Temp)
                    && (b.temps[value.index as usize].r#type.is_pointer()
                        || b.temps[value.index as usize].r#type.kind() == TypeKind::I64))
        }
    }
    fn available(&mut self, value: Value, block: BlockId) -> Result<bool, BadAlloc> {
        let body_ref = &*self.c.body;
        {
            if value.is(ValueKind::None)
                || value.is(ValueKind::Symbol)
                || value.index < body_ref.parameter_count
            {
                return Ok(true);
            }
            let def = (&body_ref.temps)[value.index as usize].def;
            if def == kNoId {
                return Ok(false);
            }
            self.c.entry_block_of(Some(&FORM_RETURN_TABLES), true)?;
            let origin = self.c.block_of[def as usize];
            Ok(origin != kNoId && self.c.ensure_cfg()?.dominates(origin, block))
        }
    }
    fn table<T: Copy + Into<u64>>(
        &mut self,
        values: &[T],
        r#type: Type,
    ) -> Result<SymbolId, BadAlloc> {
        let (ordinal, mut program) = self.c.edit_return_table_data();
        let name = loop {
            let current = *ordinal;
            *ordinal = current.wrapping_add(1);
            let mut spelling =
                crate::compat::decimal::unsigned(current as u64).map_err(|_| BadAlloc)?;
            spelling
                .insert_prefix(b"__switch_results_")
                .map_err(|_| BadAlloc)?;
            let name = program.intern(spelling.as_bytes())?;
            if program.find_symbol(name) == kNoId {
                break name;
            }
        };
        let symbol = program.symbol_for(name)?;
        // Global() and DataItem() value-initialize every field to zero.
        let zero_constant = Constant {
            kind: ValueKind(0),
            float_kind: TypeKind(0),
            bits: Literal { low: 0, high: 0 },
        };
        let mut global = Global {
            typed: false,
            r#type: Type(0),
            init: GlobalInit(0),
            constant: zero_constant,
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        let bytes = storage_bytes(r#type) as u32;
        global.typed = true;
        global.r#type = Type::object(
            (values.len() as u32).wrapping_mul(bytes) as u64,
            if bytes == 1 {
                0
            } else if bytes == 2 {
                1
            } else if bytes == 4 {
                2
            } else {
                3
            },
        );
        global.init = GlobalInit::Data;
        global.first_item = program.data_len() as u32;
        global.item_count = values.len() as u32;
        for &value in values {
            let value: u64 = value.into();
            let mut item = DataItem {
                kind: DataItemKind(0),
                r#type: Type(0),
                constant: zero_constant,
                address: 0,
                amount: 0,
            };
            if r#type.is_pointer() {
                item.kind = if value == 0 {
                    DataItemKind::Zero
                } else {
                    DataItemKind::Address
                };
                item.r#type = r#type;
                item.address = if value == 0 {
                    kNoId
                } else {
                    (value - 1) as SymbolId
                };
                item.amount = if value == 0 { i64::from(bytes) } else { 0 };
                program.push_data(item)?;
                continue;
            }
            item.kind = DataItemKind::Scalar;
            item.r#type = r#type;
            item.constant.kind = ValueKind::Integer;
            item.constant.float_kind = TypeKind::Void;
            item.constant.bits = integer_literal(value as i64);
            item.address = kNoId;
            program.push_data(item)?;
        }
        program.publish(symbol, &global)?;
        Ok(symbol)
    }
    fn emit(
        &mut self,
        block: BlockId,
        after: &mut InstId,
        inst: Instruction,
        result: Type,
    ) -> Result<Value, BadAlloc> {
        let body_ref = &mut *self.c.body;
        {
            let id = append_instruction(&mut *body_ref, inst)?;
            let temp = append_temp(&mut *body_ref, result, id)?;
            (&mut body_ref.instructions)[id as usize].result = temp;
            insert_after(&mut *body_ref, block, *after, id);
            *after = id;
            Ok(Value::temp(temp))
        }
    }
    fn rewrite(
        &mut self,
        block: BlockId,
        term: &Instruction,
        selector: Type,
        first: u64,
        values: &Vec<u64>,
        result: &ReturnResult,
    ) -> Result<(), BadAlloc> {
        {
            let mut kind = TypeKind::I8;
            for &bits in values {
                let value = bits as i64;
                let need = if (-128..=127).contains(&value) {
                    TypeKind::I8
                } else if (-32768..=32767).contains(&value) {
                    TypeKind::I16
                } else if (i32::MIN as i64..=i32::MAX as i64).contains(&value) {
                    TypeKind::I32
                } else {
                    TypeKind::I64
                };
                if storage_bytes(Type::scalar(need)) > storage_bytes(Type::scalar(kind)) {
                    kind = need;
                }
            }
            let element = Type::scalar(kind);
            let word = Type::scalar(TypeKind::I64);
            let data = self.table(values, element)?;
            let terminal = (&self.c.body.blocks)[block as usize].last;
            let mut after = previous_in_block(&self.c.body, block, terminal);
            let mut index = term.ops[0];
            if selector != word {
                let mut convert = make_instruction(
                    if integer_bits(selector.kind()) < 64 {
                        Opcode::Convert
                    } else {
                        Opcode::Copy
                    },
                    word,
                );
                convert.ops[0] = index;
                if convert.op == Opcode::Convert {
                    convert.sub = if is_unsigned(selector.kind()) {
                        ConvertOp::ZExt.0
                    } else {
                        ConvertOp::SExt.0
                    };
                    set_convert_source_type(&mut convert, selector);
                }
                convert.location = term.location;
                index = self.emit(block, &mut after, convert, word)?;
            }
            if first != 0 {
                let mut sub = make_instruction(Opcode::Binary, word);
                sub.sub = BinaryOp::Sub.0;
                sub.ops[0] = index;
                sub.ops[1] = self.number(first)?;
                sub.location = term.location;
                index = self.emit(block, &mut after, sub, word)?;
            }
            let mut test = make_instruction(Opcode::Compare, word);
            test.sub = ComparePredicate::Ult.0;
            test.ops[0] = index;
            test.ops[1] = self.number(values.len() as u64)?;
            test.location = term.location;
            let inside = self.emit(block, &mut after, test, word)?;
            let lookup = append_block(&mut self.c.body, BlockKind::SwitchCase)?;
            vector::push(&mut self.c.body.layout, lookup)?;
            let mut branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
            branch.ops[0] = inside;
            branch.ops[1] = Value::block(lookup);
            branch.ops[2] = term.ops[1];
            branch.location = term.location;
            (&mut self.c.body.instructions)[terminal as usize] = branch;
            after = kNoId;
            let mut address = make_instruction(Opcode::Index, element);
            address.ops[0] = Value::symbol(data);
            address.ops[1] = index;
            address.location = term.location;
            let pointer = (*self.c.body).pointer_type();
            let at = self.emit(lookup, &mut after, address, pointer)?;
            let mut load = make_instruction(Opcode::Load, element);
            load.ops[0] = at;
            load.location = term.location;
            let mut value = self.emit(lookup, &mut after, load, element)?;
            let target = if result.r#type.is_pointer() {
                word
            } else {
                result.r#type
            };
            if element != target {
                let mut convert = make_instruction(Opcode::Convert, target);
                let from = integer_bits(element.kind());
                let to = integer_bits(target.kind());
                convert.op = if from == to {
                    Opcode::Copy
                } else {
                    Opcode::Convert
                };
                convert.ops[0] = value;
                if convert.op == Opcode::Convert {
                    convert.sub = if from < to {
                        ConvertOp::SExt.0
                    } else {
                        ConvertOp::Trunc.0
                    };
                    set_convert_source_type(&mut convert, element);
                }
                convert.location = term.location;
                value = self.emit(lookup, &mut after, convert, target)?;
            }
            if result.r#type.is_pointer() {
                let mut base = result.base;
                if base.is(ValueKind::Temp)
                    && !(&self.c.body.temps)[base.index as usize]
                        .r#type
                        .is_pointer()
                {
                    let mut cast = make_instruction(Opcode::Copy, result.r#type);
                    cast.ops[0] = base;
                    cast.location = term.location;
                    base = self.emit(lookup, &mut after, cast, result.r#type)?;
                }
                let mut step = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                step.ops[0] = base;
                step.ops[1] = value;
                step.location = term.location;
                value = self.emit(lookup, &mut after, step, result.r#type)?;
            }
            let mut ret = make_instruction(Opcode::Return, result.r#type);
            ret.ops[0] = value;
            ret.location = term.location;
            let id = append_instruction(&mut self.c.body, ret)?;
            insert_after(&mut self.c.body, lookup, after, id);
            self.c.invalidate_cfg();
            self.c.invalidate_block_of();
            Ok(())
        }
    }
    fn candidate(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        {
            let term =
                (&self.c.body.instructions)[(&self.c.body.blocks)[block as usize].last as usize];
            if term.op != Opcode::Switch
                || term.extra_count < 2 * kMinCases
                || term.extra_count > 2 * kMaxEntries
            {
                return Ok(false);
            }
            let selector = if term.r#type.is_void() {
                Type::scalar(TypeKind::I64)
            } else {
                term.r#type
            };
            if !selector.is_integer() || integer_bits(selector.kind()) > 64 {
                return Ok(false);
            }
            let mut cases = Vec::<Case>::new();
            vector::reserve(&mut cases, (term.extra_count / 2) as usize)?;
            let mut varies = false;
            let bias = if is_unsigned(selector.kind()) {
                0
            } else {
                1u64 << 63
            };
            let body_ref = &*self.c.body;
            for i in (0..term.extra_count).step_by(2) {
                let mut result = ReturnResult {
                    r#type: Type::scalar(TypeKind::Void),
                    base: Value::none(),
                    bits: 0,
                };
                if !self.returned(
                    (&body_ref.operands)[(term.extra_first + i + 1) as usize].index,
                    &mut result,
                ) {
                    return Ok(false);
                }
                if !cases.is_empty()
                    && (result.r#type != cases[0].result.r#type
                        || result.base != cases[0].result.base)
                {
                    return Ok(false);
                }
                varies = varies || (!cases.is_empty() && result.bits != cases[0].result.bits);
                let key = normalize_integer(
                    selector,
                    (&body_ref.literals)
                        [(&body_ref.operands)[(term.extra_first + i) as usize].index as usize],
                )
                .low;
                vector::push(
                    &mut cases,
                    Case {
                        key,
                        order: key ^ bias,
                        result,
                    },
                )?;
            }
            if !varies {
                return Ok(false);
            }
            sort::sort(&mut cases, |a, b| a.order < b.order);
            let width = cases.last().unwrap().key.wrapping_sub(cases[0].key);
            if width >= kMaxEntries as u64
                || width + 1 > cases.len() as u64 * 4
                || !self.available(cases[0].result.base, block)?
            {
                return Ok(false);
            }
            for i in 1..cases.len() {
                if cases[i - 1].key == cases[i].key {
                    return Ok(false);
                }
            }
            let mut fallback = ReturnResult {
                r#type: Type::scalar(TypeKind::Void),
                base: Value::none(),
                bits: 0,
            };
            let mut fill = cases[0].result.bits;
            if width + 1 != cases.len() as u64 {
                let otherwise = term.ops[1].index;
                if self.returned(otherwise, &mut fallback)
                    && fallback.r#type == cases[0].result.r#type
                    && fallback.base == cases[0].result.base
                {
                    fill = fallback.bits;
                } else if (&self.c.body.blocks)[otherwise as usize].first
                    != (&self.c.body.blocks)[otherwise as usize].last
                    || (&self.c.body.instructions)
                        [(&self.c.body.blocks)[otherwise as usize].last as usize]
                        .op
                        != Opcode::Unreachable
                {
                    return Ok(false);
                }
            }
            let mut values = Vec::new();
            vector::resize(&mut values, (width + 1) as usize, fill)?;
            for entry in &cases {
                values[entry.key.wrapping_sub(cases[0].key) as usize] = entry.result.bits;
            }
            self.rewrite(
                block,
                &term,
                selector,
                cases[0].key,
                &values,
                &cases[0].result,
            )?;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.folded = self.c.stats.folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.folded.pre_increment();
            }
            Ok(true)
        }
    }
    fn partition_phi(
        &mut self,
        from: BlockId,
        term: &Instruction,
        selector: Type,
        join: BlockId,
        phi: InstId,
        inputs: &[PhiIncoming],
    ) -> Result<bool, BadAlloc> {
        if inputs.len() != (term.extra_count / 2) as usize || inputs.len() < 12 {
            return Ok(false);
        }
        // Inputs and instruction snapshots are independent of the body
        // vectors that can grow.
        let body = &*self.c.body;
        let value = body.instructions[phi as usize];
        let last = body.blocks[join as usize].last as usize;
        if value.next as usize != last
            || body.instructions[last].op != Opcode::Return
            || body.instructions[last].r#type != value.r#type
            || body.instructions[last].ops[0] != Value::temp(value.result)
        {
            return Ok(false);
        }
        let mut fallback = term.ops[1].index;
        if fallback == join {
            fallback = from;
        } else {
            let arm = body.blocks[fallback as usize];
            if arm.first == kNoId
                || arm.first != arm.last
                || body.instructions[arm.last as usize].op != Opcode::Jump
                || body.instructions[arm.last as usize].ops[0].index != join
            {
                return Ok(false);
            }
        }
        let otherwise = phi_incoming(body, &value, fallback);
        if !otherwise.is(ValueKind::Integer) {
            return Ok(false);
        }
        let result = value.r#type;
        let fill = normalize_integer(result, body.literals[otherwise.index as usize]).low;
        let mut starts = Vec::new();
        vector::push(&mut starts, 0usize)?;
        for i in 1..inputs.len() {
            let gap = inputs[i].key.wrapping_sub(inputs[i - 1].key);
            if gap == 0 {
                return Ok(false);
            }
            if gap > 16
                || inputs[i]
                    .key
                    .wrapping_sub(inputs[*starts.last().unwrap()].key)
                    >= u64::from(kMaxEntries)
            {
                vector::push(&mut starts, i)?;
            }
        }
        if starts.len() < 2 || starts.len() > 8 {
            return Ok(false);
        }
        vector::push(&mut starts, inputs.len())?;
        for k in 0..starts.len() - 1 {
            let (first, end) = (starts[k], starts[k + 1]);
            if inputs[end - 1]
                .key
                .wrapping_sub(inputs[first].key)
                .wrapping_add(1)
                > (4 * (end - first)) as u64
            {
                return Ok(false);
            }
        }
        // The lambdas take the body as a parameter, so that rewrite can borrow
        // it between their calls.
        let terminal = |body: &mut FunctionBody, block, inst: &Instruction| {
            let id = append_instruction(body, *inst)?;
            insert_after(body, block, kNoId, id);
            Ok::<(), BadAlloc>(())
        };
        let fresh = |body: &mut FunctionBody| {
            let block = append_block(body, BlockKind::SwitchCase)?;
            vector::push(&mut body.layout, block)?;
            Ok::<BlockId, BadAlloc>(block)
        };
        let miss = fresh(&mut self.c.body)?;
        let mut ret = make_instruction(Opcode::Return, result);
        ret.ops[0] = otherwise;
        ret.location = term.location;
        terminal(&mut self.c.body, miss, &ret)?;
        let mut at = from;
        for k in 0..starts.len() - 1 {
            let (first, end) = (starts[k], starts[k + 1]);
            let low = inputs[first].key;
            let mut words = Vec::new();
            vector::resize(
                &mut words,
                inputs[end - 1].key.wrapping_sub(low).wrapping_add(1) as usize,
                fill,
            )?;
            for entry in &inputs[first..end] {
                words[entry.key.wrapping_sub(low) as usize] = entry.bits;
            }
            let next = if k + 2 == starts.len() {
                miss
            } else {
                fresh(&mut self.c.body)?
            };
            if next != miss {
                terminal(&mut self.c.body, next, &ret)?;
            }
            let mut dispatch = *term;
            dispatch.ops[1] = Value::block(next);
            let output = ReturnResult {
                r#type: result,
                base: Value::none(),
                bits: 0,
            };
            self.rewrite(at, &dispatch, selector, low, &words, &output)?;
            at = next;
        }
        remove_phi_incoming(&mut self.c.body, join, from);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.folded = self.c.stats.folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.folded.pre_increment();
        }
        Ok(true)
    }

    fn value_bits(&self, r#type: Type, value: Value, bits: &mut u64) -> bool {
        let body_ref = &*self.c.body;
        if r#type.is_integer() && r#type.kind() != TypeKind::I128 {
            if !value.is(ValueKind::Integer) {
                return false;
            }
            *bits = normalize_integer(r#type, (&body_ref.literals)[value.index as usize]).low;
            return true;
        }
        if !r#type.is_pointer() {
            return false;
        }
        if value.is(ValueKind::Symbol) {
            *bits = u64::from(value.index) + 1;
            return !self.c.program().is_thread_local(value.index);
        }
        *bits = 0;
        value.is(ValueKind::Integer)
            && normalize_integer(
                Type::scalar(TypeKind::I64),
                (&body_ref.literals)[value.index as usize],
            )
            .low == 0
    }

    fn arm_bits(&self, phi: &Instruction, arm: BlockId, bits: &mut u64) -> bool {
        let body_ref = &*self.c.body;
        {
            let mut value = phi_incoming(body_ref, phi, arm);
            let first = (&body_ref.blocks)[arm as usize].first;
            if first != (&body_ref.blocks)[arm as usize].last {
                let addr = (&body_ref.instructions)[first as usize];
                if !phi.r#type.is_pointer()
                    || addr.op != Opcode::Addr
                    || !value.is(ValueKind::Temp)
                    || addr.result != value.index
                {
                    return false;
                }
                value = addr.ops[0];
            }
            self.value_bits(phi.r#type, value, bits)
        }
    }

    fn phi_candidate(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        // All instruction and input records are copied before growth.
        // Analysis projections end before demands; facts borrow only
        // independent local vectors.
        let body = &*self.c.body;
        let terminal = body.blocks[block as usize].last;
        if terminal == kNoId {
            return Ok(false);
        }
        let term = body.instructions[terminal as usize];
        if term.op != Opcode::Switch || term.extra_count < 8 || term.extra_count > 1024 {
            return Ok(false);
        }
        let selector = if term.r#type.is_void() {
            Type::scalar(TypeKind::I64)
        } else {
            term.r#type
        };
        if !selector.is_integer() || integer_bits(selector.kind()) > 64 {
            return Ok(false);
        }
        self.c.ensure_cfg_light()?;
        let body = &*self.c.body;
        let mut join = kNoId;
        let mut phi = kNoId;
        let mut result = Type::scalar(TypeKind::Void);
        let mut inputs = Vec::new();
        let bias = if is_unsigned(selector.kind()) {
            0
        } else {
            1u64 << 63
        };
        for k in (0..term.extra_count).step_by(2) {
            let target = body.operands[(term.extra_first + k + 1) as usize].index;
            if target == block
                || target == term.ops[1].index
                || self.c.cfg.pred_count(target) != 1
                || self.c.cfg.pred.targets()[self.c.cfg.pred.offsets()[target as usize] as usize]
                    != block
                || (self.c.cfg.flags[target as usize] & (BF_ADDRESS | BF_HANDLER | BF_EH)) != 0
            {
                continue;
            }
            let arm = body.blocks[target as usize];
            if arm.first == kNoId
                || body.instructions[arm.last as usize].op != Opcode::Jump
                || (arm.first != arm.last && body.instructions[arm.first as usize].next != arm.last)
            {
                continue;
            }
            let merge = body.instructions[arm.last as usize].ops[0].index;
            let first = body.blocks[merge as usize].first;
            if merge == block
                || merge == target
                || first == kNoId
                || body.instructions[first as usize].op != Opcode::Phi
                || (body.instructions[first as usize].next != kNoId
                    && body.instructions[body.instructions[first as usize].next as usize].op
                        == Opcode::Phi)
                || (join != kNoId && merge != join)
            {
                continue;
            }
            let incoming = body.instructions[first as usize];
            let mut bits = 0;
            if !body.operands[(term.extra_first + k) as usize].is(ValueKind::Integer)
                || !self.arm_bits(&incoming, target, &mut bits)
            {
                continue;
            }
            join = merge;
            phi = first;
            result = incoming.r#type;
            vector::push(
                &mut inputs,
                PhiIncoming {
                    position: k,
                    from: target,
                    key: normalize_integer(
                        selector,
                        body.literals
                            [body.operands[(term.extra_first + k) as usize].index as usize],
                    )
                    .low,
                    bits,
                },
            )?;
        }
        let direct = if join == kNoId || term.ops[1].index == join {
            Value::none()
        } else {
            phi_incoming(body, &body.instructions[phi as usize], block)
        };
        let mut bits = 0;
        if !direct.is(ValueKind::None) && self.value_bits(result, direct, &mut bits) {
            let mut byte = result.is_integer();
            let mut powers = result.is_integer();
            for entry in &inputs {
                byte = byte && entry.bits <= 127;
                powers = powers && entry.bits != 0 && (entry.bits & (entry.bits - 1)) == 0;
            }
            let fits = (!byte && !powers)
                || (byte && bits <= 127)
                || (powers && bits != 0 && (bits & (bits - 1)) == 0);
            let mut k = 0;
            while k < term.extra_count && fits {
                if body.operands[(term.extra_first + k + 1) as usize].index == join
                    && body.operands[(term.extra_first + k) as usize].is(ValueKind::Integer)
                {
                    vector::push(
                        &mut inputs,
                        PhiIncoming {
                            position: k,
                            from: block,
                            key: normalize_integer(
                                selector,
                                body.literals
                                    [body.operands[(term.extra_first + k) as usize].index as usize],
                            )
                            .low,
                            bits,
                        },
                    )?;
                }
                k += 2;
            }
        }
        if inputs.len() < 4 {
            return Ok(false);
        }
        sort::sort(&mut inputs, |a, b| (a.key ^ bias) < (b.key ^ bias));
        let first = inputs[0].key;
        let span = inputs.last().unwrap().key.wrapping_sub(first);
        if span >= 512 || span + 1 > inputs.len() as u64 * 2 {
            return if is_aarch64(self.c.program().target) && result.is_integer() {
                self.partition_phi(block, &term, selector, join, phi, &inputs)
            } else {
                Ok(false)
            };
        }
        let mut seen = [0u64; 8];
        for k in (0..term.extra_count).step_by(2) {
            let key = body.operands[(term.extra_first + k) as usize];
            if !key.is(ValueKind::Integer) {
                return Ok(false);
            }
            let delta = normalize_integer(selector, body.literals[key.index as usize])
                .low
                .wrapping_sub(first);
            if delta > span {
                continue;
            }
            let bit = 1u64 << (delta & 63);
            if seen[(delta / 64) as usize] & bit != 0 {
                return Ok(false);
            }
            seen[(delta / 64) as usize] |= bit;
        }
        let pointer = result.is_pointer();
        let mut varies = false;
        let mut byte = !pointer;
        let mut powers = !pointer;
        let mut nonnull = pointer;
        for entry in &inputs {
            varies = varies || entry.bits != inputs[0].bits;
            byte = byte && entry.bits <= 127;
            powers = powers && entry.bits != 0 && (entry.bits & (entry.bits - 1)) == 0;
            let kind = if entry.bits == 0 || !pointer {
                SymbolKind::Unresolved
            } else {
                self.c.program().symbols[(entry.bits - 1) as usize].kind
            };
            nonnull = nonnull
                && matches!(
                    kind,
                    SymbolKind::GlobalDefinition | SymbolKind::FunctionDefinition
                );
        }
        if !varies {
            return Ok(false);
        }
        let mut values = Vec::new();
        vector::resize(&mut values, (span + 1) as usize, 0)?;
        for entry in &inputs {
            values[entry.key.wrapping_sub(first) as usize] = if powers {
                entry.bits.trailing_zeros() as u64
            } else {
                entry.bits
            };
        }
        let facts = PhiTable {
            from: block,
            join,
            phi,
            selector,
            result,
            inputs: &inputs,
            values: &values,
            powers,
            byte,
            nonnull,
        };
        self.rewrite_phi_table(&term, &facts)?;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.folded = self.c.stats.folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.folded.pre_increment();
        }
        Ok(true)
    }
    fn rewrite_phi_table(
        &mut self,
        term: &Instruction,
        facts: &PhiTable<'_>,
    ) -> Result<(), BadAlloc> {
        {
            let join = facts.join;
            let phi = facts.phi;
            let selector = facts.selector;
            let result = facts.result;
            let inputs = facts.inputs;
            let values = facts.values;
            let powers = facts.powers;
            let byte = facts.byte;
            let first = inputs[0].key;
            let element = if byte || powers {
                Type::scalar(TypeKind::I8)
            } else {
                result
            };
            let data = self.table(values, element)?;
            let lookup = append_block(&mut self.c.body, BlockKind::SwitchCase)?;
            vector::push(&mut self.c.body.layout, lookup)?;
            let mut after = kNoId;
            let word = Type::scalar(TypeKind::I64);
            let mut index = term.ops[0];
            if selector != word {
                let mut cast = make_instruction(
                    if integer_bits(selector.kind()) == 64 {
                        Opcode::Copy
                    } else {
                        Opcode::Convert
                    },
                    word,
                );
                cast.ops[0] = index;
                if cast.op == Opcode::Convert {
                    cast.sub = if is_unsigned(selector.kind()) {
                        ConvertOp::ZExt.0
                    } else {
                        ConvertOp::SExt.0
                    };
                    set_convert_source_type(&mut cast, selector);
                }
                index = self.emit(lookup, &mut after, cast, word)?;
            }
            if first != 0 {
                let mut sub = make_instruction(Opcode::Binary, word);
                sub.sub = BinaryOp::Sub.0;
                sub.ops[0] = index;
                sub.ops[1] = self.number(first)?;
                index = self.emit(lookup, &mut after, sub, word)?;
            }
            let mut address = make_instruction(Opcode::Index, element);
            address.ops[0] = Value::symbol(data);
            address.ops[1] = index;
            let pointer = (*self.c.body).pointer_type();
            let at = self.emit(lookup, &mut after, address, pointer)?;
            let mut load = make_instruction(Opcode::Load, element);
            load.ops[0] = at;
            let mut value = self.emit(lookup, &mut after, load, element)?;
            if element != result {
                let to = integer_bits(result.kind());
                let mut cast = make_instruction(
                    if to == 8 {
                        Opcode::Copy
                    } else {
                        Opcode::Convert
                    },
                    result,
                );
                cast.ops[0] = value;
                if cast.op == Opcode::Convert {
                    cast.sub = if to > 8 {
                        ConvertOp::SExt.0
                    } else {
                        ConvertOp::Trunc.0
                    };
                    set_convert_source_type(&mut cast, element);
                }
                value = self.emit(lookup, &mut after, cast, result)?;
            }
            if facts.nonnull {
                let mut copy = make_instruction(Opcode::Copy, result);
                copy.flags = IF_NONNULL.0;
                copy.ops[0] = value;
                value = self.emit(lookup, &mut after, copy, result)?;
            }
            if powers {
                let mut shift = make_instruction(Opcode::Binary, result);
                shift.sub = BinaryOp::Shl.0;
                shift.ops[0] = self.number(1)?;
                shift.ops[1] = value;
                value = self.emit(lookup, &mut after, shift, result)?;
            }
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(join);
            let id = append_instruction(&mut self.c.body, jump)?;
            insert_after(&mut self.c.body, lookup, after, id);
            let body_ref = &mut *self.c.body;
            for entry in inputs {
                (&mut body_ref.operands)[(term.extra_first + entry.position + 1) as usize] =
                    Value::block(lookup);
                remove_phi_incoming(&mut *body_ref, join, entry.from);
                if entry.from == facts.from {
                    continue;
                }
                let end = (&body_ref.blocks)[entry.from as usize].last;
                (&mut body_ref.instructions)[end as usize].op = Opcode::Unreachable;
                (&mut body_ref.instructions)[end as usize].ops[0] = Value::none();
            }
            let old_phi = (&self.c.body.instructions)[phi as usize];
            let mut pairs = Vec::new();
            vector::assign_copy(
                &mut pairs,
                &(&self.c.body.operands)[old_phi.extra_first as usize
                    ..(old_phi.extra_first + old_phi.extra_count) as usize],
            )?;
            vector::push(&mut pairs, Value::block(lookup))?;
            vector::push(&mut pairs, value)?;
            let first = append_operands(&mut self.c.body, &pairs, pairs.len() as u32)?;
            (&mut self.c.body.instructions)[phi as usize].extra_first = first;
            (&mut self.c.body.instructions)[phi as usize].extra_count = pairs.len() as u32;
            self.c.invalidate_cfg();
            self.c.invalidate_block_of();
            Ok(())
        }
    }
    fn run_phi(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        // The frozen count intentionally excludes blocks appended by
        // candidates. Only copied ids survive calls.
        let count = self.c.body.layout.len();
        for i in 0..count {
            let block = self.c.body.layout[i];
            changed = self.phi_candidate(block)? || changed;
        }
        Ok(changed)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        // The count is frozen before appending lookup blocks. No interior
        // borrow spans candidate mutations.
        let count = self.c.body.layout.len();
        for i in 0..count {
            let body = &*self.c.body;
            let block = body.layout[i];
            let last = body.blocks[block as usize].last;
            if last != kNoId && body.instructions[last as usize].op == Opcode::Switch {
                changed = self.candidate(block)? || changed;
            }
        }
        Ok(changed)
    }

    fn sparse_dispatch(
        &mut self,
        block: BlockId,
        terminal: InstId,
        term: Instruction,
    ) -> Result<bool, BadAlloc> {
        let body_ref = &*self.c.body;
        let count = (term.extra_count / 2) as usize;
        if !(10..=32).contains(&count) || !term.ops[0].is(ValueKind::Temp) {
            return Ok(false);
        }
        {
            let r#type = (&body_ref.temps)[term.ops[0].index as usize].r#type;
            let width = integer_bits(r#type.kind());
            if width != 32 && width != 64 {
                return Ok(false);
            }
            let fallback = term.ops[1].index;
            let miss =
                (&body_ref.instructions)[(&body_ref.blocks)[fallback as usize].first as usize];
            if miss.op != Opcode::Return || !miss.ops[0].is_literal() || !self.c.no_eh() {
                return Ok(false);
            }

            let mask = if width == 32 {
                u64::from(u32::MAX)
            } else {
                u64::MAX
            };
            let mut keys = [0u64; 32];
            let mut multiway = false;
            let first_target = (&body_ref.operands)[(term.extra_first + 1) as usize];
            for (n, bits) in keys[..count].iter_mut().enumerate() {
                let position = term.extra_first as usize + 2 * n;
                let key = (&body_ref.operands)[position];
                let target = (&body_ref.operands)[position + 1].index;
                if !key.is(ValueKind::Integer)
                    || target == fallback
                    || (&body_ref.instructions)[(&body_ref.blocks)[target as usize].first as usize]
                        .op
                        == Opcode::Phi
                {
                    return Ok(false);
                }
                *bits =
                    normalize_integer(r#type, (&body_ref.literals)[key.index as usize]).low & mask;
                multiway = multiway || Value::block(target) != first_target;
            }
            if !multiway {
                return Ok(false);
            }
            let mut ordered = [0u64; 32];
            ordered[..count].copy_from_slice(&keys[..count]);
            sort::sort(&mut ordered[..count], |a, b| a < b);
            let mut gap = ordered[0].wrapping_sub(ordered[count - 1]) & mask;
            for n in 1..count {
                gap = gap.max(ordered[n] - ordered[n - 1]);
            }
            if mask - gap < 8 * count as u64 {
                return Ok(false);
            }

            let mut extent = 16;
            while extent <= 64 && extent <= 2 * count {
                if extent >= count {
                    let mut occupied = 0;
                    let mut n = 0;
                    while n < count {
                        let bit = 1u64 << (keys[n] & (extent - 1) as u64);
                        if occupied & bit != 0 {
                            break;
                        }
                        occupied |= bit;
                        n += 1;
                    }
                    if n == count {
                        let mut cells = Vec::new();
                        vector::resize(&mut cells, extent, keys[0])?;
                        for &key in &keys[..count] {
                            cells[(key & (extent - 1) as u64) as usize] = key;
                        }
                        self.rewrite_sparse_dispatch(
                            block,
                            terminal,
                            term,
                            r#type,
                            extent as u32,
                            &cells,
                        )?;
                        return Ok(true);
                    }
                }
                extent *= 2;
            }
            Ok(false)
        }
    }

    fn rewrite_sparse_dispatch(
        &mut self,
        block: BlockId,
        terminal: InstId,
        mut term: Instruction,
        r#type: Type,
        extent: u32,
        cells: &[u64],
    ) -> Result<(), BadAlloc> {
        let data = self.table(cells, r#type)?;
        {
            let hit = append_block(&mut self.c.body, BlockKind::SwitchCase)?;
            vector::push(&mut self.c.body.layout, hit)?;
            let mut after = previous_in_block(&self.c.body, block, terminal);
            let mut mask = make_instruction(Opcode::Binary, r#type);
            mask.sub = BinaryOp::And.0;
            mask.ops[0] = term.ops[0];
            mask.ops[1] = self.number(u64::from(extent - 1))?;
            mask.location = term.location;
            let index = self.emit(block, &mut after, mask, r#type)?;
            let mut address = make_instruction(Opcode::Index, r#type);
            address.ops[0] = Value::symbol(data);
            address.ops[1] = index;
            address.location = term.location;
            let at = self.emit(block, &mut after, address, (*self.c.body).pointer_type())?;
            let mut load = make_instruction(Opcode::Load, r#type);
            load.ops[0] = at;
            load.location = term.location;
            let cell = self.emit(block, &mut after, load, r#type)?;
            let mut test = make_instruction(Opcode::Compare, r#type);
            test.sub = ComparePredicate::Eq.0;
            test.ops[0] = term.ops[0];
            test.ops[1] = cell;
            test.location = term.location;
            let matched = self.emit(
                block,
                &mut after,
                test,
                instruction_result_type(&test, (*self.c.body).pointer_type()),
            )?;
            let mut branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
            branch.ops[0] = matched;
            branch.ops[1] = Value::block(hit);
            branch.ops[2] = term.ops[1];
            branch.location = term.location;
            (&mut self.c.body.instructions)[terminal as usize] = branch;
            term.ops[0] = index;
            for n in (0..term.extra_count).step_by(2) {
                let position = (term.extra_first + n) as usize;
                let key = (&self.c.body.operands)[position];
                let bits = (&self.c.body.literals)[key.index as usize].low;
                let key = self.number(bits & u64::from(extent - 1))?;
                (&mut self.c.body.operands)[position] = key;
            }
            let id = append_instruction(&mut self.c.body, term)?;
            insert_after(&mut self.c.body, hit, kNoId, id);
            self.c.invalidate_cfg();
            self.c.invalidate_block_of();
            Ok(())
        }
    }

    fn run_sparse_dispatch(&mut self) -> Result<bool, BadAlloc> {
        {
            if self.c.body.layout.len() < 8 {
                return Ok(false);
            }
            let mut changed = false;
            let count = self.c.body.layout.len();
            for n in 0..count {
                let block = (&self.c.body.layout)[n];
                let last = (&self.c.body.blocks)[block as usize].last;
                if last != kNoId && (&self.c.body.instructions)[last as usize].op == Opcode::Switch
                {
                    let term = (&self.c.body.instructions)[last as usize];
                    changed = self.sparse_dispatch(block, last, term)? || changed;
                }
            }
            Ok(changed)
        }
    }
    fn byte_expression(
        &mut self,
        block: BlockId,
        terminal: InstId,
        expression: &mut ByteExpression,
        values: &mut ByteValues,
    ) -> Result<bool, BadAlloc> {
        let body = &*self.c.body;
        let result = body.instructions[terminal as usize].result;
        let mut output = ByteOperand::EMPTY;
        if !expression.collect(body, Value::temp(result), &mut output, 0)
            || expression.input.is(ValueKind::None)
            || expression.size < 10
        {
            return Ok(false);
        }
        // Count only the instructions the lookup makes dead. The input
        // can also be used by other classification chains.
        self.c.entry_uses(Some(&FORM_BYTE_RESULT_TABLES), true)?;
        let mut removed_reads = [0u8; kByteExpressionNodes + 1];
        let mut dead = 0;
        for n in (0..expression.size).rev() {
            let node = &expression.nodes[n];
            let inst = &self.c.body.instructions[node.inst as usize];
            if inst.result != result
                && self.c.uses[inst.result as usize] != u32::from(removed_reads[n + 1])
            {
                continue;
            }
            dead += 1;
            for operand in &node.operands[..byte_expression_operands(inst)] {
                if operand.index != kByteLiteral {
                    removed_reads[operand.index as usize] += 1;
                }
            }
        }
        if dead < 8 {
            return Ok(false);
        }
        let cfg = self.c.ensure_cfg_light()?;
        if !cfg.reachable(block) || cfg.flags[block as usize] & (BF_EH | BF_HANDLER) != 0 {
            return Ok(false);
        }
        let mut computed = [EMPTY_BYTE_CONSTANT; kByteExpressionNodes + 1];
        for (byte, value) in values.iter_mut().enumerate() {
            if !expression.evaluate_byte(&self.c.body, byte as u32, &mut computed)? {
                return Ok(false);
            }
            *value = byte_value(&output, &computed).bits.low as u8;
        }
        Ok(true)
    }

    fn emit_byte_address(
        &mut self,
        block: BlockId,
        after: &mut InstId,
        input: Value,
        symbol: SymbolId,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        let index_type = Type::scalar(TypeKind::I64);
        let mut extend = make_instruction(Opcode::Convert, index_type);
        extend.sub = ConvertOp::ZExt.0;
        set_convert_source_type(&mut extend, Type::scalar(TypeKind::U8));
        extend.location = location;
        extend.ops[0] = input;
        let offset = self.emit(block, after, extend, index_type)?;
        let mut addr = make_instruction(Opcode::Addr, self.c.body.pointer_type());
        addr.ops[0] = Value::symbol(symbol);
        addr.location = location;
        let base = self.emit(block, after, addr, addr.r#type)?;
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::U8));
        index.ops[0] = base;
        index.ops[1] = offset;
        index.location = location;
        self.emit(block, after, index, self.c.body.pointer_type())
    }

    fn rewrite_byte_expression(
        &mut self,
        block: BlockId,
        terminal: InstId,
        input: Value,
        symbol: SymbolId,
    ) -> Result<(), BadAlloc> {
        let original = self.c.body.instructions[terminal as usize];
        let mut after = previous_in_block(&self.c.body, block, terminal);
        let address =
            self.emit_byte_address(block, &mut after, input, symbol, original.location)?;
        let mut load = make_instruction(Opcode::Load, original.r#type);
        load.ops[0] = address;
        load.result = original.result;
        load.next = original.next;
        load.location = original.location;
        self.c.body.instructions[terminal as usize] = load;
        Ok(())
    }

    fn intern_byte_table(
        &mut self,
        tables: &mut ByteTables,
        values: &ByteValues,
    ) -> Result<SymbolId, BadAlloc> {
        for entry in &tables.entries[..tables.size] {
            if entry.values == *values {
                return Ok(entry.symbol);
            }
        }
        // What earlier functions left of the pool decides.
        if self.c.program().waits_for_turn() {
            return Err(BadAlloc);
        }
        let pool = self.c.bit_tables_mut().expect("byte-result table pool");
        if pool.remaining < values.len() as u32 || tables.size == tables.entries.len() {
            return Ok(kNoId);
        }
        let symbol = self.table(values, Type::scalar(TypeKind::U8))?;
        tables.entries[tables.size] = ByteTable {
            values: *values,
            symbol,
        };
        tables.size += 1;
        // table edits only the program and name counter, not this pool.
        self.c
            .bit_tables_mut()
            .expect("byte-result table pool")
            .remaining -= values.len() as u32;
        Ok(symbol)
    }

    fn byte_branch_result(&self, dispatch: &ByteDispatch, from: BlockId, target: BlockId) -> i32 {
        let body = &*self.c.body;
        let origin = if target == dispatch.split {
            dispatch.split
        } else {
            from
        };
        let mut value = phi_incoming(body, &body.instructions[dispatch.join_phi as usize], origin);
        let split_phi = &body.instructions[dispatch.split_phi as usize];
        if target == dispatch.split && value == Value::temp(split_phi.result) {
            value = phi_incoming(body, split_phi, from);
        }
        if value.is(ValueKind::Integer) {
            i32::from(body.literals[value.index as usize].low as u8)
        } else {
            -1
        }
    }

    // Each comparison chooses a constant or continues to the next test.
    // The dispatch arms perform no other work.
    fn byte_decisions(
        &mut self,
        dispatch: &ByteDispatch,
        expression: &mut ByteExpression,
        decisions: &mut [ByteDecision; 6],
    ) -> Result<usize, BadAlloc> {
        self.c.ensure_cfg_light()?;
        self.c.entry_uses(Some(&FORM_BYTE_RESULT_TABLES), true)?;
        let cfg = &self.c.cfg;
        let body = &*self.c.body;
        let mut block = dispatch.head;
        for (n, test) in decisions.iter_mut().enumerate() {
            let last = body.blocks[block as usize].last;
            if last == kNoId
                || body.instructions[last as usize].op != Opcode::Branch
                || cfg.flags[block as usize] & (BF_EH | BF_HANDLER) != 0
            {
                return Ok(0);
            }
            let term = &body.instructions[last as usize];
            if !term.ops[0].is(ValueKind::Temp) {
                return Ok(0);
            }
            if block != dispatch.head {
                let first = body.blocks[block as usize].first;
                let cmp = &body.instructions[first as usize];
                if cfg.pred_count(block) != 1
                    || cmp.op != Opcode::Compare
                    || cmp.next != last
                    || term.ops[0].index != cmp.result
                    || self.c.uses[cmp.result as usize] != 1
                {
                    return Ok(0);
                }
            }
            test.block = block;
            if !expression.collect(body, term.ops[0], &mut test.condition, 0) {
                return Ok(0);
            }
            let mut next = kNoId;
            for side in 0..2 {
                let dest = term.ops[side + 1].index;
                if dest == dispatch.split || dest == dispatch.join {
                    test.result[side] = self.byte_branch_result(dispatch, block, dest);
                    if test.result[side] < 0 {
                        return Ok(0);
                    }
                } else {
                    if next != kNoId || dest == dispatch.head {
                        return Ok(0);
                    }
                    test.result[side] = -1;
                    next = dest;
                }
            }
            if next == kNoId {
                return Ok(n + 1);
            }
            block = next;
        }
        Ok(0)
    }

    // Include the byte-derived addend only if every route to the merge
    // goes through the tests represented by the lookup.
    fn byte_dispatch_sum(
        &mut self,
        dispatch: &ByteDispatch,
        decisions: &[ByteDecision],
        expression: &mut ByteExpression,
        addend: &mut ByteOperand,
    ) -> Result<bool, BadAlloc> {
        let phi = self.c.body.instructions[dispatch.join_phi as usize];
        let sum = self.c.body.instructions[phi.next as usize];
        if sum.op != Opcode::Binary
            || sum.r#type != phi.r#type
            || sum.sub != BinaryOp::Add.0
            || self.c.entry_uses(Some(&FORM_BYTE_RESULT_TABLES), true)?[phi.result as usize] != 1
        {
            return Ok(false);
        }
        let choice = Value::temp(phi.result);
        let other = if sum.ops[0] == choice {
            sum.ops[1]
        } else if sum.ops[1] == choice {
            sum.ops[0]
        } else {
            Value::none()
        };
        let cfg = self.c.ensure_cfg_light()?;
        for target in [dispatch.split, dispatch.join] {
            for k in cfg.pred.offsets()[target as usize]..cfg.pred.offsets()[target as usize + 1] {
                let from = cfg.pred.targets()[k as usize];
                if target == dispatch.join && from == dispatch.split {
                    continue;
                }
                if !decisions.iter().any(|decision| decision.block == from) {
                    return Ok(false);
                }
            }
        }
        let saved = expression.size;
        if expression.collect(&self.c.body, other, addend, 0) {
            return Ok(true);
        }
        expression.size = saved;
        Ok(false)
    }

    fn byte_dispatch(
        &mut self,
        head: BlockId,
        split: BlockId,
        tables: &mut ByteTables,
    ) -> Result<bool, BadAlloc> {
        let body = &*self.c.body;
        let split_phi = body.blocks[split as usize].first;
        let split_end = body.blocks[split as usize].last;
        if head == split
            || split_phi == kNoId
            || body.instructions[split_phi as usize].op != Opcode::Phi
            || body.instructions[split_phi as usize].next != split_end
            || body.instructions[split_end as usize].op != Opcode::Jump
        {
            return Ok(false);
        }
        let split_term = body.instructions[split_end as usize];
        let cfg = self.c.ensure_cfg_light()?;
        if !cfg.reachable(head)
            || cfg.pred_count(split) < 2
            || cfg.flags[split as usize] & (BF_EH | BF_HANDLER) != 0
        {
            return Ok(false);
        }
        let join = split_term.ops[0].index;
        if join == head || join == split || cfg.flags[join as usize] & (BF_EH | BF_HANDLER) != 0 {
            return Ok(false);
        }
        let body = &*self.c.body;
        let join_phi = body.blocks[join as usize].first;
        if join_phi == kNoId {
            return Ok(false);
        }
        let phi = body.instructions[join_phi as usize];
        let split_result = body.instructions[split_phi as usize].result;
        let mut incoming = [Value::none(); 16];
        let extra_count = phi.extra_count as usize;
        if phi.op != Opcode::Phi
            || phi.r#type.kind() != TypeKind::U8
            || extra_count > incoming.len() - 2
            || phi.next == kNoId
            || body.instructions[phi.next as usize].op == Opcode::Phi
            || phi_incoming(body, &phi, split) != Value::temp(split_result)
            || self.c.entry_uses(Some(&FORM_BYTE_RESULT_TABLES), true)?[split_result as usize] != 1
        {
            return Ok(false);
        }
        let dispatch = ByteDispatch {
            head,
            split,
            join,
            split_phi,
            join_phi,
        };
        let mut expression = ByteExpression::new();
        let mut decisions = [ByteDecision {
            block: kNoId,
            condition: ByteOperand::EMPTY,
            result: [-1; 2],
        }; 6];
        let count = self.byte_decisions(&dispatch, &mut expression, &mut decisions)?;
        if count < 3
            || expression.input.is(ValueKind::None)
            || !self.available(expression.input, head)?
        {
            return Ok(false);
        }
        let decisions = &decisions[..count];
        let mut addend = ByteOperand::EMPTY;
        let includes_sum =
            self.byte_dispatch_sum(&dispatch, decisions, &mut expression, &mut addend)?;
        let mut values = [0; 256];
        let mut computed = [EMPTY_BYTE_CONSTANT; kByteExpressionNodes + 1];
        for (byte, value) in values.iter_mut().enumerate() {
            if !expression.evaluate_byte(&self.c.body, byte as u32, &mut computed)? {
                return Ok(false);
            }
            for decision in decisions {
                let condition = byte_value(&decision.condition, &computed);
                let side = usize::from(condition.bits.low == 0 && condition.bits.high == 0);
                let result = decision.result[side];
                if result >= 0 {
                    let extra = if includes_sum {
                        byte_value(&addend, &computed).bits.low
                    } else {
                        0
                    };
                    *value = (result as u64).wrapping_add(extra) as u8;
                    break;
                }
            }
        }
        let symbol = self.intern_byte_table(tables, &values)?;
        if symbol == kNoId {
            return Ok(false);
        }
        let terminal = self.c.body.blocks[head as usize].last;
        let location = self.c.body.instructions[terminal as usize].location;
        let mut after = previous_in_block(&self.c.body, head, terminal);
        let mut load = make_instruction(Opcode::Load, phi.r#type);
        load.ops[0] =
            self.emit_byte_address(head, &mut after, expression.input, symbol, location)?;
        load.location = location;
        let result = self.emit(head, &mut after, load, phi.r#type)?;
        let body = &mut *self.c.body;
        let first = phi.extra_first as usize;
        incoming[..extra_count].copy_from_slice(&body.operands[first..first + extra_count]);
        incoming[extra_count] = Value::block(head);
        incoming[extra_count + 1] = result;
        let incoming = &incoming[..extra_count + 2];
        let first = body.operands.len() as u32;
        for &value in incoming {
            vector::push(&mut body.operands, value)?;
        }
        body.instructions[join_phi as usize].extra_first = first;
        body.instructions[join_phi as usize].extra_count = incoming.len() as u32;
        if includes_sum {
            let sum = &mut body.instructions[phi.next as usize];
            sum.op = Opcode::Copy;
            sum.sub = 0;
            sum.flags = 0;
            sum.ops[0] = Value::temp(phi.result);
            sum.ops[1] = Value::none();
        }
        remove_phi_incoming(body, split, head);
        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        jump.ops[0] = Value::block(join);
        jump.location = location;
        body.instructions[terminal as usize] = jump;
        self.c.invalidate_cfg();
        Ok(true)
    }

    fn run_byte_expressions(&mut self) -> Result<bool, BadAlloc> {
        let mut candidates = Vec::new();
        let body = &*self.c.body;
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Select && inst.r#type.kind() == TypeKind::U8 {
                    vector::push(&mut candidates, (block, i))?;
                }
                i = inst.next;
            }
        }
        let mut tables = ByteTables {
            entries: [ByteTable {
                values: [0; 256],
                symbol: kNoId,
            }; 4],
            size: 0,
        };
        let mut covered = Vec::new();
        let mut values = [0; 256];
        let mut expression = ByteExpression::new();
        for &(block, id) in candidates.iter().rev() {
            expression.input = Value::none();
            expression.size = 0;
            if (!covered.is_empty() && covered[id as usize] != 0)
                || !self.byte_expression(block, id, &mut expression, &mut values)?
            {
                continue;
            }
            let symbol = self.intern_byte_table(&mut tables, &values)?;
            if symbol == kNoId {
                continue;
            }
            if covered.is_empty() {
                vector::assign(&mut covered, self.c.body.instructions.len(), 0u8)?;
            }
            for node in &expression.nodes[..expression.size] {
                covered[node.inst as usize] = 1;
            }
            self.rewrite_byte_expression(block, id, expression.input, symbol)?;
        }
        let mut changed = !covered.is_empty();
        for i in 0..self.c.body.layout.len() {
            let block = self.c.body.layout[i];
            let last = self.c.body.blocks[block as usize].last;
            if last == kNoId || self.c.body.instructions[last as usize].op != Opcode::Branch {
                continue;
            }
            let term = self.c.body.instructions[last as usize];
            changed = self.byte_dispatch(block, term.ops[1].index, &mut tables)?
                || self.byte_dispatch(block, term.ops[2].index, &mut tables)?
                || changed;
        }
        Ok(changed)
    }
}
pub fn form_phi_result_tables(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.has_return_table_names() {
        return Ok(false);
    }
    let mut pass = ReturnTables::new(context);
    pass.run_phi()
}
pub fn form_return_tables(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.has_return_table_names() {
        return Ok(false);
    }
    let mut pass = ReturnTables::new(context);
    pass.run()
}
pub fn form_byte_result_tables(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.has_return_table_names() || !context.has_bit_tables() {
        return Ok(false);
    }
    ReturnTables::new(context).run_byte_expressions()
}
pub fn guard_sparse_switches(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    ReturnTables::new(context).run_sparse_dispatch()
}
pub static FORM_PHI_RESULT_TABLES: PassFunction = PassFunction {
    run: form_phi_result_tables,
};
pub static FORM_RETURN_TABLES: PassFunction = PassFunction {
    run: form_return_tables,
};
pub static FORM_BYTE_RESULT_TABLES: PassFunction = PassFunction {
    run: form_byte_result_tables,
};
pub static GUARD_SPARSE_SWITCHES: PassFunction = PassFunction {
    run: guard_sparse_switches,
};
