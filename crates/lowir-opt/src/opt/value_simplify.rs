use super::cfg_cleanup_cpp::{phi_same_for_succ, restore_definition_order};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::function_ir_h::*;
use super::integer_patterns_h::*;
use super::known_integer_h::{known_integer, known_integer_compare, known_integer_differs};
use super::loops_cpp::{locate, locate_offset};
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::packed_loads_h::*;
use super::passes_h::HeldBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::phi_equivalence_h::*;
use super::reader_counts_h::ReaderCounts;
use super::scalar_fold_h::integer_bits;
use super::scalar_fold_h::*;
use super::vector_lanes_h::{lane_bytes_for_read, lane_read};
use super::word_offsets;
use crate::compat::indexed::{DenseSlice, IndexSpace};
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, CppDefault, sequence, vector};
use std::mem::{self, MaybeUninit};

// A retyped load's old reader count is neither one nor none.
const kManyReaders: u32 = 0xffffffff;

fn apart(body: &FunctionBody, a: Value, b: Value, n: i64) -> bool {
    let x = locate(body, a);
    let y = locate(body, b);
    let object = {
        #[inline(always)]
        |v: Value| v.is(ValueKind::Slot) || v.is(ValueKind::Symbol)
    };
    if object(x.root) && object(y.root) && x.root != y.root {
        return true;
    }
    x.known
        && y.known
        && x.root == y.root
        && (x.offset.wrapping_sub(y.offset) >= n || y.offset.wrapping_sub(x.offset) >= n)
}
const kFiniteMark: TempId = 1u32 << 31;
#[repr(C)]
#[derive(Clone, Copy)]
struct OperandKey {
    kind: u8,
    float_kind: u8,
    low: u64,
    high: u64,
}
impl PartialEq for OperandKey {
    fn eq(&self, o: &Self) -> bool {
        self.kind == o.kind
            && self.float_kind == o.float_kind
            && self.low == o.low
            && self.high == o.high
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct ExprKey {
    op: u8,
    sub: u8,
    r#type: u64,
    immediate: u64,
    a: OperandKey,
    b: OperandKey,
    c: OperandKey,
}
impl PartialEq for ExprKey {
    // Reached only on a slot whose stored hash matches: out of line so the
    // probe loop does not load every key field before its first hash test.
    #[inline(never)]
    fn eq(&self, o: &Self) -> bool {
        self.op == o.op
            && self.sub == o.sub
            && self.r#type == o.r#type
            && self.immediate == o.immediate
            && self.a == o.a
            && self.b == o.b
            && self.c == o.c
    }
}
impl CppDefault for ExprKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[derive(Default)]
struct ExprHash;
impl FlatMapHash<ExprKey> for ExprHash {
    #[inline(always)]
    fn hash(&self, k: &ExprKey) -> u64 {
        let kinds = k.op as u64
            | (k.sub as u64) << 8
            | (k.a.kind as u64) << 16
            | (k.b.kind as u64) << 24
            | (k.c.kind as u64) << 32;
        let mut h = kinds.wrapping_mul(0x9e3779b97f4a7c15);
        h ^= k.r#type.wrapping_mul(0xc2b2ae3d27d4eb4f);
        h ^=
            k.a.low
                .wrapping_add(k.immediate.wrapping_mul(31))
                .wrapping_mul(0x165667b19e3779f9);
        h ^= k.b.low.wrapping_mul(0xd6e8feb86659fd93);
        h ^= (k.a.high ^ (k.b.high << 1) ^ (k.c.low << 2)).wrapping_mul(0xff51afd7ed558ccd);
        h ^ (h >> 32)
    }
}
// The dominator walk pushes and pops both undo marks with the block.
// Keep their lifetimes together and reuse the allocation between rounds.
#[derive(Clone, Copy)]
struct DomFrame {
    block: BlockId,
    next_child: u32,
    nonzero_mark: usize,
    equal_mark: usize,
    bound_mark: usize,
}

// The reference members retain raw owner identities. Instruction parameters
// that can be edited are IDs: reacquire the slot for each write, and keep only
// Copy snapshots across nested demands and vector growth.
struct Simplifier<'a, 'ctx> {
    phi_comparison: PhiComparison,
    c: &'a mut FunctionContext<'ctx>,
    changed: bool,
    current_block: BlockId,
    repl: Vec<Value>,
    has_replacements: bool,
    has_literal_callees: bool,
    uses: Vec<u32>,
    readers: ReaderCounts,
    edited: bool,
    walked: Vec<u8>,
    table: FlatMap<ExprKey, Available, ExprHash>,
    phi_heads: FlatMap<u64, Chain, SignatureHash>,
    phi_chain: Vec<(InstId, u32)>,
    ordinal: Vec<u32>,
    first_opener: Vec<u32>,
    handler_reached: Vec<u8>,
    nonzero: Vec<u8>,
    finite: Vec<u8>,
    nonzero_undo: Vec<TempId>,
    equal: Vec<Value>,
    equal_count: u32,
    equal_undo: Vec<TempId>,
    /// What the edges into the current block prove integers at most, the
    /// innermost last.
    bounds: Vec<(TempId, u64)>,
    frames: Vec<DomFrame>,
    returned_powers: [ReturnedPower; 16],
    returned_power_count: u32,
}
struct BitsQuery<'a, 'i, 't> {
    body: &'a FunctionBody,
    program: &'a Program,
    insts: IndexSpace<'i>,
    temps: IndexSpace<'t>,
    instructions: DenseSlice<'i, 'a, Instruction>,
    temp_slice: DenseSlice<'t, 'a, Temp>,
}
impl<'a, 'i, 't> BitsQuery<'a, 'i, 't> {
    #[inline(always)]
    fn producer(&self, v: Value) -> Option<&'a Instruction> {
        if v.is(ValueKind::Temp) && v.index >= self.body.parameter_count {
            let tid = self.temps.get(v.index)?;
            let def = self.insts.next_link(self.temp_slice[tid].def)?;
            Some(self.instructions.get_ref(def))
        } else {
            None
        }
    }
    fn function_address(&self, mut v: Value) -> bool {
        if super::target_model_h::is_wasm(self.program.target) {
            return false;
        }
        for _step in 0..4 {
            if !v.is(ValueKind::Temp) {
                break;
            }
            let Some(def) = self.producer(v) else {
                return false;
            };
            if !(def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer())) {
                return false;
            }
            v = def.ops[0];
        }
        v.is(ValueKind::Symbol) && is_function_kind(self.program.symbols[v.index as usize].kind)
    }
    fn eval(&self, v: Value, r#type: Type, depth: u32) -> u64 {
        let width = if r#type.is_integer() {
            super::lowir_types_h::integer_bits(r#type.kind())
        } else {
            (8 * storage_bytes(r#type)) as u32
        };
        let all = if width >= 64 {
            u64::MAX
        } else {
            (1u64 << width).wrapping_sub(1)
        };
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if literal_constant(self.body, v, &mut c) {
            return if integer_bits(r#type, &{ c }, &mut bits) {
                bits.low & all
            } else {
                all
            };
        }
        if depth >= 6 || !r#type.is_integer() || r#type.kind() == TypeKind::I128 {
            return all;
        }
        let Some(def) = self.producer(v) else {
            return all;
        };
        if def.op == Opcode::Compare
            || (def.op == Opcode::Unary && UnaryOp(def.sub) == UnaryOp::Not)
        {
            return 1;
        }
        if def.r#type != r#type {
            return all;
        }
        if def.op == Opcode::Unary {
            let uop = UnaryOp(def.sub);
            if matches!(
                uop,
                UnaryOp::CountTrailingZeros | UnaryOp::CountLeadingZeros | UnaryOp::CountOnes
            ) && (width == 32 || width == 64)
            {
                let mut max_val = if uop == UnaryOp::CountOnes {
                    u64::from(width)
                } else {
                    u64::from(width - 1)
                };
                if uop != UnaryOp::CountOnes
                    && let Some(src) = self.producer(def.ops[0])
                    && src.op == Opcode::Binary
                    && BinaryOp(src.sub) == BinaryOp::Or
                    && src.r#type == r#type
                {
                    let mut oc = c;
                    let mut ob = bits;
                    for arm in [src.ops[0], src.ops[1]] {
                        if literal_constant(self.body, arm, &mut oc)
                            && integer_bits(r#type, &oc, &mut ob)
                        {
                            let k = ob.low & all;
                            if k != 0 {
                                let bound = if uop == UnaryOp::CountTrailingZeros {
                                    u64::from(k.trailing_zeros())
                                } else {
                                    u64::from(k.leading_zeros() - (64 - width))
                                };
                                max_val = max_val.min(bound);
                            }
                        }
                    }
                }
                return if max_val == 0 {
                    0
                } else {
                    (u64::MAX >> max_val.leading_zeros()) & all
                };
            }
        }
        if def.op == Opcode::Select {
            let yes = self.eval(def.ops[1], r#type, depth.wrapping_add(1));
            let no = if def.ops[0] == def.ops[2] {
                0
            } else {
                self.eval(def.ops[2], r#type, depth.wrapping_add(1))
            };
            return yes | no;
        }
        if def.op == Opcode::Copy
            && def.ops[0].is(ValueKind::Temp)
            && let Some(tid) = self.temps.get(def.ops[0].index)
        {
            let from = self.temp_slice[tid].r#type;
            if from.is_integer() && storage_bytes(from) == storage_bytes(r#type) {
                return self.eval(def.ops[0], from, depth + 1);
            }
        }
        if def.op == Opcode::Copy && width == 64 && self.function_address(def.ops[0]) {
            return all & !1u64;
        }
        if def.op == Opcode::Vector {
            let op = VectorOp(def.sub);
            if shape_of(op) == VectorShape::Mask {
                return (if op == VectorOp::Movmskps {
                    15
                } else if op == VectorOp::Movmskpd {
                    3
                } else {
                    65535
                }) & all;
            }
            if shape_of(op) == VectorShape::Test {
                return 1 & all;
            }
        }
        if def.op == Opcode::Convert {
            let convert = ConvertOp(def.sub);
            let from = convert_source_type(def);
            if !matches!(
                convert,
                ConvertOp::ZExt | ConvertOp::SExt | ConvertOp::Trunc
            ) || !from.is_integer()
                || from.kind() == TypeKind::I128
            {
                return all;
            }
            let bits_from = self.eval(def.ops[0], from, depth.wrapping_add(1));
            let sign = 1u64 << (super::lowir_types_h::integer_bits(from.kind()) - 1);
            return if convert == ConvertOp::SExt && bits_from & sign != 0 {
                all
            } else {
                bits_from & all
            };
        }
        if def.op != Opcode::Binary {
            return all;
        }
        let op = BinaryOp(def.sub);
        if op == BinaryOp::Add {
            let a = self.eval(def.ops[0], r#type, depth.wrapping_add(1));
            let b = self.eval(def.ops[1], r#type, depth.wrapping_add(1));
            if b > all.wrapping_sub(a) {
                return all;
            }
            let limit = a.wrapping_add(b);
            return if limit == 0 {
                0
            } else {
                u64::MAX >> limit.leading_zeros()
            };
        }
        if op == BinaryOp::And {
            let a = self.eval(def.ops[0], r#type, depth.wrapping_add(1));
            let b = self.eval(def.ops[1], r#type, depth.wrapping_add(1));
            return a & b;
        }
        if matches!(op, BinaryOp::Or | BinaryOp::Xor) {
            let a = self.eval(def.ops[0], r#type, depth.wrapping_add(1));
            let b = self.eval(def.ops[1], r#type, depth.wrapping_add(1));
            return a | b;
        }
        if matches!(op, BinaryOp::Shl | BinaryOp::UShr)
            && literal_constant(self.body, def.ops[1], &mut c)
            && integer_bits(r#type, &{ c }, &mut bits)
            && bits.high == 0
            && bits.low < width as u64
        {
            let from = self.eval(def.ops[0], r#type, depth.wrapping_add(1));
            return (if op == BinaryOp::Shl {
                from.wrapping_shl(bits.low as u32)
            } else {
                from.wrapping_shr(bits.low as u32)
            }) & all;
        }
        if matches!(op, BinaryOp::UMod | BinaryOp::Mod)
            && literal_constant(self.body, def.ops[1], &mut c)
            && integer_bits(r#type, &c, &mut bits)
            && bits.high == 0
            && bits.low != 0
            && (bits.low & (all ^ (all >> 1))) == 0
            && (op == BinaryOp::UMod
                || (self.eval(def.ops[0], r#type, depth.wrapping_add(1)) & (all ^ (all >> 1))) == 0)
        {
            let mut mask = bits.low.wrapping_sub(1);
            if op == BinaryOp::UMod {
                let from = self.eval(def.ops[0], r#type, depth.wrapping_add(1));
                mask = mask.min(from);
            }
            let mut shift = 1u32;
            while shift < 64 {
                mask |= mask >> shift;
                shift *= 2;
            }
            return mask;
        }
        if matches!(op, BinaryOp::UDiv | BinaryOp::Div)
            && literal_constant(self.body, def.ops[1], &mut c)
            && integer_bits(r#type, &c, &mut bits)
            && bits.high == 0
            && bits.low != 0
            && (op == BinaryOp::UDiv || (bits.low & (all ^ (all >> 1))) == 0)
        {
            let from = self.eval(def.ops[0], r#type, depth.wrapping_add(1));
            if op == BinaryOp::UDiv || (from & (all ^ (all >> 1))) == 0 {
                let limit = from / bits.low;
                return if limit == 0 {
                    0
                } else {
                    (u64::MAX >> limit.leading_zeros()) & all
                };
            }
        }
        if op == BinaryOp::Mul
            && literal_constant(self.body, def.ops[1], &mut c)
            && integer_bits(r#type, &c, &mut bits)
            && bits.high == 0
        {
            let from = self.eval(def.ops[0], r#type, depth.wrapping_add(1));
            let prod = u128::from(from) * u128::from(bits.low);
            if prod <= u128::from(all) {
                let limit = prod as u64;
                return if limit == 0 {
                    0
                } else {
                    (u64::MAX >> limit.leading_zeros()) & all
                };
            }
        }
        all
    }
}
#[derive(Clone, Copy)]
struct ReturnedPower {
    symbol: SymbolId,
    bits: u64,
}
// Borrow the original owner's scratch fields separately from uses and IR.
// This temporary facade neither initializes nor resets persistent state.
struct SimplifierFacts<'a> {
    repl: &'a mut [Value],
    returned_powers: &'a mut [ReturnedPower; 16],
    returned_power_count: &'a mut u32,
    program: &'a Program,
    symbol: SymbolId,
}
impl IntegerPatternFacts for SimplifierFacts<'_> {
    fn resolve(&mut self, v: Value) -> Value {
        Simplifier::resolve_replacements(self.repl, v)
    }
    fn possible_bits(&mut self, body: &FunctionBody, v: Value, t: Type, depth: u32) -> u64 {
        Simplifier::possible_bits_from(body, self.program, v, t, depth)
    }
    fn returned_power_bits(&mut self, symbol: SymbolId, r#type: Type) -> u64 {
        if symbol == self.symbol {
            return 0;
        }
        // The current body, which the caller is editing, was excluded just
        // above; other callee bodies and metadata are only read.
        let program = self.program;
        {
            let callee = &program.symbols[symbol as usize];
            if callee.kind != SymbolKind::FunctionDefinition
                || program.signatures[program.functions[callee.detail as usize].signature as usize]
                    .result
                    != r#type
            {
                return 0;
            }
            for i in 0..*self.returned_power_count {
                if self.returned_powers[i as usize].symbol == symbol {
                    return self.returned_powers[i as usize].bits;
                }
            }
            if *self.returned_power_count == 16 {
                return 0;
            }
            let bits = infer_return_power_bits(program, symbol);
            self.returned_powers[*self.returned_power_count as usize] =
                ReturnedPower { symbol, bits };
            *self.returned_power_count += 1;
            bits
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Available {
    temp: TempId,
    block: BlockId,
    ordinal: u32,
}
impl CppDefault for Available {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[derive(Default)]
struct SignatureHash;
impl FlatMapHash<u64> for SignatureHash {
    fn hash(&self, k: &u64) -> u64 {
        k ^ (k >> 29)
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Chain {
    first: u32,
    last: u32,
}
impl CppDefault for Chain {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
struct Pool {
    repl: Vec<Value>,
    equal: Vec<Value>,
    phi_comparison: PhiComparison,
    uses: Vec<u32>,
    ordinal: Vec<u32>,
    first_opener: Vec<u32>,
    table: FlatMap<ExprKey, Available, ExprHash>,
    phi_heads: FlatMap<u64, Chain, SignatureHash>,
    phi_chain: Vec<(InstId, u32)>,
    handler_reached: Vec<u8>,
    nonzero: Vec<u8>,
    finite: Vec<u8>,
    walked: Vec<u8>,
    nonzero_undo: Vec<TempId>,
    equal_undo: Vec<TempId>,
    bounds: Vec<(TempId, u64)>,
    frames: Vec<DomFrame>,
}
impl Default for Pool {
    fn default() -> Self {
        Self {
            repl: Vec::new(),
            equal: Vec::new(),
            uses: Vec::new(),
            ordinal: Vec::new(),
            first_opener: Vec::new(),
            phi_comparison: PhiComparison::default(),
            table: FlatMap::new(),
            phi_heads: FlatMap::new(),
            phi_chain: Vec::new(),
            handler_reached: Vec::new(),
            nonzero: Vec::new(),
            finite: Vec::new(),
            walked: Vec::new(),
            nonzero_undo: Vec::new(),
            equal_undo: Vec::new(),
            bounds: Vec::new(),
            frames: Vec::new(),
        }
    }
}
impl Drop for Pool {
    fn drop(&mut self) {
        drop(mem::take(&mut self.frames));
        drop(mem::take(&mut self.equal_undo));
        drop(mem::take(&mut self.nonzero_undo));
        drop(mem::take(&mut self.walked));
        drop(mem::take(&mut self.finite));
        drop(mem::take(&mut self.nonzero));
        drop(mem::take(&mut self.handler_reached));
        drop(mem::take(&mut self.phi_chain));
        drop(mem::replace(&mut self.phi_heads, FlatMap::new()));
        drop(mem::replace(&mut self.table, FlatMap::new()));
        drop(mem::take(&mut self.first_opener));
        drop(mem::take(&mut self.ordinal));
        drop(mem::take(&mut self.uses));
        drop(mem::take(&mut self.phi_comparison));
        drop(mem::take(&mut self.equal));
        drop(mem::take(&mut self.repl));
    }
}
impl Drop for Simplifier<'_, '_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.frames));
        drop(mem::take(&mut self.equal_undo));
        drop(mem::take(&mut self.equal));
        drop(mem::take(&mut self.nonzero_undo));
        drop(mem::take(&mut self.finite));
        drop(mem::take(&mut self.nonzero));
        drop(mem::take(&mut self.handler_reached));
        drop(mem::take(&mut self.first_opener));
        drop(mem::take(&mut self.ordinal));
        drop(mem::take(&mut self.phi_chain));
        drop(mem::replace(&mut self.phi_heads, FlatMap::new()));
        drop(mem::replace(&mut self.table, FlatMap::new()));
        drop(mem::take(&mut self.walked));
        drop(mem::replace(&mut self.readers, ReaderCounts::new()));
        drop(mem::take(&mut self.uses));
        drop(mem::take(&mut self.repl));
        drop(mem::take(&mut self.phi_comparison));
    }
}
impl HeldBody for Simplifier<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.c.body
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.c.body
    }
}
impl<'a, 'ctx> Simplifier<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            phi_comparison: PhiComparison::default(),
            c: context,
            changed: false,
            current_block: kNoId,
            repl: Vec::new(),
            has_replacements: false,
            has_literal_callees: false,
            uses: Vec::new(),
            readers: ReaderCounts::new(),
            edited: false,
            walked: Vec::new(),
            table: FlatMap::new(),
            phi_heads: FlatMap::new(),
            phi_chain: Vec::new(),
            ordinal: Vec::new(),
            first_opener: Vec::new(),
            handler_reached: Vec::new(),
            nonzero: Vec::new(),
            finite: Vec::new(),
            nonzero_undo: Vec::new(),
            equal: Vec::new(),
            equal_count: 0,
            equal_undo: Vec::new(),
            bounds: Vec::new(),
            frames: Vec::new(),
            returned_powers: [ReturnedPower { symbol: 0, bits: 0 }; 16],
            returned_power_count: 0,
        }
    }
    #[inline(always)]
    fn inst(&self, id: InstId) -> &Instruction {
        Self::inst_in(&self.c.body, id)
    }
    /// inst over the body alone, so that the pass's scratch fields stay
    /// writable while the view is held.
    #[inline(always)]
    fn inst_in(body: &FunctionBody, id: InstId) -> &Instruction {
        body.instructions.get(id as usize).must()
    }
    #[inline(always)]
    fn inst_mut(&mut self, id: InstId) -> &mut Instruction {
        self.c.body.instructions.get_mut(id as usize).must()
    }
    fn replace_parts(
        repl: &mut [Value],
        readers: &mut ReaderCounts,
        has_replacements: &mut bool,
        uses: &mut [u32],
        temp: TempId,
        mut value: Value,
        own: u32,
    ) -> Result<(), BadAlloc> {
        *repl.get_mut(temp as usize).must() = value;
        readers.replaced(temp)?;
        *has_replacements = true;
        if value.is(ValueKind::Temp) {
            value = Self::resolve_replacements(repl, value);
        }
        if !value.is(ValueKind::Temp) {
            return Ok(());
        }
        let to = value.index as usize;
        if to >= uses.len() || uses[to] == kManyReaders {
            return Ok(());
        }
        let moved = uses.get(temp as usize).copied().unwrap_or(1);
        let dst = &mut uses[to];
        *dst = if moved == kManyReaders {
            kManyReaders
        } else {
            (*dst).wrapping_add(moved).wrapping_sub(own.min(*dst))
        };
        Ok(())
    }
    #[inline(always)]
    fn replace(&mut self, temp: TempId, value: Value, own: u32) -> Result<(), BadAlloc> {
        Self::replace_parts(
            &mut self.repl,
            &mut self.readers,
            &mut self.has_replacements,
            &mut self.uses,
            temp,
            value,
            own,
        )
    }
    fn grow_facts(&mut self) -> Result<(), BadAlloc> {
        // Each fallible resize publishes in the frozen order, without rollback.
        vector::resize(&mut self.repl, self.c.body.temps.len(), Value::none())?;
        vector::resize(&mut self.uses, self.c.body.temps.len(), 0)?;
        vector::resize(&mut self.nonzero, self.c.body.temps.len(), 0)?;
        vector::resize(&mut self.equal, self.c.body.temps.len(), Value::none())?;
        vector::resize(&mut self.ordinal, self.c.body.instructions.len(), 0)?;
        Ok(())
    }
    fn edited(&self) -> bool {
        self.edited
    }
    fn literal(&mut self, c: Constant) -> Result<Value, BadAlloc> {
        literal_value(self.body_mut(), c.kind, c.float_kind, c.bits)
    }
    #[inline(always)]
    fn producer(&self, v: Value) -> Option<Instruction> {
        self.producer_view(v).copied()
    }
    /// A copied producer for the callers that do not retain a view.
    fn checked_producer(&self, v: Value) -> Option<Instruction> {
        let body = self.body();
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return None;
        }
        let def = body.temps.get(v.index as usize)?.def;
        if def == kNoId {
            return None;
        }
        body.instructions.get(def as usize).copied()
    }
    /// Borrow the defining instruction after the original Temp and sentinel guards.
    #[inline(always)]
    fn producer_view(&self, v: Value) -> Option<&Instruction> {
        Self::producer_view_in(self.body(), v)
    }
    #[inline(always)]
    fn producer_view_in(body: &FunctionBody, v: Value) -> Option<&Instruction> {
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return None;
        }
        let def = body.temps.get(v.index as usize)?.def;
        if def == kNoId {
            return None;
        }
        body.instructions.get(def as usize)
    }
    const kObjectSteps: u32 = 4;
    fn object_step(inst: &Instruction) -> bool {
        inst.op == Opcode::Index
            && inst.ops[0].is(ValueKind::Temp)
            && (inst.index_bounds() == IndexBounds::InBounds || inst.ops[1].is(ValueKind::Integer))
    }
    /// mark_object over the fields it uses: the body is only read, so the
    /// walk keeps its view of the current instruction across the call.
    fn mark_object_in(
        body: &FunctionBody,
        nonzero: &mut [u8],
        nonzero_undo: &mut Vec<TempId>,
        mut pointer: Value,
    ) -> Result<(), BadAlloc> {
        let mut depth = 0;
        while depth < Self::kObjectSteps && pointer.is(ValueKind::Temp) {
            let known = &mut nonzero[pointer.index as usize];
            if *known == 0 {
                *known = 1;
                vector::push(nonzero_undo, pointer.index)?;
            }
            let Some(def) = Self::producer_view_in(body, pointer) else {
                return Ok(());
            };
            if !(Self::object_step(def)
                || (def.op == Opcode::Copy
                    && def.r#type.is_pointer()
                    && def.ops[0].is(ValueKind::Temp)
                    && body.temps[def.ops[0].index as usize].r#type.is_pointer()))
            {
                return Ok(());
            }
            pointer = def.ops[0];
            depth += 1;
        }
        Ok(())
    }
    fn known_nonzero(&self, mut v: Value) -> bool {
        for _depth in 0..Self::kObjectSteps {
            if v.is(ValueKind::Temp)
                && (v.index as usize) < self.nonzero.len()
                && self.nonzero[v.index as usize] != 0
            {
                return true;
            }
            if v.is(ValueKind::Temp) && v.index < self.body().parameter_count {
                let p = self.c.program();
                let entry = &p.signatures[p.functions
                    [p.symbols[self.c.symbol as usize].detail as usize]
                    .signature as usize];
                if v.index < entry.parameter_count
                    && p.parameters[entry.first_parameter as usize + v.index as usize]
                        .metadata
                        .object_bytes
                        != 0
                {
                    return true;
                }
            }
            let call = self.producer_view(v);
            if let Some(call) = call {
                if call.op == Opcode::Copy && call.flags & IF_NONNULL.0 != 0 {
                    return true;
                }
                if call.op == Opcode::Addr {
                    return call.ops[0].is(ValueKind::Slot)
                        || (call.ops[0].is(ValueKind::Symbol)
                            && matches!(
                                self.c.program().symbols[call.ops[0].index as usize].kind,
                                SymbolKind::GlobalDefinition | SymbolKind::FunctionDefinition
                            ));
                }
                if Self::object_step(call) {
                    v = call.ops[0];
                    continue;
                }
                if call.op == Opcode::Convert
                    && matches!(ConvertOp(call.sub), ConvertOp::ZExt | ConvertOp::SExt)
                    && call.r#type.is_integer()
                    && convert_source_type(call).is_integer()
                {
                    v = call.ops[0];
                    continue;
                }
                if call.op == Opcode::Copy
                    && (call.r#type.is_integer() || call.r#type.is_pointer())
                    && call.ops[0].is(ValueKind::Temp)
                    && (call.ops[0].index as usize) < self.body().temps.len()
                {
                    let src_ty = self.body().temps[call.ops[0].index as usize].r#type;
                    if (src_ty.is_integer() || src_ty.is_pointer())
                        && storage_bytes(src_ty) == storage_bytes(call.r#type)
                    {
                        v = call.ops[0];
                        continue;
                    }
                }
                if call.op != Opcode::Call || !call.r#type.is_pointer() {
                    return false;
                }
                return self
                    .c
                    .program()
                    .call_signature(call)
                    .is_some_and(|signature| {
                        signature.boundary.returns == super::ir_symbol_model_h::CRM_NONNULL
                    });
            }
            return false;
        }
        false
    }
    fn exchange(&mut self, pool: &mut Pool) {
        mem::swap(&mut self.phi_comparison, &mut pool.phi_comparison);
        vector::swap(&mut self.repl, &mut pool.repl);
        vector::swap(&mut self.equal, &mut pool.equal);
        vector::swap(&mut self.uses, &mut pool.uses);
        vector::swap(&mut self.ordinal, &mut pool.ordinal);
        vector::swap(&mut self.first_opener, &mut pool.first_opener);
        self.table.swap(&mut pool.table);
        self.phi_heads.swap(&mut pool.phi_heads);
        vector::swap(&mut self.phi_chain, &mut pool.phi_chain);
        vector::swap(&mut self.handler_reached, &mut pool.handler_reached);
        vector::swap(&mut self.nonzero, &mut pool.nonzero);
        vector::swap(&mut self.finite, &mut pool.finite);
        vector::swap(&mut self.walked, &mut pool.walked);
        vector::swap(&mut self.nonzero_undo, &mut pool.nonzero_undo);
        vector::swap(&mut self.equal_undo, &mut pool.equal_undo);
        vector::swap(&mut self.bounds, &mut pool.bounds);
        vector::swap(&mut self.frames, &mut pool.frames);
    }
    fn mark_finite(&mut self, v: Value) -> Result<(), BadAlloc> {
        if v.is(ValueKind::Temp)
            && (v.index as usize) < self.finite.len()
            && self.finite[v.index as usize] == 0
        {
            self.finite[v.index as usize] = 1;
            crate::compat::cpp_try!(vector::push(&mut self.nonzero_undo, v.index | kFiniteMark,));
        }
        Ok(())
    }
    fn finite(&self, v: Value) -> bool {
        if v.is(ValueKind::Float) {
            let bits = self.body().literals[v.index as usize].low;
            return if v.float_kind == TypeKind::F32 {
                ((bits >> 23) & 0xff) != 0xff
            } else {
                ((bits >> 52) & 0x7ff) != 0x7ff
            };
        }
        if !v.is(ValueKind::Temp) {
            return false;
        }
        if (v.index as usize) < self.finite.len() && self.finite[v.index as usize] != 0 {
            return true;
        }
        let Some(def) = self.checked_producer(v) else {
            return false;
        };
        if def.op != Opcode::Convert {
            return false;
        }
        let op = ConvertOp(def.sub);
        (op == ConvertOp::SIToFP || op == ConvertOp::UIToFP)
            && convert_source_type(&def).kind() != TypeKind::I128
    }
    fn not_nan(&self, v: Value) -> bool {
        if self.finite(v) {
            return true;
        }
        let Some(def) = self.checked_producer(v) else {
            return false;
        };
        if def.op != Opcode::Binary || !def.r#type.is_float() {
            return false;
        }
        let op = BinaryOp(def.sub);
        (op == BinaryOp::Add || op == BinaryOp::Sub || op == BinaryOp::Mul)
            && self.finite(def.ops[0])
            && self.finite(def.ops[1])
    }

    fn process_block(
        &mut self,
        block: BlockId,
        before_fatal_exit: &mut dyn FnMut(),
    ) -> Result<(), BadAlloc> {
        self.current_block = block;
        let block_idx = block as usize;
        *self.walked.get_mut(block_idx).must() = 1;
        let block_opener = *self.first_opener.get(block_idx).must();
        let mut id = self.c.body.blocks.get(block_idx).must().first;
        if self
            .c
            .body
            .instructions
            .get(id as usize)
            .is_some_and(|inst| inst.op == Opcode::Phi)
        {
            self.process_phis(block)?;
            id = self.c.body.blocks.get(block_idx).must().first;
        }
        let mut prev = kNoId;
        // `inst` views the walked instruction. A view of the body's slot lasts
        // until the next call that may edit the body; every such call that
        // returns here is followed by a fresh view, and the calls between two
        // views only read. After a write-back of an edited copy the view is
        // that copy (`held`), which equals the slot until the next edit.
        while let Some(mut inst) = self.c.body.instructions.get(id as usize) {
            let next = inst.next;
            if inst.op == Opcode::Phi
                && self
                    .repl
                    .get(inst.result as usize)
                    .is_some_and(|v| !v.is(ValueKind::None))
            {
                self.readers.unlink(&mut self.c.body, block, prev, id)?;
                id = next;
                continue;
            }
            // Operand replacement does not change the opcode. A resultless
            // terminator or marker has no expression to simplify. Branches
            // and calls still have their own rewrites, and stores establish
            // nonnull facts even when they have no result.
            let op = inst.op;
            let expression = inst.result != kNoId || matches!(op, Opcode::Call | Opcode::Branch);
            if self.substitute_pending(inst, self.has_replacements || self.equal_count != 0) {
                self.substitute_candidate(id);
            }
            if expression {
                if let Some(resume) = self.simplify_patterns(block, &mut prev, id, next)? {
                    id = resume;
                    continue;
                }
                if self.rewrite_and_fold(block, prev, id, before_fatal_exit)? {
                    id = next;
                    continue;
                }
            } else if !matches!(op, Opcode::Load | Opcode::Store) {
                prev = id;
                id = next;
                continue;
            }
            inst = Self::inst_in(&self.c.body, id);
            let op = inst.op;
            if op == Opcode::Copy
                && inst.flags & IF_NONNULL.0 != 0
                && (block_opener == kNoId || *self.ordinal.get(id as usize).must() < block_opener)
            {
                let ptr = inst.ops[0];
                Self::mark_object_in(&self.c.body, &mut self.nonzero, &mut self.nonzero_undo, ptr)?;
            } else if (op == Opcode::Load || op == Opcode::Store)
                && (block_opener == kNoId || *self.ordinal.get(id as usize).must() < block_opener)
            {
                let ptr = accessed_pointer(
                    &self.c.body,
                    inst.ops[if op == Opcode::Load { 0 } else { 1 }],
                );
                Self::mark_object_in(&self.c.body, &mut self.nonzero, &mut self.nonzero_undo, ptr)?;
            } else if op == Opcode::Binary
                && matches!(BinaryOp(inst.sub), BinaryOp::Mod | BinaryOp::UMod)
                && inst.r#type.kind() != TypeKind::I128
                && inst.result != kNoId
            {
                if self.reuse_quotient(block, &mut prev, id)? {
                    self.changed = true;
                    continue;
                }
                inst = Self::inst_in(&self.c.body, id);
            }
            let wide_extension = inst.op == Opcode::Convert
                && inst.r#type.kind() == TypeKind::I128
                && matches!(ConvertOp(inst.sub), ConvertOp::ZExt | ConvertOp::SExt);
            let reusable = inst.result != kNoId
                && is_pure(inst)
                && inst.op != Opcode::Phi
                && inst.op != Opcode::Const
                && !wide_extension;
            if reusable {
                let result = inst.result;
                let mut key = self.expression_key(inst);
                if inst.op == Opcode::Compare
                    && inst.ops[0].is(ValueKind::Temp)
                    && inst.ops[1].is(ValueKind::Temp)
                    && inst.ops[0].index > inst.ops[1].index
                {
                    mem::swap(&mut key.a, &mut key.b);
                    key.sub = swapped(ComparePredicate(inst.sub)).0;
                }
                let value = Available {
                    temp: result,
                    block,
                    ordinal: if block_opener == kNoId {
                        0
                    } else {
                        *self.ordinal.get(id as usize).must()
                    },
                };
                let Some(found_ref) = self.table.insert_if_absent(&key, &value)? else {
                    prev = id;
                    id = next;
                    continue;
                };
                let dominates = if found_ref.block == block {
                    true
                } else {
                    // The earlier block dominates this one.
                    let cfg = &self.c.cfg;
                    let a = found_ref.block as usize;
                    if let (Some(&a_in), Some(&a_out)) = (cfg.dom_in.get(a), cfg.dom_out.get(a)) {
                        a_in <= *cfg.dom_in.get(block_idx).must()
                            && *cfg.dom_out.get(block_idx).must() <= a_out
                    } else {
                        false
                    }
                };
                if dominates {
                    if *self.handler_reached.get(block_idx).must() != 0 {
                        let opener = if found_ref.block == block {
                            block_opener
                        } else {
                            self.first_opener[found_ref.block as usize]
                        };
                        if opener != kNoId && found_ref.ordinal >= opener {
                            prev = id;
                            id = next;
                            continue;
                        }
                    }
                    let temp = found_ref.temp;
                    self.replace(result, Value::temp(temp), 0)?;
                    self.readers.unlink(&mut self.c.body, block, prev, id)?;
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.c.stats.reused = self.c.stats.reused.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        self.c.stats.reused.pre_increment();
                    }
                    self.changed = true;
                    id = next;
                    continue;
                }
                // A matching expression on another path did not dominate
                // this use. Only this case needs to replace a previous entry.
                *self.table.find_mut(&key).must() = value;
            }
            prev = id;
            id = next;
        }
        Ok(())
    }

    #[inline(always)]
    fn rewrite_and_fold(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
        before_fatal_exit: &mut dyn FnMut(),
    ) -> Result<bool, BadAlloc> {
        let mut inst = Self::inst_in(&self.c.body, id);
        let mut held: Instruction;
        let (mut op, mut sub) = (inst.op, inst.sub);
        if op == Opcode::Compare {
            held = *inst;
            let (ir, uses, mut facts) = self.pattern_parts();
            let result = simplify_integer_compare(ir, uses, &mut facts, &mut held);
            *self.inst_mut(id) = held;
            inst = &held;
            if result? {
                self.changed = true;
            }
            (op, sub) = (inst.op, inst.sub);
        }
        if op == Opcode::Binary && BinaryOp(sub) == BinaryOp::Or {
            held = *inst;
            let (ir, uses, mut facts) = self.pattern_parts();
            let result = simplify_field_step(ir, uses, &mut facts, &mut held);
            *self.inst_mut(id) = held;
            inst = &held;
            if result? {
                self.changed = true;
            }
            op = inst.op;
        }
        let rewritten = match op {
            Opcode::Binary => {
                let ty = inst.r#type;
                let sub_op = BinaryOp(inst.sub);
                let rhs_lit = inst.ops[1].is_literal();
                if ty.is_integer() {
                    // No other sub opcode with a non-literal right operand
                    // reaches a rewrite.
                    if rhs_lit
                        || matches!(
                            sub_op,
                            BinaryOp::Sub
                                | BinaryOp::Div
                                | BinaryOp::UDiv
                                | BinaryOp::And
                                | BinaryOp::UShr
                                | BinaryOp::Mod
                        )
                    {
                        let rewritten = (rhs_lit && self.reassociate(id)?)
                            || (rhs_lit
                                && matches!(
                                    sub_op,
                                    BinaryOp::Div | BinaryOp::UDiv | BinaryOp::Shr | BinaryOp::UShr
                                )
                                && self.undo_scaling(id)?)
                            || (sub_op == BinaryOp::Sub && !rhs_lit && self.cancel_sub(id))
                            || (matches!(sub_op, BinaryOp::Div | BinaryOp::UDiv) && {
                                let mut edit = *Self::inst_in(&self.c.body, id);
                                let result = merge_divisions(&mut self.c.body, &mut edit);
                                *self.inst_mut(id) = edit;
                                result?
                            })
                            || match sub_op {
                                BinaryOp::And => self.mask_or(id),
                                BinaryOp::UShr | BinaryOp::Shl => {
                                    self.packed_part_candidate(id, false)
                                }
                                BinaryOp::Div => {
                                    crate::compat::cpp_try!(self.unsigned_division(id))
                                        || crate::compat::cpp_try!(self.even_product_halved(id))
                                }
                                BinaryOp::Mod => {
                                    crate::compat::cpp_try!(self.unsigned_division(id))
                                }
                                _ => false,
                            };
                        inst = Self::inst_in(&self.c.body, id);
                        rewritten
                    } else {
                        false
                    }
                } else if matches!(ty.kind(), TypeKind::F32 | TypeKind::F64) {
                    let rewritten = cheaper_float_arithmetic(&mut self.c.body, &mut self.uses, id)?;
                    inst = Self::inst_in(&self.c.body, id);
                    rewritten
                } else {
                    false
                }
            }
            Opcode::Convert => {
                let rewritten = crate::compat::cpp_try!(self.narrow_truncation(id)) || {
                    let inst = Self::inst_in(&self.c.body, id);
                    inst.op == Opcode::Convert
                        && ConvertOp(inst.sub) == ConvertOp::Trunc
                        && self.packed_part_candidate(id, true)
                };
                inst = Self::inst_in(&self.c.body, id);
                rewritten
            }
            Opcode::Index => {
                if inst.ops[1].is(ValueKind::Integer) {
                    if word_offsets::wrap(&self.c.body) {
                        word_offsets::sign_offset(&mut self.c.body, id)?;
                    }
                    let rewritten = crate::compat::cpp_try!(self.merge_index_candidate(id));
                    inst = Self::inst_in(&self.c.body, id);
                    rewritten
                } else {
                    false
                }
            }
            Opcode::Compare => {
                let narrowable = inst.r#type.is_integer() && inst.r#type.kind() != TypeKind::I128;
                let narrowed = if narrowable {
                    let narrowed = crate::compat::cpp_try!(self.narrow_compare_candidate(id));
                    inst = Self::inst_in(&self.c.body, id);
                    narrowed
                } else {
                    false
                };
                if narrowed {
                    true
                } else if inst.op == Opcode::Compare {
                    held = *inst;
                    let result = simplify_exact_compare(&mut self.c.body, &mut held);
                    *self.inst_mut(id) = held;
                    inst = &held;
                    result?
                } else {
                    false
                }
            }
            Opcode::Call => {
                if inst.ops[0].is(ValueKind::Symbol) && inst.extra_count == 3 {
                    let rewritten = crate::compat::cpp_try!(self.bulk_call_candidate(id));
                    inst = Self::inst_in(&self.c.body, id);
                    rewritten
                } else {
                    false
                }
            }
            Opcode::Load if inst.flags & IF_VOLATILE.0 == 0 && inst.r#type.is_pointer() => {
                let rewritten = self.readonly_table_address(id, *inst)?;
                inst = Self::inst_in(&self.c.body, id);
                rewritten
            }
            _ => false,
        };
        if rewritten {
            self.changed = true;
        }
        let replacement = if inst.result == kNoId {
            None
        } else {
            let replacement = if let Some(constant) = crate::compat::cpp_try!(self.fold(inst)) {
                Some(crate::compat::cpp_try!(self.literal(constant)))
            } else {
                let mut value = Value::none();
                if crate::compat::cpp_try!(self.identity(id, &mut value, before_fatal_exit)) {
                    Some(value)
                } else {
                    None
                }
            };
            inst = Self::inst_in(&self.c.body, id);
            replacement
        };
        if let Some(value) = replacement {
            let result = inst.result;
            let own = if inst.op == Opcode::Phi {
                0
            } else {
                u32::from(inst.ops[0] == value)
                    + u32::from(inst.ops[1] == value)
                    + u32::from(inst.ops[2] == value)
            };
            self.replace(result, value, own)?;
            self.readers.unlink(&mut self.c.body, block, prev, id)?;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.folded = self.c.stats.folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.folded.pre_increment();
            }
            self.changed = true;
            return Ok(true);
        }

        Ok(false)
    }

    fn zero_vector(&self, value: Value) -> bool {
        use super::ir_symbol_model_h::SBM_INTERNAL;

        let Some(def) = self.producer_view(value) else {
            return false;
        };
        if def.op == Opcode::Vector {
            return VectorOp(def.sub) == VectorOp::Pzero;
        }
        if def.op != Opcode::Load || def.flags & IF_VOLATILE.0 != 0 {
            return false;
        }
        let mut from = def.ops[0];
        if let Some(address) = self.producer_view(from)
            && address.op == Opcode::Addr
        {
            from = address.ops[0];
        }
        if !from.is(ValueKind::Symbol) {
            return false;
        }
        let program = self.c.program();
        let symbol = from.index;
        let entry = &program.symbols[symbol as usize];
        if entry.metadata.facts.binding != SBM_INTERNAL || !constant_contents(program, symbol, None)
        {
            return false;
        }
        let global = &program.globals[entry.detail as usize];
        if storage_bytes(global.r#type) < 16 {
            return false;
        }
        if global.init == GlobalInit::Zero {
            return true;
        }
        if global.init != GlobalInit::Data || global.item_count == 0 {
            return false;
        }
        let first = &program.data_items[global.first_item as usize];
        first.kind == DataItemKind::Zero && first.amount >= 16
    }

    #[inline(always)]
    fn simplify_patterns(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        next: InstId,
    ) -> Result<Option<InstId>, BadAlloc> {
        let mut inst = Self::inst_in(&self.c.body, id);
        if packed_load_candidate(inst) {
            if simplify_packed_load(
                &mut self.c.body,
                &mut self.uses,
                &self.c.block_of,
                block,
                prev,
                id,
            )? {
                self.grow_facts()?;
                self.changed = true;
                return Ok(Some(id));
            }
            inst = Self::inst_in(&self.c.body, id);
        } else {
            match inst.op {
                Opcode::Vector if VectorOp(inst.sub) == VectorOp::Pmovmskb => {
                    // Each lane of 0 > x has the same sign bit as the signed byte x.
                    // Keep the comparison for any users needing the whole lane.
                    if let Some(signs) = self.producer_view(inst.ops[0])
                        && signs.op == Opcode::Vector
                        && VectorOp(signs.sub) == VectorOp::Pcmpgtb
                        && self.zero_vector(signs.ops[0])
                    {
                        let bytes = signs.ops[1];
                        if bytes.is(ValueKind::Temp) {
                            let count = &mut self.uses[bytes.index as usize];
                            *count = count.saturating_add(1);
                        }
                        self.inst_mut(id).ops[0] = bytes;
                        self.changed = true;
                        return Ok(Some(id));
                    }
                }
                Opcode::Select => {
                    let op0 = inst.ops[0];
                    if self.producer_view(op0).is_some_and(|v| v.op == Opcode::Phi) {
                        if self.select_phi(block, *prev, id)? {
                            self.changed = true;
                            return Ok(Some(next));
                        }
                        inst = Self::inst_in(&self.c.body, id);
                    }
                }
                Opcode::Call => {
                    let call = *inst;
                    if (self.c.level >= 2
                        && call.ops[0].is(ValueKind::Symbol)
                        && call.extra_count == 3
                        && call.result != kNoId
                        && crate::compat::cpp_try!(self.equality_memcmp(block, prev, id)))
                        || (self.c.level >= 3
                            && call.ops[0].is(ValueKind::Symbol)
                            && call.extra_count == 3
                            && crate::compat::cpp_try!(self.small_memmove(block, prev, id)))
                        || crate::compat::cpp_try!(super::math_calls_cpp::simplify_math_call(
                            &mut *self.c,
                            block,
                            prev,
                            id,
                            call
                        ))
                    {
                        self.grow_facts()?;
                        self.changed = true;
                        return Ok(Some(id));
                    }
                    inst = Self::inst_in(&self.c.body, id);
                }
                Opcode::Binary => {
                    if matches!(inst.r#type.kind(), TypeKind::U32 | TypeKind::I64)
                        && matches!(
                            BinaryOp(inst.sub),
                            BinaryOp::Mul | BinaryOp::Shl | BinaryOp::UDiv | BinaryOp::UMod
                        )
                    {
                        let (ir, uses, mut facts) = self.pattern_parts();
                        if simplify_integer_arithmetic(ir, uses, &mut facts, block, prev, id)? {
                            self.grow_facts()?;
                            self.changed = true;
                            return Ok(Some(id));
                        }
                        inst = Self::inst_in(&self.c.body, id);
                    }
                }
                Opcode::Branch => {
                    self.simplify_branch(block, prev, id)?;
                    inst = Self::inst_in(&self.c.body, id);
                }
                _ => {}
            }
        }
        if inst.op == Opcode::Binary
            && self.c.level >= 2
            && matches!(BinaryOp(inst.sub), BinaryOp::Or | BinaryOp::And)
            && inst.ops[0].is(ValueKind::Temp)
            && inst.ops[1].is(ValueKind::Temp)
            && self.combine_compare_logic(block, prev, id)?
        {
            self.grow_facts()?;
            self.changed = true;
            return Ok(Some(id));
        }
        inst = Self::inst_in(&self.c.body, id);
        if matches!(inst.op, Opcode::Binary | Opcode::Compare) {
            // canonicalize: the slot is written only where it changes.
            let (swap, canonical_sub) = Self::canonical_form(inst, &self.c.body.literals);
            if swap || canonical_sub != inst.sub {
                let slot = self.inst_mut(id);
                if swap {
                    slot.ops.swap(0, 1);
                }
                slot.sub = canonical_sub;
                inst = Self::inst_in(&self.c.body, id);
            }
        }
        let (op, sub) = (inst.op, inst.sub);
        let pointer_distance = op == Opcode::Binary
            && inst.r#type.kind() == TypeKind::I64
            && BinaryOp(sub) == BinaryOp::Shr
            && inst.flags & IF_EXACT.0 != 0;
        if matches!(op, Opcode::Branch | Opcode::Select | Opcode::Compare)
            && self
                .producer_view(inst.ops[0])
                .is_some_and(|v| v.op == Opcode::Binary && BinaryOp(v.sub) == BinaryOp::And)
            && self.shifted_truth_mask(block, prev, id)?
        {
            self.changed = true;
            return Ok(Some(id));
        }
        if pointer_distance {
            let (ir, _, mut facts) = self.pattern_parts();
            if simplify_pointer_distance(ir, &mut facts, block, prev, id)? {
                self.grow_facts()?;
                self.changed = true;
                return Ok(Some(id));
            }
        }
        let retry = if op == Opcode::Binary && BinaryOp(sub) == BinaryOp::Mul {
            self.affine_constant(block, prev, id)?
        } else if op == Opcode::Select {
            simplify_floor_correction(&mut *self.c, block, prev, id)?
        } else if op == Opcode::Binary
            && BinaryOp(sub) == BinaryOp::And
            && self.inst(id).ops[1].is(ValueKind::Integer)
            && self
                .producer_view(self.inst(id).ops[0])
                .is_some_and(|p| p.op == Opcode::Binary && BinaryOp(p.sub) == BinaryOp::Or)
        {
            self.factor_masked_complements(block, prev, id)?
        } else if op == Opcode::Binary && BinaryOp(sub) == BinaryOp::UShr {
            self.project_or(block, prev, id)? || self.read_nested_field(block, prev, id)?
        } else {
            false
        };
        if retry {
            self.grow_facts()?;
            self.changed = true;
            return Ok(Some(id));
        }

        Ok(None)
    }

    fn merge_diamonds(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let c = &*self.c;
        let body = &*c.body;
        let cfg = &c.cfg;
        let program = c.program();
        let block_of = &c.block_of;
        let repl = &mut self.repl;
        let readers = &mut self.readers;
        let has_replacements = &mut self.has_replacements;
        let uses = &mut self.uses;
        IndexSpace::with2(
            body.blocks.len(),
            body.instructions.len(),
            |blks, insts| -> Result<(), BadAlloc> {
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                for &h1 in &body.layout {
                    let mut first = Diamond::default();
                    let mut second = Diamond::default();
                    if !cfg.reachable(h1)
                        || !diamond_at(body, cfg, h1, &mut first)
                        || !diamond_at(body, cfg, first.merge, &mut second)
                        || first.condition != second.condition
                        || !write_free(program, body, first.on_true)
                        || !write_free(program, body, first.on_false)
                        || !write_free(program, body, first.merge)
                        || !write_free(program, body, second.on_true)
                        || !write_free(program, body, second.on_false)
                        || (phi_count(body, first.merge) as u64)
                            * phi_count(body, second.merge) as u64
                            > kDiamondPairs as u64
                    {
                        continue;
                    }
                    let first_merge = blks.expect(first.merge);
                    let second_merge = blks.expect(second.merge);
                    let quiet = QuietBlocks {
                        block_of,
                        blocks: [
                            first.on_true,
                            first.on_false,
                            first.merge,
                            second.on_true,
                            second.on_false,
                        ],
                    };
                    let mut i = blocks[second_merge].first;
                    while let Some(id2) = insts.next_link(i) {
                        let p2 = &instructions[id2];
                        if p2.op != Opcode::Phi {
                            break;
                        }
                        if !repl.get(p2.result as usize).must().is(ValueKind::None) {
                            i = p2.next;
                            continue;
                        }
                        let t2 = phi_incoming(body, p2, second.on_true);
                        let f2 = phi_incoming(body, p2, second.on_false);
                        let mut matched = None;
                        let mut j = blocks[first_merge].first;
                        while let Some(id1) = insts.next_link(j) {
                            let p1 = &instructions[id1];
                            if p1.op != Opcode::Phi {
                                break;
                            }
                            if p1.r#type != p2.r#type {
                                j = p1.next;
                                continue;
                            }
                            if same_computation(
                                body,
                                phi_incoming(body, p1, first.on_true),
                                t2,
                                4,
                                &quiet,
                            ) && same_computation(
                                body,
                                phi_incoming(body, p1, first.on_false),
                                f2,
                                4,
                                &quiet,
                            ) {
                                matched = Some(p1.result);
                                break;
                            }
                            j = p1.next;
                        }
                        if let Some(earlier) = matched {
                            Self::replace_parts(
                                repl,
                                readers,
                                has_replacements,
                                uses,
                                p2.result,
                                Value::temp(earlier),
                                0,
                            )?;
                            changed = true;
                        }
                        i = p2.next;
                    }
                }
                Ok(())
            },
        )?;
        Ok(changed)
    }
    fn finish(&mut self, full: bool) {
        let any = self.has_replacements || self.equal_count != 0;
        let layout_len = self.c.body.layout.len();
        for k in 0..layout_len {
            let b = *self.c.body.layout.get(k).must();
            let walked = !full && self.walked.get(b as usize).copied().unwrap_or(0) != 0;
            if !any && walked {
                continue;
            }
            let mut i = self.c.body.blocks.get(b as usize).must().first;
            while let Some(inst) = self.c.body.instructions.get(i as usize) {
                let op = inst.op;
                let next = inst.next;
                if walked && op != Opcode::Phi {
                    break;
                }
                if self.substitute_pending(inst, any || op == Opcode::Call) {
                    self.substitute_candidate(i);
                }
                i = next;
            }
        }
    }
    #[inline(always)]
    fn enter(&mut self, block: BlockId) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.frames,
            DomFrame {
                block,
                next_child: 0,
                nonzero_mark: self.nonzero_undo.len(),
                equal_mark: self.equal_undo.len(),
                bound_mark: self.bounds.len(),
            },
        )
    }
    fn run(&mut self, before_fatal_exit: &mut dyn FnMut()) -> Result<bool, BadAlloc> {
        self.returned_power_count = 0;
        crate::compat::cpp_try!(self.c.ensure_cfg());
        self.has_replacements = false;
        self.equal_count = 0;
        crate::compat::cpp_try!(self.table.clear_expected(self.c.body.instructions.len()));
        self.nonzero_undo.clear();
        self.equal_undo.clear();
        self.bounds.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.repl,
            self.c.body.temps.len(),
            Value::none(),
        ));
        self.c.entry_uses_and_blocks(Some(&SIMPLIFY_VALUES), true)?;
        sequence::assign(&mut self.uses, &self.c.uses)?;
        crate::compat::cpp_try!(self.c.ensure_dom());
        if self.c.cfg.rpo.is_empty() {
            return Ok(false);
        }
        self.frames.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.nonzero,
            self.c.body.temps.len(),
            0,
        ));
        crate::compat::cpp_try!(vector::assign(&mut self.finite, self.c.body.temps.len(), 0,));
        crate::compat::cpp_try!(vector::assign(
            &mut self.equal,
            self.c.body.temps.len(),
            Value::none(),
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.walked,
            self.c.body.blocks.len(),
            0,
        ));
        self.index_openers()?;
        let entry = self.c.cfg.rpo[0];
        self.enter(entry)?;
        self.process_block(entry, before_fatal_exit)?;
        while let Some(top) = self.frames.last_mut() {
            let b = top.block;
            let k = top.next_child;
            top.next_child = k.wrapping_add(1);
            let child = self.c.cfg.tree.csr.row_slice(b).get(k as usize).copied();
            if let Some(child) = child {
                self.enter(child)?;
                self.edge_facts(child)?;
                self.process_block(child, before_fatal_exit)?;
                continue;
            }
            let equal_mark = top.equal_mark;
            let nonzero_mark = top.nonzero_mark;
            let bound_mark = top.bound_mark;
            if self.bounds.len() > bound_mark {
                self.bounds.truncate(bound_mark);
            }
            if self.equal_undo.len() > equal_mark {
                let equal = self.equal.as_mut_slice();
                let undo = &self.equal_undo[equal_mark..];
                let popped = undo.len() as u32;
                for &t in undo.iter().rev() {
                    if let Some(slot) = equal.get_mut(t as usize) {
                        *slot = Value::none();
                    }
                }
                self.equal_count = self.equal_count.wrapping_sub(popped);
                self.equal_undo.truncate(equal_mark);
            }
            if self.nonzero_undo.len() > nonzero_mark {
                let nonzero = self.nonzero.as_mut_slice();
                let finite = self.finite.as_mut_slice();
                for &t in self.nonzero_undo[nonzero_mark..].iter().rev() {
                    if t & kFiniteMark != 0 {
                        if let Some(slot) = finite.get_mut((t & !kFiniteMark) as usize) {
                            *slot = 0;
                        }
                    } else if let Some(slot) = nonzero.get_mut(t as usize) {
                        *slot = 0;
                    }
                }
                self.nonzero_undo.truncate(nonzero_mark);
            }
            self.frames.pop();
        }
        self.finish(false);
        if self.c.level >= 3 && self.merge_diamonds()? {
            self.changed = true;
            self.finish(true);
        }
        if self.has_literal_callees {
            self.materialize_callees()?;
        }
        Ok(self.changed)
    }
}

const kDiamondPairs: u32 = 1024;
// How many of the innermost edges a bound is looked for on.
const kBounds: usize = 16;
const kBulkCallBytes: i64 = 128;
const kRegion: u32 = 12;

// Static source scratch is initialized on first demand and destroyed at
// process teardown. Thread-local ManuallyDrop avoids TLS destructor malloc
// and atomic mutex barriers while preserving exact __cxa_atexit teardown.
thread_local! {
    static POOL: std::cell::RefCell<std::mem::ManuallyDrop<Option<Pool>>> =
        const { std::cell::RefCell::new(std::mem::ManuallyDrop::new(None)) };
}
// Called once by the host at process exit, after compiler users have ended;
// the opaque tag is ignored and no compiler owner or borrow survives.
extern "C" fn drop_pool(_: *mut std::ffi::c_void) {
    POOL.with(|cell| drop(cell.borrow_mut().take()));
}
pub static SIMPLIFY_VALUES: PassFunction = PassFunction {
    run: simplify_values,
};
// Match a high-bit test selecting a biased payload or zero. Late
// select formation uses the same test to avoid a full simplification
// pass on callers with unrelated selects.
pub(crate) fn tagged_payload(
    body: &FunctionBody,
    select: &Instruction,
) -> Option<(Value, u64, u64)> {
    let t = select.r#type;
    if select.op != Opcode::Select || !select.ops[2].is(ValueKind::Integer) {
        return None;
    }
    let width = super::lowir_types_h::integer_bits(t.kind());
    if !matches!(width, 32 | 64) {
        return None;
    }
    let sign = 1u64 << (width - 1);
    let all = sign | (sign - 1);
    let literal = |v: Value| body.literals[v.index as usize].low & all;
    if literal(select.ops[2]) != 0 {
        return None;
    }
    let binary = |v, op: BinaryOp| {
        let def = Simplifier::producer_view_in(body, v)?;
        if def.op != Opcode::Binary
            || def.sub != op.0
            || def.r#type != t
            || def.flags != 0
            || !def.ops[1].is(ValueKind::Integer)
        {
            return None;
        }
        Some((def.ops[0], literal(def.ops[1])))
    };
    let (x, mask) = binary(select.ops[0], BinaryOp::And)?;
    if mask != sign {
        return None;
    }
    let (payload, bias) = binary(select.ops[1], BinaryOp::Add)?;
    let (base, kept) = binary(payload, BinaryOp::And)?;
    if x != base || kept != sign - 1 {
        return None;
    }
    // On the selected arm clearing the high bit subtracts exactly
    // that bit. Absorb it into the wrapping addition.
    Some((x, u64::from(width - 1), bias ^ sign))
}

pub fn simplify_values(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let pre_changed = if context.level >= 3 && context.body.layout.len() > 1 {
        crate::compat::cpp_try!(split_packed_phis(context))
    } else {
        false
    };
    POOL.with(|cell| {
        let mut pool = cell.borrow_mut();
        if pool.is_none() {
            **pool = Some(Pool::default());
            crate::compat::static_destructors::register(drop_pool, 0);
        }
        let mut pool = Some(pool);
        let mut simplifier = Simplifier::new(context);
        simplifier.exchange(pool.as_mut().must().as_mut().must());
        // C++ exits inside the reader verifier without unwinding the active
        // walk. Release the Rust RefCell borrow ahead of host static destruction
        // while keeping the pass-local scratch in the active Simplifier.
        let changed = simplifier.run(&mut || drop(pool.take()))? || pre_changed;
        simplifier.exchange(pool.as_mut().must().as_mut().must());
        // The simplifier lives until the end of the function, as the source's
        // local does; the context is reached through its loan meanwhile.
        if !changed && simplifier.edited() {
            simplifier.c.invalidate_uses();
        }
        if changed {
            crate::compat::cpp_try!(restore_definition_order(simplifier.c));
        }
        Ok(changed)
    })
}

#[path = "value_simplify/bounds.rs"]
mod bounds;
#[path = "value_simplify/canonicalization.rs"]
mod canonicalization;
#[path = "value_simplify/identities.rs"]
mod identities;
#[path = "value_simplify/replacements.rs"]
mod replacements;
#[path = "value_simplify/walks.rs"]
mod walks;
