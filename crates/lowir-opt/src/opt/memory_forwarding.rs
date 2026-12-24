use super::flat_map_h::FlatMapHash;
use super::function_ir_h::*;
use super::ir_symbol_model_h::SBM_INTERNAL;
use super::loops_cpp::{address_object, strided_address, strided_apart};
use super::loops_h::Strided;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_model_h::{CAM_FIXED, CFXM_READNONE, CRM_NORETURN, PPM_DIRECT};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::*;
use super::lowir_records_h::convert_source_type;
use super::lowir_types_h::*;
use super::passes_h::{ContextBody, FunctionContext, PassFunction};
use super::scalar_fold_cpp::normalize_integer;
use super::target_model_h::{is_aarch64, is_darwin};
use crate::compat::indexed::{
    DenseSlice, DenseSliceMut, IndexSpace, OptIdx, OwnedLiveMap, ValidIdx,
};
use crate::compat::{BadAlloc, CppDefault, sequence, vector};
use std::mem::{self, MaybeUninit};

// Address facts invariant: every fact this pass builds names its object by
// the operand it came from (facts_of, the stored address table, or a Slot
// operand's id in the slot queries), so a fact whose base is Slot carries a
// slot id of the body being forwarded, and one whose base is Temp a temp id
// (dense body).
#[derive(Clone, Copy)]
struct AddressFacts {
    base: ValueKind,
    index: u32,
    offset: i64,
}
impl Default for AddressFacts {
    fn default() -> Self {
        Self {
            base: ValueKind::None,
            index: 0,
            offset: 0,
        }
    }
}
#[derive(Clone, Copy)]
struct Key {
    kind: ValueKind,
    index: u32,
    offset: i64,
    r#type: u64,
}
impl PartialEq for Key {
    fn eq(&self, o: &Self) -> bool {
        self.kind == o.kind
            && self.index == o.index
            && self.offset == o.offset
            && self.r#type == o.r#type
    }
}
impl CppDefault for Key {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[derive(Default)]
struct KeyHash;
impl FlatMapHash<Key> for KeyHash {
    fn hash(&self, k: &Key) -> u64 {
        (k.index as u64).wrapping_mul(0x9e3779b97f4a7c15)
            ^ ((k.kind.0 as u64) << 3)
            ^ k.r#type.wrapping_mul(0x100000001b3)
            ^ (k.offset as u64).wrapping_mul(0x2545f4914f6cdd1d)
    }
}
#[derive(Clone, Copy)]
struct Known {
    value: Value,
    generation: u32,
    typed: bool,
    written: bool,
    /// How many loops begin on the dominator path to where it became known.
    loops: u16,
    r#type: Type,
    at: AddressFacts,
    bytes: u64,
}
fn stores_zero(body: &FunctionBody, store: &Instruction) -> bool {
    let v = store.ops[0];
    if !(store.r#type.is_pointer()
        || (store.r#type.is_integer() && store.r#type.kind() != TypeKind::I128))
        || !v.is(ValueKind::Integer)
    {
        return false;
    }
    body.literals
        .get(v.index as usize)
        .is_some_and(|lit| lit.low == 0 && lit.high == 0)
}
#[inline(always)]
fn cfg_dominates(cfg: &Cfg, a: BlockId, b: BlockId) -> bool {
    cfg.dom_in
        .get(a as usize)
        .zip(cfg.dom_in.get(b as usize))
        .zip(cfg.dom_out.get(a as usize).zip(cfg.dom_out.get(b as usize)))
        .is_some_and(|((&a_in, &b_in), (&a_out, &b_out))| a_in <= b_in && b_out <= a_out)
}
/// Whether `inst` may write memory a load reads. The marks where an
/// exception region begins and ends write none.
fn writes_memory(program: &Program, inst: &Instruction) -> bool {
    !matches!(inst.op, Opcode::EhTry | Opcode::EhCleanup | Opcode::EhEnd)
        && may_write_memory(program, inst)
}
fn typed_apart(typed_a: bool, a: Type, typed_b: bool, b: Type) -> bool {
    typed_a && typed_b && typed_types_apart(a, b)
}
#[derive(Clone, Copy)]
struct ZeroRange {
    base: AddressFacts,
    start: i64,
    end: i64,
}
fn same_width_twin(t: Type, pointer: Type) -> Type {
    match t.kind() {
        TypeKind::I8 => Type::scalar(TypeKind::U8),
        TypeKind::U8 => Type::scalar(TypeKind::I8),
        TypeKind::I16 => Type::scalar(TypeKind::U16),
        TypeKind::U16 => Type::scalar(TypeKind::I16),
        TypeKind::I32 => Type::scalar(TypeKind::U32),
        TypeKind::U32 => Type::scalar(TypeKind::I32),
        TypeKind::I64 => {
            if pointer.pointer_bytes() == 8 {
                pointer
            } else {
                t
            }
        }
        TypeKind::Ptr => Type::scalar(if pointer.pointer_bytes() == 4 {
            TypeKind::I32
        } else {
            TypeKind::I64
        }),
        _ => t,
    }
}
fn type_key(t: Type) -> u64 {
    t.0
}
#[derive(Clone, Copy)]
struct MovedPart {
    offset: u64,
    r#type: Type,
    value: Value,
    written: bool,
    /// No loop begins between where the part became known and here.
    recent: bool,
}
#[derive(Clone, Copy)]
struct Fact {
    key: Key,
    known: Known,
}
// Retain reference identities as raw observers. Every projection is temporary;
// context demands may replace cfg, and graph appends may relocate instructions.
#[derive(Clone, Copy)]
struct EdgeLoad {
    pred: BlockId,
    join: BlockId,
    inst: InstId,
}
#[derive(Clone, Copy)]
struct RepeatedCall {
    hash: u64,
    epoch: u64,
    signature: SignatureId,
    r#type: Type,
    arguments: u32,
    operands: [Value; 5],
    result: TempId,
}
impl Default for RepeatedCall {
    fn default() -> Self {
        Self {
            hash: 0,
            epoch: 0,
            signature: 0,
            r#type: Type::scalar(TypeKind::Void),
            arguments: 0,
            operands: [Value::none(); 5],
            result: kNoId,
        }
    }
}
enum LoadAction {
    Retained,
    Copied,
    Removed,
    Moved(InstId),
}
struct MemoryForwarding<'a, 'ctx> {
    // Use Rust field destruction to release scratch in the original order.
    uses: Vec<u32>,
    arm_mark: Vec<u32>,
    arms: Vec<BlockId>,
    store_blocks: Vec<BlockId>,
    // The context lends the body (c.body) and the graph (c.cfg); the source's
    // cached cfg pointer is reached through it.
    c: &'a mut FunctionContext<'ctx>,
    repl: Vec<Value>,
    saved_zeros: Vec<ZeroRange>,
    result_bytes: u64,
    noalias_params: NoaliasParams,
    errno_name: NameId,
    darwin_errno_name: NameId,
    zeros_scratch: Vec<ZeroRange>,
    zeros: Vec<ZeroRange>,
    any_passed: bool,
    calls: [RepeatedCall; 16],
    call_count: usize,
    call_next: usize,
    call_epoch: u64,
    call_has_reads: bool,
    result_escape_checked: bool,
    result_escaped: bool,
    store: OwnedLiveMap<Key, Fact, Known, KeyHash>,
    allocation_left: Vec<u8>,
    allocation: Vec<TempId>,
    self_stores: Vec<(BlockId, InstId)>,
    passed: Vec<u8>,
    opened: Vec<SymbolId>,
    escaped: Vec<u8>,
    // One entry per temp once a slot is indexed by a value, else empty: the
    // slot (id + 1) a pointer was made from by such an index, or 0.
    inside: Vec<u32>,
    object_asked: Vec<u8>,
    object: Vec<Value>,
    strided: Vec<Strided>,
    address: Vec<AddressFacts>,
    generation: u32,
    /// How many loops begin on the dominator path to the block at hand.
    loops: u16,
    clock: u32,
    headers: Vec<u32>,
    writes: Vec<u8>,
    list_arena: Vec<InstId>,
    lists: Vec<(u32, u32)>,
    arm_epoch: u32,
    changed: bool,
    replaced: bool,
    edge_loads: Vec<EdgeLoad>,
    uses_counted: bool,
}
struct Pool {
    address: Vec<AddressFacts>,
    escaped: Vec<u8>,
    passed: Vec<u8>,
    allocation: Vec<TempId>,
    allocation_left: Vec<u8>,
    store: OwnedLiveMap<Key, Fact, Known, KeyHash>,
    arm_mark: Vec<u32>,
    zeros: Vec<ZeroRange>,
    zeros_scratch: Vec<ZeroRange>,
    saved_zeros: Vec<ZeroRange>,
    repl: Vec<Value>,
    arms: Vec<BlockId>,
    store_blocks: Vec<BlockId>,
    arm_epoch: u32,
    lists: Vec<(u32, u32)>,
    list_arena: Vec<InstId>,
    writes: Vec<u8>,
    headers: Vec<u32>,
}
impl Default for Pool {
    fn default() -> Self {
        Self {
            address: Vec::new(),
            escaped: Vec::new(),
            passed: Vec::new(),
            allocation: Vec::new(),
            allocation_left: Vec::new(),
            store: OwnedLiveMap::new(),
            arm_mark: Vec::new(),
            zeros: Vec::new(),
            zeros_scratch: Vec::new(),
            saved_zeros: Vec::new(),
            repl: Vec::new(),
            arms: Vec::new(),
            store_blocks: Vec::new(),
            arm_epoch: 0,
            lists: Vec::new(),
            list_arena: Vec::new(),
            writes: Vec::new(),
            headers: Vec::new(),
        }
    }
}
// Match reverse C++ member destruction, including failure before pool exchange.
impl Drop for Pool {
    fn drop(&mut self) {
        drop(mem::take(&mut self.headers));
        drop(mem::take(&mut self.writes));
        drop(mem::take(&mut self.list_arena));
        drop(mem::take(&mut self.lists));
        drop(mem::take(&mut self.store_blocks));
        drop(mem::take(&mut self.arms));
        drop(mem::take(&mut self.repl));
        drop(mem::take(&mut self.saved_zeros));
        drop(mem::take(&mut self.zeros_scratch));
        drop(mem::take(&mut self.zeros));
        drop(mem::take(&mut self.arm_mark));
        drop(mem::take(&mut self.store));
        drop(mem::take(&mut self.allocation_left));
        drop(mem::take(&mut self.allocation));
        drop(mem::take(&mut self.passed));
        drop(mem::take(&mut self.escaped));
        drop(mem::take(&mut self.address));
    }
}
const kMaxZeroRanges: usize = 16;
const kMaxFacts: usize = 64;
const kPendingStores: usize = 32;
const kKnownCopyBytes: u64 = 256;
const kKnownCopyStores: usize = 8;
const kWholeCopyStores: usize = 4;
const kMoveScan: u32 = 8;
const kSinkBlocks: usize = 64;
const kArmBlocks: usize = 32;
const kPhiLoadDepth: u32 = 12;
const kPhiLoadScan: u32 = 128;
const kPreLoadPreds: u32 = 8;
const kPreLoadEdges: u32 = 1;
const kChainBlocks: usize = 3;
// A slot's entry in escaped: 0 while every use of its address is seen at a
// known offset, kIndexed while the only other uses index it by a value and
// load or store through the result, and any other value once its address
// may be held elsewhere.
const kIndexed: u8 = 2;
const kWritesKnown: u8 = 1;
const kWritesStore: u8 = 2;
const kWritesOpaque: u8 = 4;

impl<'ctx> ContextBody<'ctx> for MemoryForwarding<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}
impl<'a, 'ctx> MemoryForwarding<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        // The source initializes result_bytes after address and strided, whose
        // empty vectors make no request, so the query may read the context first.
        let result_bytes = exclusive_result_bytes(context.program(), context.symbol);
        let noalias_params = noalias_param_mask(context.program(), context.symbol);
        Self {
            c: context,
            address: Vec::new(),
            strided: Vec::new(),
            object: Vec::new(),
            object_asked: Vec::new(),
            result_bytes,
            noalias_params,
            errno_name: kNoId,
            darwin_errno_name: 0,
            opened: Vec::new(),
            any_passed: false,
            edge_loads: Vec::new(),
            calls: [RepeatedCall::default(); 16],
            call_count: 0,
            call_next: 0,
            call_epoch: 1,
            call_has_reads: false,
            result_escape_checked: false,
            result_escaped: true,
            self_stores: Vec::new(),
            escaped: Vec::new(),
            inside: Vec::new(),
            passed: Vec::new(),
            allocation: Vec::new(),
            allocation_left: Vec::new(),
            store: OwnedLiveMap::new(),
            zeros: Vec::new(),
            zeros_scratch: Vec::new(),
            saved_zeros: Vec::new(),
            generation: 1,
            loops: 0,
            clock: 1,
            repl: Vec::new(),
            arms: Vec::new(),
            store_blocks: Vec::new(),
            arm_mark: Vec::new(),
            arm_epoch: 0,
            changed: false,
            replaced: false,
            uses: Vec::new(),
            uses_counted: false,
            lists: Vec::new(),
            list_arena: Vec::new(),
            writes: Vec::new(),
            headers: Vec::new(),
        }
    }
    fn invalidate_all(&mut self) {
        self.clock = self.clock.wrapping_add(1);
        self.generation = self.clock;
        self.store.clear_live();
        self.zeros.clear();
    }
    #[inline]
    fn key_of(&self, address: Value, t: Type) -> Key {
        Self::key_of_facts(self.facts_of(address), address, t)
    }
    fn key_of_facts(f: AddressFacts, address: Value, t: Type) -> Key {
        if f.base != ValueKind::None {
            return Key {
                kind: f.base,
                index: f.index,
                offset: f.offset,
                r#type: type_key(t),
            };
        }
        Key {
            kind: address.kind,
            index: address.index,
            offset: 0,
            r#type: type_key(t),
        }
    }
    #[inline(always)]
    fn find(&mut self, key: Key) -> Option<Known> {
        self.store.find(&key).map(|f| f.known)
    }
    #[inline(always)]
    fn find_ref(&mut self, key: &Key) -> Option<&Known> {
        self.store.find(key).map(|f| &f.known)
    }
    fn exchange(&mut self, pool: &mut Pool) {
        vector::swap(&mut self.address, &mut pool.address);
        vector::swap(&mut self.escaped, &mut pool.escaped);
        vector::swap(&mut self.passed, &mut pool.passed);
        vector::swap(&mut self.allocation, &mut pool.allocation);
        vector::swap(&mut self.allocation_left, &mut pool.allocation_left);
        self.store.swap(&mut pool.store);
        vector::swap(&mut self.arm_mark, &mut pool.arm_mark);
        vector::swap(&mut self.zeros, &mut pool.zeros);
        vector::swap(&mut self.zeros_scratch, &mut pool.zeros_scratch);
        vector::swap(&mut self.saved_zeros, &mut pool.saved_zeros);
        vector::swap(&mut self.repl, &mut pool.repl);
        vector::swap(&mut self.arms, &mut pool.arms);
        vector::swap(&mut self.store_blocks, &mut pool.store_blocks);
        mem::swap(&mut self.arm_epoch, &mut pool.arm_epoch);
        vector::swap(&mut self.lists, &mut pool.lists);
        vector::swap(&mut self.list_arena, &mut pool.list_arena);
        vector::swap(&mut self.writes, &mut pool.writes);
        vector::swap(&mut self.headers, &mut pool.headers);
    }
    #[inline(always)]
    fn facts_of(&self, v: Value) -> AddressFacts {
        Self::facts_in(&self.address, self.body(), v)
    }
    /// facts_of, with the address table and the body passed apart so a caller
    /// can ask while it writes other scratch fields.
    #[inline(always)]
    fn facts_in(address: &[AddressFacts], body: &FunctionBody, v: Value) -> AddressFacts {
        Self::facts_in_temps(address, &body.temps, v)
    }
    #[inline(always)]
    fn facts_in_temps(address: &[AddressFacts], temps: &[Temp], v: Value) -> AddressFacts {
        let mut f = AddressFacts::default();
        if v.is(ValueKind::Slot) || v.is(ValueKind::Symbol) {
            f.base = v.kind;
            f.index = v.index;
            return f;
        }
        if v.is(ValueKind::Temp)
            && let Some(&stored) = address.get(v.index as usize)
        {
            if stored.base != ValueKind::None
                || !temps
                    .get(v.index as usize)
                    .is_some_and(|t| t.r#type.is_pointer())
            {
                return stored;
            }
            f.base = ValueKind::Temp;
            f.index = v.index;
        }
        f
    }
    #[inline(always)]
    fn allocation_of(&self, f: AddressFacts) -> TempId {
        Self::allocation_of_in(&self.allocation, f)
    }
    #[inline(always)]
    fn allocation_of_in(allocation: &[TempId], f: AddressFacts) -> TempId {
        if f.base == ValueKind::Temp
            && let Some(&fresh) = allocation.get(f.index as usize)
        {
            fresh
        } else {
            kNoId
        }
    }
    #[inline(always)]
    fn private_allocation(&self, f: AddressFacts) -> bool {
        let fresh = self.allocation_of(f);
        self.allocation_left.get(fresh as usize).copied() == Some(0)
    }
    fn fields_apart(
        &mut self,
        a: &AddressFacts,
        a_bytes: u64,
        b: &AddressFacts,
        b_bytes: u64,
    ) -> Result<bool, BadAlloc> {
        let body = &*self.c.body;
        if self.strided.len() < body.temps.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.strided,
                body.temps.len(),
                Strided::default(),
            ));
        }
        let strided = &mut self.strided;
        let mut of = {
            #[inline(always)]
            |f: &AddressFacts| -> Result<Strided, BadAlloc> {
                let Some(entry) = strided.get_mut(f.index as usize) else {
                    debug_assert!((f.index as usize) < strided.len());
                    return Ok(Strided::default());
                };
                if entry.base.is(ValueKind::None) {
                    *entry = {
                        let hoisted = strided_address(body, Value::temp(f.index));
                        crate::compat::cpp_try!(hoisted)
                    };
                }
                let mut out = *entry;
                out.offset = out.offset.wrapping_add(f.offset);
                Ok(out)
            }
        };
        // The pinned host evaluates the second of() argument first.
        let right = crate::compat::cpp_try!(of(b));
        let left = crate::compat::cpp_try!(of(a));
        Ok(strided_apart(&left, a_bytes, &right, b_bytes))
    }

    #[inline(never)]
    fn previous_field(&mut self, cut: &Instruction) -> Value {
        if cut.sub != ConvertOp::Trunc.0
            || !cut.ops[0].is(ValueKind::Temp)
            || !cut.r#type.is_integer()
            || cut.r#type.kind() == TypeKind::I1
        {
            return Value::none();
        }
        // These read-only lookups return copies.
        let load = {
            let b = self.body();
            let Some(temp) = b.temps.get(cut.ops[0].index as usize) else {
                return Value::none();
            };
            let Some(&load) = b.instructions.get(temp.def as usize) else {
                return Value::none();
            };
            if load.op != Opcode::Load || load.flags & IF_VOLATILE.0 != 0 {
                return Value::none();
            }
            load
        };
        let mut key = self.key_of(load.ops[0], cut.r#type);
        let Some(narrow) = self
            .find(key)
            .filter(|f| f.generation == self.generation && !f.value.is(ValueKind::None))
        else {
            return Value::none();
        };
        key.r#type = type_key(load.r#type);
        if self
            .find(key)
            .is_some_and(|f| f.generation == self.generation && f.value == cut.ops[0])
        {
            narrow.value
        } else {
            Value::none()
        }
    }
    /// Whether the object at `f` is one that only this function reads and
    /// writes, at places it knows.
    fn private_object(&self, f: AddressFacts) -> bool {
        (f.base == ValueKind::Slot
            && self.escaped.get(f.index as usize).copied() == Some(0)
            && self.passed.get(f.index as usize).copied().unwrap_or(0) == 0)
            || self.private_allocation(f)
    }
    #[inline(never)]
    fn forward_narrow_load(
        &mut self,
        block: BlockId,
        prev: InstId,
        i: InstId,
        inst: Instruction,
        at: AddressFacts,
        key: Key,
    ) -> Result<Option<LoadAction>, BadAlloc> {
        let bytes = storage_bytes(inst.r#type);
        if self.c.level < 2
            || self.store.is_live_empty()
            || at.base == ValueKind::None
            || !matches!(
                inst.r#type.kind(),
                TypeKind::I8
                    | TypeKind::U8
                    | TypeKind::I16
                    | TypeKind::U16
                    | TypeKind::I32
                    | TypeKind::U32
            )
        {
            return Ok(None);
        }
        let generation = self.generation;
        let private = self.private_object(at);
        let resolve = |repl: &[Value], mut v: Value| {
            while v.is(ValueKind::Temp) {
                let Some(&r) = repl.get(v.index as usize) else {
                    break;
                };
                if r.is(ValueKind::None) {
                    break;
                }
                v = r;
            }
            v
        };
        let consider = |known: &Known,
                        body: &FunctionBody,
                        repl: &[Value],
                        best: &mut Option<(u8, Known, Value, u64)>| {
            if known.generation != generation
                || known.value.is(ValueKind::None)
                || (known.typed && !private)
                || known.at.base != at.base
                || known.at.index != at.index
                || known.bytes <= bytes
                || known.bytes > 8
                || !known.r#type.is_integer()
                || known.r#type.kind() == TypeKind::I1
                || known.r#type.kind() == TypeKind::I128
            {
                return;
            }
            let Some(delta) = at.offset.checked_sub(known.at.offset) else {
                return;
            };
            if delta < 0 || (delta as u64) + bytes > known.bytes {
                return;
            }
            let delta = delta as u64;
            let val = resolve(repl, known.value);
            let rank = if val.is(ValueKind::Integer) {
                3u8
            } else if val.is(ValueKind::Temp)
                && body
                    .temps
                    .get(val.index as usize)
                    .is_some_and(|t| t.r#type == known.r#type)
            {
                if delta == 0 {
                    2u8
                } else if !known.written || private {
                    1u8
                } else {
                    return;
                }
            } else {
                return;
            };
            if best.is_none_or(|(b, ..)| rank > b) {
                *best = Some((rank, *known, val, delta));
            }
        };

        let mut best: Option<(u8, Known, Value, u64)> = None;
        if self.store.live_len() <= 16 {
            let body = &*self.c.body;
            let repl = &self.repl;
            for entry in self.store.live_values() {
                consider(&entry.known, body, repl, &mut best);
                if best.is_some_and(|(r, ..)| r == 3) {
                    break;
                }
            }
        } else {
            let mut probe =
                |offset: i64, kind: TypeKind, best: &mut Option<(u8, Known, Value, u64)>| {
                    let k = Key {
                        kind: at.base,
                        index: at.index,
                        offset,
                        r#type: type_key(Type::scalar(kind)),
                    };
                    if let Some(found) = self.store.find(&k).map(|f| f.known) {
                        consider(&found, &self.c.body, &self.repl, best);
                    }
                };
            for kind in [
                TypeKind::I16,
                TypeKind::U16,
                TypeKind::I32,
                TypeKind::U32,
                TypeKind::I64,
            ] {
                if storage_bytes(Type::scalar(kind)) > bytes {
                    probe(at.offset, kind, &mut best);
                }
            }
            if best.is_none_or(|(r, ..)| r < 2) {
                let aligned8 = at.offset & !7;
                if aligned8 < at.offset {
                    probe(aligned8, TypeKind::I64, &mut best);
                }
                if bytes <= 4
                    && let Some(sub4) = at.offset.checked_sub(4)
                    && sub4 != aligned8
                {
                    probe(sub4, TypeKind::I64, &mut best);
                }
                if bytes < 4 {
                    let aligned4 = at.offset & !3;
                    if aligned4 < at.offset {
                        probe(aligned4, TypeKind::I32, &mut best);
                        probe(aligned4, TypeKind::U32, &mut best);
                    }
                }
                if bytes < 2 {
                    let aligned2 = at.offset & !1;
                    if aligned2 < at.offset {
                        probe(aligned2, TypeKind::I16, &mut best);
                        probe(aligned2, TypeKind::U16, &mut best);
                    }
                }
            }
        }

        let Some((_, found, val, delta)) = best else {
            return Ok(None);
        };
        if val.is(ValueKind::Integer) {
            let Some(&lit) = self.body().literals.get(val.index as usize) else {
                return Ok(None);
            };
            let shifted = Literal {
                low: lit.low >> (8 * delta),
                high: 0,
            };
            let replacement = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                normalize_integer(inst.r#type, shifted),
            ));
            if let Some(slot) = self.repl.get_mut(inst.result as usize) {
                *slot = replacement;
            }
            unlink_after(self.body_mut(), block, prev, i);
            increment_loads(self.c.stats);
            self.changed = true;
            self.replaced = true;
            return Ok(Some(LoadAction::Removed));
        }

        let src = if delta == 0 {
            val
        } else {
            let shift_lit = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                normalize_integer(
                    found.r#type,
                    Literal {
                        low: 8 * delta,
                        high: 0,
                    },
                ),
            ));
            let mut shift = make_instruction(Opcode::Binary, found.r#type);
            shift.sub = BinaryOp::UShr.0;
            shift.location = inst.location;
            shift.ops[0] = val;
            shift.ops[1] = shift_lit;
            let shift_id = crate::compat::cpp_try!(append_instruction(self.body_mut(), shift));
            let shift_tmp =
                crate::compat::cpp_try!(append_temp(self.body_mut(), found.r#type, shift_id));
            self.body_mut().instructions[shift_id as usize].result = shift_tmp;
            insert_after(self.body_mut(), block, prev, shift_id);
            let temps_len = self.body().temps.len();
            crate::compat::cpp_try!(vector::resize(&mut self.repl, temps_len, Value::none()));
            crate::compat::cpp_try!(vector::resize(
                &mut self.address,
                temps_len,
                AddressFacts::default(),
            ));
            self.uses_counted = false;
            Value::temp(shift_tmp)
        };

        let mut conv = make_instruction(Opcode::Convert, inst.r#type);
        conv.sub = ConvertOp::Trunc.0;
        conv.result = inst.result;
        conv.next = inst.next;
        conv.location = inst.location;
        conv.ops[0] = src;
        set_convert_source_type(&mut conv, found.r#type);
        if let Some(inst_mut) = self.body_mut().instructions.get_mut(i as usize) {
            *inst_mut = conv;
        }
        crate::compat::cpp_try!(self.remember_at(
            at,
            key,
            inst.r#type,
            Value::temp(inst.result),
            inst.flags & IF_TYPED.0 != 0,
            false,
        ));
        increment_loads(self.c.stats);
        self.changed = true;
        Ok(Some(LoadAction::Copied))
    }

    #[inline(never)]
    fn process_load(
        &mut self,
        block: BlockId,
        prev: InstId,
        i: InstId,
        inst: Instruction,
        arm: bool,
    ) -> Result<LoadAction, BadAlloc> {
        // A snapshot of the load is used across graph edits and reallocation.
        {
            let at = self.facts_of(inst.ops[0]);
            let key = Self::key_of_facts(at, inst.ops[0], inst.r#type);
            if self.store.is_live_empty() && self.zeros.is_empty() {
                crate::compat::cpp_try!(self.remember_at(
                    at,
                    key,
                    inst.r#type,
                    Value::temp(inst.result),
                    inst.flags & IF_TYPED.0 != 0,
                    false,
                ));
                return Ok(LoadAction::Retained);
            }
            let generation = self.generation;
            let found_val = if self.store.is_live_empty() {
                None
            } else {
                self.find_ref(&key)
                    .filter(|f| f.generation == generation && !f.value.is(ValueKind::None))
                    .map(|f| f.value)
            };
            let integral = inst.r#type.is_pointer()
                || (inst.r#type.is_integer() && inst.r#type.kind() != TypeKind::I128);
            let mut replacement = Value::none();
            if let Some(val) = found_val {
                replacement = val;
            } else if integral && self.known_zero_at(at, storage_bytes(inst.r#type)) {
                replacement = crate::compat::cpp_try!(integer_value(
                    self.body_mut(),
                    Literal { low: 0, high: 0 }
                ));
            } else if inst.r#type.kind() == TypeKind::F32 || inst.r#type.kind() == TypeKind::F64 {
                replacement = crate::compat::cpp_try!(self.float_bits(&inst, at));
            } else if integral && !self.store.is_live_empty() {
                let other_key = Self::key_of_facts(
                    at,
                    inst.ops[0],
                    same_width_twin(inst.r#type, self.body().pointer_type()),
                );
                let other_val = self
                    .find_ref(&other_key)
                    .filter(|o| {
                        o.generation == generation
                            && !o.value.is(ValueKind::None)
                            && !(o.value.is_literal()
                                && (inst.r#type.is_pointer() || o.r#type.is_pointer()))
                    })
                    .map(|o| o.value);
                if let Some(val) = other_val {
                    if let Some(inst_mut) = self.body_mut().instructions.get_mut(i as usize) {
                        inst_mut.op = Opcode::Copy;
                        inst_mut.ops[0] = val;
                    }
                    crate::compat::cpp_try!(self.remember_at(
                        at,
                        key,
                        inst.r#type,
                        Value::temp(inst.result),
                        inst.flags & IF_TYPED.0 != 0,
                        false,
                    ));
                    increment_loads(self.c.stats);
                    self.changed = true;
                    return Ok(LoadAction::Copied);
                }
                if let Some(action) =
                    crate::compat::cpp_try!(self.forward_narrow_load(block, prev, i, inst, at, key))
                {
                    return Ok(action);
                }
                if arm && at.base == ValueKind::Slot && inst.r#type.is_integer() {
                    replacement = crate::compat::cpp_try!(self.packed_literal(&inst, at));
                }
            }
            if !replacement.is(ValueKind::None) {
                if let Some(slot) = self.repl.get_mut(inst.result as usize) {
                    *slot = replacement;
                }
                unlink_after(self.body_mut(), block, prev, i);
                increment_loads(self.c.stats);
                self.changed = true;
                self.replaced = true;
                return Ok(LoadAction::Removed);
            }
            let moved = if self.store.is_live_empty()
                || at.base == ValueKind::None
                || inst.flags & IF_TYPED.0 != 0
            {
                kNoId
            } else {
                let moved = self.moved_load(block, prev, i, inst, at);
                crate::compat::cpp_try!(moved)
            };
            if moved != kNoId {
                return Ok(LoadAction::Moved(moved));
            }
            let joined = inst.r#type.is_vector()
                && self.c.level >= 2
                && self.private_object(at)
                && crate::compat::cpp_try!(self.joined_load((block, prev, i), &inst, at));
            crate::compat::cpp_try!(self.remember_at(
                at,
                key,
                inst.r#type,
                Value::temp(inst.result),
                inst.flags & IF_TYPED.0 != 0,
                false,
            ));
            Ok(match joined {
                true => LoadAction::Copied,
                false => LoadAction::Retained,
            })
        }
    }
    #[inline]
    fn replace_operands(repl: &[Value], operands: &mut [Value], inst_mut: &mut Instruction) {
        let Ok(()) = for_each_operand_mut(
            operands,
            inst_mut,
            #[inline(always)]
            |v| {
                while v.is(ValueKind::Temp) {
                    let Some(&r) = repl.get(v.index as usize) else {
                        break;
                    };
                    if r.is(ValueKind::None) {
                        break;
                    }
                    *v = r;
                }
                Ok::<(), std::convert::Infallible>(())
            },
        );
    }
    #[inline(never)]
    fn process(&mut self, block: BlockId) -> Result<(), BadAlloc> {
        // Instruction fields are copied before edits; fresh slots are
        // projected after every append.
        {
            let arm = is_aarch64(self.c.program().target);
            let mut stores = 0u32;
            self.call_count = 0;
            self.call_next = 0;
            self.call_epoch = 1;
            self.call_has_reads = false;
            let mut prev = kNoId;
            let mut zero_store = kNoId;
            let mut zero_prev = kNoId;
            let Some(blk) = self.c.body.blocks.get(block as usize) else {
                return Ok(());
            };
            let mut i = blk.first;
            loop {
                let body = &mut *self.c.body;
                let Some(inst_mut) = body.instructions.get_mut(i as usize) else {
                    break;
                };
                let next = inst_mut.next;
                if self.replaced {
                    Self::replace_operands(&self.repl, &mut body.operands, inst_mut);
                }
                let instruction = &*inst_mut;
                // Pure instructions leave the call and zero-store state alone.
                // Arm conversions still need the preceding-field query.
                if instruction.flags & IF_VOLATILE.0 == 0
                    && is_pure(instruction)
                    && !(arm && instruction.op == Opcode::Convert)
                {
                    prev = i;
                    i = next;
                    continue;
                }
                if instruction.op == Opcode::Load && instruction.flags & IF_VOLATILE.0 == 0 {
                    let load = *instruction;
                    let action = self.process_load(block, prev, i, load, arm);
                    match crate::compat::cpp_try!(action) {
                        LoadAction::Retained => {
                            zero_store = kNoId;
                            prev = i;
                        }
                        LoadAction::Copied => prev = i,
                        LoadAction::Removed => {}
                        LoadAction::Moved(moved) => {
                            i = moved;
                            continue;
                        }
                    }
                    i = next;
                    continue;
                }
                let mut inst = *instruction;
                if arm
                    && inst.op == Opcode::Convert
                    && inst.sub == ConvertOp::Trunc.0
                    && inst.ops[0].is(ValueKind::Temp)
                    && !self.store.is_live_empty()
                {
                    let field = self.previous_field(&inst);
                    if !field.is(ValueKind::None) {
                        if let Some(slot) = self.repl.get_mut(inst.result as usize) {
                            *slot = field;
                        }
                        unlink_after(self.body_mut(), block, prev, i);
                        self.changed = true;
                        self.replaced = true;
                        i = next;
                        continue;
                    }
                }
                if inst.op == Opcode::Call {
                    if self.reuse_call(&inst) {
                        unlink_after(self.body_mut(), block, prev, i);
                        i = next;
                        continue;
                    }
                } else if inst.flags & IF_VOLATILE.0 != 0 {
                    self.call_count = 0;
                    self.call_next = 0;
                } else if inst.op == Opcode::Store
                    || inst.op == Opcode::CopyObject
                    || inst.op == Opcode::ZeroInit
                {
                    if self.call_count != 0 && self.call_has_reads {
                        crate::compat::cpp_try!(self.note_call_write(
                            if inst.op == Opcode::ZeroInit {
                                inst.ops[0]
                            } else {
                                inst.ops[1]
                            },
                            if inst.op == Opcode::Store {
                                storage_bytes(inst.r#type)
                            } else {
                                inst.immediate as u64
                            }
                        ));
                    }
                } else if inst.op != Opcode::Load && !is_pure(&inst) {
                    self.call_count = 0;
                    self.call_next = 0;
                }
                let mut zero = false;
                if inst.op == Opcode::Store {
                    if inst.flags & IF_VOLATILE.0 == 0 {
                        stores = stores.wrapping_add(1);
                        if stores == 2 {
                            crate::compat::cpp_try!(vector::push(&mut self.store_blocks, block));
                        }
                    }
                    let v = inst.ops[0];
                    let bytes = storage_bytes(inst.r#type);
                    zero = stores_zero(&self.c.body, &inst);
                    if inst.flags & IF_VOLATILE.0 == 0
                        && (!self.store.is_live_empty() || (zero && !self.zeros.is_empty()))
                    {
                        let redundant = (zero && self.known_zero(inst.ops[1], bytes))
                            || (!self.store.is_live_empty()
                                && self
                                    .find(self.key_of(inst.ops[1], inst.r#type))
                                    .is_some_and(|f| {
                                        f.generation == self.generation && f.value == v
                                    }));
                        if redundant {
                            unlink_after(self.body_mut(), block, prev, i);
                            increment_stores(self.c.stats);
                            self.changed = true;
                            i = next;
                            continue;
                        }
                    }
                    crate::compat::cpp_try!(self.record_store_value(inst, v, bytes, zero, arm));
                } else if inst.op == Opcode::Load
                    || inst.op == Opcode::Exception
                    || inst.op == Opcode::ExceptionSelector
                {
                } else if inst.op == Opcode::CopyObject {
                    let mut rewritten = crate::compat::cpp_try!(self.known_copy(block, prev, i));
                    if rewritten == kNoId {
                        rewritten = crate::compat::cpp_try!(self.field_copy(block, prev, i));
                    }
                    if rewritten != kNoId {
                        i = rewritten;
                        continue;
                    }
                    if self.c.level >= 3 && inst.flags & IF_VOLATILE.0 == 0 && inst.immediate > 0 {
                        stores = stores.wrapping_add(1);
                        if stores == 2 {
                            crate::compat::cpp_try!(vector::push(&mut self.store_blocks, block));
                        }
                    }
                    if !self.store.is_live_empty() || !self.zeros.is_empty() {
                        crate::compat::cpp_try!(self.invalidate(
                            inst.ops[1],
                            inst.immediate as u64,
                            None,
                        ));
                        crate::compat::cpp_try!(self.copy_facts(&inst));
                    }
                } else if inst.op == Opcode::ZeroInit {
                    if zero_store != kNoId
                        && let Some(updated) =
                            self.absorb_zero_store(block, zero_prev, zero_store, i)
                    {
                        if prev == zero_store {
                            prev = zero_prev;
                        }
                        inst = updated;
                    }
                    if self.c.level >= 3 && inst.flags & IF_VOLATILE.0 == 0 && inst.immediate > 0 {
                        stores = stores.wrapping_add(1);
                        if stores == 2 {
                            crate::compat::cpp_try!(vector::push(&mut self.store_blocks, block));
                        }
                    }
                    if !self.store.is_live_empty() || !self.zeros.is_empty() {
                        crate::compat::cpp_try!(self.invalidate(
                            inst.ops[0],
                            inst.immediate as u64,
                            None,
                        ));
                    }
                    crate::compat::cpp_try!(self.note_zero(inst.ops[0], inst.immediate as u64, 0));
                } else if inst.op == Opcode::Call
                    && (allocation_call(self.c.program(), &inst)
                        || errno_only_call(self.c.program(), &inst))
                {
                    if !self.store.is_live_empty() || !self.zeros.is_empty() {
                        crate::compat::cpp_try!(self.forget_errno());
                    }
                } else if writes_memory(self.c.program(), &inst)
                    && (!self.store.is_live_empty() || !self.zeros.is_empty())
                {
                    // The record is copied out of the program, which a pass
                    // does not change, so no program borrow spans the query.
                    let writes = bounded_call_writes(self.c.program(), &inst).copied();
                    if let Some(writes) = writes {
                        if let Some(&arg) = self
                            .body()
                            .operands
                            .get(inst.extra_first.wrapping_add(writes.parameter) as usize)
                        {
                            crate::compat::cpp_try!(self.invalidate(arg, writes.bytes, None));
                        }
                    } else {
                        crate::compat::cpp_try!(self.invalidate(
                            Value::none(),
                            u64::MAX >> 1,
                            None
                        ));
                        if self.any_passed
                            && inst.op == Opcode::Call
                            && (!self.store.is_live_empty() || !self.zeros.is_empty())
                        {
                            crate::compat::cpp_try!(self.forget_passed(&inst));
                        }
                    }
                }
                if inst.op == Opcode::Store && inst.flags & IF_VOLATILE.0 == 0 && zero {
                    zero_store = i;
                    zero_prev = prev;
                } else if !is_pure(&inst) {
                    zero_store = kNoId;
                }
                prev = i;
                i = next;
            }
            Ok(())
        }
    }

    fn record_store_value(
        &mut self,
        inst: Instruction,
        v: Value,
        bytes: u64,
        zero: bool,
        arm: bool,
    ) -> Result<(), BadAlloc> {
        if !self.store.is_live_empty() || !self.zeros.is_empty() {
            crate::compat::cpp_try!(self.invalidate(inst.ops[1], bytes, Some(&inst)));
        }
        let exact = if v.is_literal() {
            !inst.r#type.is_float() || v.is(ValueKind::Float)
        } else {
            v.is(ValueKind::Temp)
                && self
                    .c
                    .body
                    .temps
                    .get(v.index as usize)
                    .is_some_and(|t| t.r#type == inst.r#type)
        };
        if exact && !v.is(ValueKind::Slot) && inst.flags & IF_VOLATILE.0 == 0 {
            crate::compat::cpp_try!(self.remember(
                inst.ops[1],
                inst.r#type,
                v,
                inst.flags & IF_TYPED.0 != 0,
            ));
            if arm && inst.r#type.is_integer() && v.is(ValueKind::Temp) {
                crate::compat::cpp_try!(self.remember_extension(&inst));
            }
        }
        if zero && inst.flags & IF_VOLATILE.0 == 0 {
            crate::compat::cpp_try!(self.note_zero(inst.ops[1], bytes, 0));
        }

        Ok(())
    }
}

thread_local! {
    static POOL: std::cell::RefCell<std::mem::ManuallyDrop<Option<Pool>>> =
        const { std::cell::RefCell::new(std::mem::ManuallyDrop::new(None)) };
}

pub static FORWARD_MEMORY: PassFunction = PassFunction {
    run: forward_memory,
};

#[path = "memory_forwarding/facts.rs"]
mod facts;
#[path = "memory_forwarding/load_forwarding.rs"]
mod load_forwarding;
#[path = "memory_forwarding/stores.rs"]
mod stores;
#[path = "memory_forwarding/vector_loads.rs"]
mod vector_loads;
pub use load_forwarding::forward_memory;
use load_forwarding::{increment_loads, increment_stores};
