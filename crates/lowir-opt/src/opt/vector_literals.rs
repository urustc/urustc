//! Translation of dev/src/opt/vector_literals.cpp.
use super::function_ir_h::*;
use super::ir_symbol_model_h::{GSM_READONLY, SBM_INTERNAL};
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

const kDepth: u32 = 4;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Lanes {
    low: u64,
    high: u64,
}
impl Lanes {
    fn word(self, k: u32) -> u64 {
        ((if k < 2 { self.low } else { self.high }) >> (k % 2 * 32)) & 0xffffffff
    }
}
struct VectorLiterals<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
}
fn joins(op: VectorOp) -> bool {
    matches!(
        op,
        VectorOp::Punpcklqdq
            | VectorOp::Unpcklpd
            | VectorOp::Movlhps
            | VectorOp::Punpckldq
            | VectorOp::Unpcklps
            | VectorOp::Pshufd
            | VectorOp::Shufps
    )
}
impl<'a, 'ctx> VectorLiterals<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self { c: context }
    }
    fn words(a: u64, b: u64, c: u64, d: u64) -> Lanes {
        Lanes {
            low: a | b << 32,
            high: c | d << 32,
        }
    }
    fn lanes(&self, v: Value, out: &mut Lanes, depth: u32) -> bool {
        let body_ref = &*self.c.body;
        {
            let b = body_ref;
            if depth == kDepth || !v.is(ValueKind::Temp) || b.temps[v.index as usize].def == kNoId {
                return false;
            }
            let def = b.instructions[b.temps[v.index as usize].def as usize];
            if def.op != Opcode::Vector {
                return false;
            }
            let op = VectorOp(def.sub);
            *out = Lanes::default();
            if shape_of(op) == VectorShape::Zero {
                return true;
            }
            if shape_of(op) == VectorShape::FromScalar {
                let scalar = Type::scalar(vector_scalar_kind(op));
                let from = def.ops[0];
                if if scalar.is_float() {
                    !from.is(ValueKind::Float) || from.float_kind != scalar.kind()
                } else {
                    !from.is(ValueKind::Integer)
                } {
                    return false;
                }
                out.low = b.literals[from.index as usize].low
                    & if storage_bytes(scalar) == 4 {
                        0xffffffff
                    } else {
                        u64::MAX
                    };
                return true;
            }
            let mut a = Lanes::default();
            let mut b = Lanes::default();
            let picks_lanes = op == VectorOp::Pshufd || op == VectorOp::Shufps;
            if !joins(op)
                || (picks_lanes && !def.ops[2].is(ValueKind::Integer))
                || !self.lanes(def.ops[0], &mut a, depth + 1)
            {
                return false;
            }
            if op == VectorOp::Pshufd {
                let picks = (&body_ref.literals)[def.ops[2].index as usize].low;
                *out = Self::words(
                    a.word((picks & 3) as u32),
                    a.word((picks >> 2 & 3) as u32),
                    a.word((picks >> 4 & 3) as u32),
                    a.word((picks >> 6 & 3) as u32),
                );
                return true;
            }
            if !self.lanes(def.ops[1], &mut b, depth + 1) {
                return false;
            }
            if op == VectorOp::Shufps {
                let picks = (&body_ref.literals)[def.ops[2].index as usize].low;
                *out = Self::words(
                    a.word((picks & 3) as u32),
                    a.word((picks >> 2 & 3) as u32),
                    b.word((picks >> 4 & 3) as u32),
                    b.word((picks >> 6 & 3) as u32),
                );
            } else if op == VectorOp::Punpckldq || op == VectorOp::Unpcklps {
                *out = Self::words(a.word(0), b.word(0), a.word(1), b.word(1));
            } else {
                *out = Lanes {
                    low: a.low,
                    high: b.low,
                };
            }
            true
        }
    }
    fn holds(&self, symbol: SymbolId, value: &Lanes) -> bool {
        let p = self.c.program();
        let s = p.symbols[symbol as usize];
        if s.kind != SymbolKind::GlobalDefinition
            || s.metadata.facts.binding != SBM_INTERNAL
            || s.metadata.facts.storage != GSM_READONLY
        {
            return false;
        }
        let global = p.globals[s.detail as usize];
        if !global.typed
            || global.r#type != Type::object(16, 4)
            || global.init != GlobalInit::Data
            || global.item_count != 2
        {
            return false;
        }
        for k in 0..2 {
            let item = p.data_items[global.first_item.wrapping_add(k) as usize];
            if item.kind != DataItemKind::Scalar
                || item.r#type != Type::scalar(TypeKind::I64)
                || item.constant.kind != ValueKind::Integer
                || item.constant.bits.low != if k == 0 { value.low } else { value.high }
            {
                return false;
            }
        }
        true
    }
    fn global(&mut self, value: &Lanes) -> Result<SymbolId, BadAlloc> {
        let mut spelling = [0u8; 64];
        // snprintf's fixed ASCII hex spelling, without a heap allocation.
        let prefix = b"__vector_literal_";
        spelling[..prefix.len()].copy_from_slice(prefix);
        for (word, at) in [(value.high, prefix.len()), (value.low, prefix.len() + 16)] {
            for k in 0..16 {
                spelling[at + k] = b"0123456789abcdef"[((word >> ((15 - k) * 4)) & 15) as usize];
            }
        }
        let name = self
            .c
            .edit_global_data()
            .intern(&spelling[..prefix.len() + 32])?;
        let known = self.c.program().find_symbol(name);
        if known != kNoId {
            return Ok(if self.holds(known, value) {
                known
            } else {
                kNoId
            });
        }
        let mut data = self.c.edit_global_data();
        let symbol = data.symbol_for(name)?;
        let global = Global {
            typed: true,
            r#type: Type::object(16, 4),
            init: GlobalInit::Data,
            first_item: data.data_len() as u32,
            item_count: 2,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
        };
        for k in 0..2 {
            let mut item = DataItem {
                kind: DataItemKind::Scalar,
                r#type: Type::scalar(TypeKind::I64),
                constant: Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                },
                address: 0,
                amount: 0,
            };
            item.constant.kind = ValueKind::Integer;
            item.constant.float_kind = TypeKind::Void;
            item.constant.bits =
                integer_literal(if k == 0 { value.low } else { value.high } as i64);
            item.address = kNoId;
            data.push_data(item)?;
        }
        data.publish(symbol, &global)?;
        Ok(symbol)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Join {
            block: BlockId,
            prev: InstId,
            inst: InstId,
            value: Lanes,
        }
        let mut found = Vec::new();
        {
            let body_ref = &*self.c.body;
            for bi in 0..body_ref.layout.len() {
                let block = (&body_ref.layout)[bi];
                let mut prev = kNoId;
                let mut i = (&body_ref.blocks)[block as usize].first;
                while i != kNoId {
                    let inst = (&body_ref.instructions)[i as usize];
                    let mut value = Lanes::default();
                    if inst.op == Opcode::Vector
                        && joins(VectorOp(inst.sub))
                        && self.lanes(Value::temp(inst.result), &mut value, 0)
                    {
                        vector::push(
                            &mut found,
                            Join {
                                block,
                                prev,
                                inst: i,
                                value,
                            },
                        )?;
                    }
                    prev = i;
                    i = (&body_ref.instructions)[i as usize].next;
                }
            }
            if found.is_empty() {
                return Ok(false);
            }
            let mut part = Vec::new();
            vector::assign(&mut part, self.c.body.instructions.len(), 0u8)?;
            let mut read = Vec::new();
            vector::assign(&mut read, self.c.body.temps.len(), 0u8)?;
            for join in &found {
                part[join.inst as usize] = 1;
            }
            let body_ref = &*self.c.body;
            for bi in 0..body_ref.layout.len() {
                let block = (&body_ref.layout)[bi];
                let mut i = (&body_ref.blocks)[block as usize].first;
                while i != kNoId {
                    let inst = (&body_ref.instructions)[i as usize];
                    if part[i as usize] == 0 {
                        for_each_operand_const(body_ref, &inst, |v| {
                            if v.is(ValueKind::Temp) {
                                read[v.index as usize] = 1;
                            }
                            Ok::<(), BadAlloc>(())
                        })?;
                    }
                    i = (&body_ref.instructions)[i as usize].next;
                }
            }
            let mut changed = false;
            for join in &found {
                let symbol =
                    if read[(&self.c.body.instructions)[join.inst as usize].result as usize] == 0
                        || (join.value.low | join.value.high) == 0
                    {
                        kNoId
                    } else {
                        self.global(&join.value)?
                    };
                if symbol == kNoId {
                    continue;
                }
                let mut base = make_instruction(Opcode::Addr, (*self.c.body).pointer_type());
                base.ops[0] = Value::symbol(symbol);
                base.location = (&self.c.body.instructions)[join.inst as usize].location;
                let address = append_instruction(&mut self.c.body, base)?;
                let pointer = (*self.c.body).pointer_type();
                let result = append_temp(&mut self.c.body, pointer, address)?;
                (&mut self.c.body.instructions)[address as usize].result = result;
                insert_after(&mut self.c.body, join.block, join.prev, address);
                let inst = (&self.c.body.instructions)[join.inst as usize];
                let mut load = make_instruction(Opcode::Load, inst.r#type);
                load.ops[0] = Value::temp((&self.c.body.instructions)[address as usize].result);
                load.result = inst.result;
                load.next = inst.next;
                load.location = inst.location;
                (&mut self.c.body.instructions)[join.inst as usize] = load;
                changed = true;
            }
            if changed {
                self.c.invalidate_block_of();
            }
            Ok(changed)
        }
    }
}
pub static LOAD_VECTOR_LITERALS: PassFunction = PassFunction {
    run: load_vector_literals,
};
pub fn load_vector_literals(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.costs.floating_literal_loads {
        return Ok(false);
    }
    VectorLiterals::new(context).run()
}
