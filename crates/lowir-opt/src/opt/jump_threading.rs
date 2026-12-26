use super::cfg_cleanup_cpp::cleanup_cfg;
use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::HeldBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::*;
use super::slot_promotion_cpp::promote_slots;
use crate::compat::indexed::{
    BoundCsr, BoundedVec, DenseSlice, DenseSliceMut, IndexSpace, OptIdx, ValidIdx,
};
use crate::compat::integer_map::IntegerMap;
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, sequence, vector};
use std::cell::{RefCell, RefMut};
use std::mem;

#[inline(always)]
fn literal_constant_in(literals: &[Literal], value: Value, out: &mut Constant) -> bool {
    if !value.is_literal() {
        return false;
    }
    let Some(&bits) = literals.get(value.index as usize) else {
        return false;
    };
    out.kind = value.kind;
    out.float_kind = value.float_kind;
    out.bits = bits;
    true
}

#[inline(always)]
fn literal_of(literals: &[Literal], v: Value, out: &mut Literal) -> bool {
    let mut c = EMPTY;
    if !literal_constant_in(literals, v, &mut c) || c.kind != ValueKind::Integer {
        return false;
    }
    *out = c.bits;
    true
}

#[inline(always)]
fn eval_value<'t>(v: Value, tmps: IndexSpace<'t>, scratch: &DenseSliceMut<'t, '_, Value>) -> Value {
    if v.is(ValueKind::Temp)
        && let Some(vt) = tmps.get(v.index)
        && !scratch[vt].is(ValueKind::None)
    {
        scratch[vt]
    } else {
        v
    }
}

#[inline(always)]
fn integer_value_in(literals: &mut Vec<Literal>, bits: Literal) -> Result<Value, BadAlloc> {
    super::function_ir_cpp::literal_value_in(literals, ValueKind::Integer, TypeKind::Void, bits)
}

#[inline(always)]
fn phi_input_in(
    literals: &mut Vec<Literal>,
    r#type: Type,
    value: Value,
) -> Result<Value, BadAlloc> {
    if !r#type.is_float() || !value.is(ValueKind::Integer) {
        return Ok(value);
    }
    let bits = literals[value.index as usize];
    let v = ((bits.high as u128) << 64 | bits.low as u128) as i128;
    super::function_ir_cpp::literal_value_in(
        literals,
        ValueKind::Float,
        r#type.kind(),
        crate::compat::cpp_try!(super::lowir_literals_h::float_literal(
            r#type.kind(),
            crate::compat::long_double::LongDouble::from_signed128(v),
        )),
    )
}

const kThreadWork: u32 = 8;
const kThreadCases: u32 = 32;
const kRangeFacts: u32 = 4;
const kCopyWork: u32 = 2;
const kCloneBudget: u32 = 8;
const kFactDepth: u32 = 4;
const kDominatorFactDepth: u32 = 8;
const kDemotedBlocks: u32 = 32;
const kThreadCopy: u32 = 6;
const kNonzeroPhis: usize = 1024;
const kMergeCopy: u32 = 8;
const kPhiComparePreds: u32 = 4;
const EMPTY: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Interval {
    lo: u64,
    hi: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ValueSet {
    ranges: [Interval; 4],
    n: u32,
    lost: bool,
}
impl ValueSet {
    #[inline(always)]
    fn intervals(&self) -> &[Interval] {
        &self.ranges[..self.n as usize]
    }

    fn add(&mut self, a: u64, b: u64) {
        if a > b {
            return;
        }
        if self.n == 4 {
            self.lost = true;
            return;
        }
        self.ranges[self.n as usize] = Interval { lo: a, hi: b };
        self.n += 1;
    }
}
fn ones(bits: u32) -> u64 {
    if bits >= 64 { !0 } else { (1u64 << bits) - 1 }
}
fn value_bits(t: Type) -> u32 {
    if t.is_pointer() {
        return 64;
    }
    match t.kind() {
        TypeKind::I8 | TypeKind::U8 => 8,
        TypeKind::I16 | TypeKind::U16 => 16,
        TypeKind::I32 | TypeKind::U32 => 32,
        TypeKind::I64 => 64,
        _ => 0,
    }
}
fn admitted(pred: ComparePredicate, mut k: u64, bits: u32) -> ValueSet {
    let max = ones(bits);
    let sign = 1u64 << (bits - 1);
    k &= max;
    let mut s = ValueSet::default();
    let ks = if bits == 64 || k & sign == 0 {
        k as i64
    } else {
        (k | !max) as i64
    };
    let smin = if bits == 64 { i64::MIN } else { -(sign as i64) };
    let smax = if bits == 64 {
        i64::MAX
    } else {
        (sign - 1) as i64
    };
    let mut signed_range = |a: i64, b: i64| {
        if a > b {
            return;
        }
        if b >= 0 {
            s.add(if a > 0 { a as u64 } else { 0 }, b as u64);
        }
        if a < 0 {
            s.add(a as u64 & max, (if b < -1 { b } else { -1 }) as u64 & max);
        }
    };
    match pred {
        ComparePredicate::Eq => s.add(k, k),
        ComparePredicate::Ne => {
            if k > 0 {
                s.add(0, k - 1);
            }
            if k < max {
                s.add(k + 1, max);
            }
        }
        ComparePredicate::Ult => {
            if k > 0 {
                s.add(0, k - 1);
            }
        }
        ComparePredicate::Ule => s.add(0, k),
        ComparePredicate::Ugt => {
            if k < max {
                s.add(k + 1, max);
            }
        }
        ComparePredicate::Uge => s.add(k, max),
        ComparePredicate::Lt => {
            if ks > smin {
                signed_range(smin, ks - 1);
            }
        }
        ComparePredicate::Le => signed_range(smin, ks),
        ComparePredicate::Gt => {
            if ks < smax {
                signed_range(ks + 1, smax);
            }
        }
        ComparePredicate::Ge => signed_range(ks, smax),
        _ => {}
    }
    s
}
fn extended(s: ValueSet, from: u32, to: u32, sign_ext: bool) -> ValueSet {
    if !sign_ext {
        return s;
    }
    let sign = 1u64 << (from - 1);
    let high = ones(to) & !ones(from);
    let mut r = ValueSet {
        lost: s.lost,
        ..ValueSet::default()
    };
    for &Interval { lo, hi } in s.intervals() {
        if lo < sign {
            r.add(lo, if hi < sign - 1 { hi } else { sign - 1 });
        }
        if hi >= sign {
            r.add((if lo > sign { lo } else { sign }) | high, hi | high);
        }
    }
    r
}
fn unextended(s: ValueSet, from: u32, to: u32, sign_ext: bool) -> ValueSet {
    let max = ones(from);
    let sign = 1u64 << (from - 1);
    let high = ones(to) & !max;
    let mut r = ValueSet {
        lost: s.lost,
        ..ValueSet::default()
    };
    for &Interval { lo, hi } in s.intervals() {
        if !sign_ext {
            if lo <= max {
                r.add(lo, if hi < max { hi } else { max });
            }
            continue;
        }
        if lo < sign {
            r.add(lo, if hi < sign - 1 { hi } else { sign - 1 });
        }
        let a = if lo > (high | sign) { lo } else { high | sign };
        let b = if hi < (high | max) { hi } else { high | max };
        if a <= b && a >= (high | sign) {
            r.add(a & max, b & max);
        }
    }
    r
}
pub(crate) fn signed_mask(p: ComparePredicate) -> u8 {
    match p {
        ComparePredicate::Eq => 0b010,
        ComparePredicate::Ne => 0b101,
        ComparePredicate::Lt => 0b001,
        ComparePredicate::Le => 0b011,
        ComparePredicate::Gt => 0b100,
        ComparePredicate::Ge => 0b110,
        _ => 0,
    }
}
pub(crate) fn unsigned_mask(p: ComparePredicate) -> u8 {
    match p {
        ComparePredicate::Eq => 0b010,
        ComparePredicate::Ne => 0b101,
        ComparePredicate::Ult => 0b001,
        ComparePredicate::Ule => 0b011,
        ComparePredicate::Ugt => 0b100,
        ComparePredicate::Uge => 0b110,
        _ => 0,
    }
}
fn pair_decided_by(fact: ComparePredicate, query: ComparePredicate) -> i32 {
    for (fm, qm) in [
        (unsigned_mask(fact), unsigned_mask(query)),
        (signed_mask(fact), signed_mask(query)),
    ] {
        if fm != 0 && qm != 0 {
            if fm & !qm == 0 {
                return 1;
            }
            if fm & qm == 0 {
                return 0;
            }
            return -1;
        }
    }
    -1
}
/// The orders one fact about a pair leaves possible, as (unsigned, signed)
/// masks. An order in one signedness still rules out equality in the other.
fn pair_orders(fact: ComparePredicate) -> (u8, u8) {
    let (unsigned, signed) = (unsigned_mask(fact), signed_mask(fact));
    let other = |known: u8| if known & 0b010 == 0 { 0b101 } else { 0b111 };
    (
        if unsigned != 0 {
            unsigned
        } else {
            other(signed)
        },
        if signed != 0 { signed } else { other(unsigned) },
    )
}
/// Whether the orders several facts leave possible settle `query`: neither
/// `a < b` nor `a == b` alone decides `a > b`, but together they do.
fn orders_decide(unsigned: u8, signed: u8, query: ComparePredicate) -> i32 {
    for (left, asked) in [
        (unsigned, unsigned_mask(query)),
        (signed, signed_mask(query)),
    ] {
        if asked != 0 && left != 0 && left != 0b111 {
            if left & !asked == 0 {
                return 1;
            }
            if left & asked == 0 {
                return 0;
            }
        }
    }
    -1
}
fn same_compare_value(literals: &[Literal], ty: Type, a: Value, b: Value) -> bool {
    if a == b {
        return true;
    }
    let (mut ca, mut cb) = (EMPTY, EMPTY);
    literal_constant_in(literals, a, &mut ca)
        && literal_constant_in(literals, b, &mut cb)
        && same_constant(ty, &ca, &cb)
}
fn canonical_pair(
    a: TempId,
    b: TempId,
    pred: ComparePredicate,
) -> (TempId, TempId, ComparePredicate) {
    if a <= b {
        (a, b, pred)
    } else {
        (b, a, swapped(pred))
    }
}
fn decided_by(f: ValueSet, q: ValueSet) -> i32 {
    if f.lost || q.lost || f.n == 0 {
        return -1;
    }
    let (mut all, mut none) = (true, true);
    let questions = q.intervals();
    for &Interval { lo, hi } in f.intervals() {
        let (mut inside, mut overlaps) = (false, false);
        for query in questions {
            inside = inside || (query.lo <= lo && hi <= query.hi);
            overlaps = overlaps || (query.lo <= hi && lo <= query.hi);
        }
        all = all && inside;
        none = none && !overlaps;
    }
    if all {
        1
    } else if none {
        0
    } else {
        -1
    }
}
#[repr(C)]
struct SwitchValues {
    checked: u32,
    bits: u32,
    fallback: BlockId,
    cases: Vec<Value>,
    lost: bool,
    keys: Vec<(BlockId, u64)>,
    otherwise: ValueSet,
}
impl Default for SwitchValues {
    fn default() -> Self {
        Self {
            checked: 0,
            bits: 0,
            fallback: kNoId,
            cases: Vec::new(),
            lost: false,
            keys: Vec::new(),
            otherwise: ValueSet::default(),
        }
    }
}
impl Drop for SwitchValues {
    fn drop(&mut self) {
        drop(mem::take(&mut self.keys));
        drop(mem::take(&mut self.cases));
    }
}
impl SwitchValues {
    fn current(&self, operands: &[Value], sw: &Instruction, width: u32) -> bool {
        self.bits == width
            && self.fallback == sw.ops[1].index
            && self.cases.len() == sw.extra_count as usize
            && self.cases
                == operands
                    [sw.extra_first as usize..sw.extra_first.wrapping_add(sw.extra_count) as usize]
    }
    fn read(
        &mut self,
        operands: &[Value],
        literals: &[Literal],
        sw: &Instruction,
        width: u32,
    ) -> Result<(), BadAlloc> {
        self.bits = width;
        self.fallback = sw.ops[1].index;
        crate::compat::cpp_try!(vector::assign_copy(
            &mut self.cases,
            &operands
                [sw.extra_first as usize..sw.extra_first.wrapping_add(sw.extra_count) as usize]
        ));
        self.lost = false;
        self.keys.clear();
        self.otherwise = ValueSet::default();
        let max = ones(self.bits);
        for pair in self.cases.as_chunks::<2>().0 {
            self.lost = !pair[0].is(ValueKind::Integer);
            if self.lost {
                break;
            }
            crate::compat::cpp_try!(vector::push(
                &mut self.keys,
                (pair[1].index, literals[pair[0].index as usize].low & max)
            ));
        }
        if self.lost {
            return Ok(());
        }
        crate::compat::sort::sort(&mut self.keys, |a, b| a < b);
        self.keys.dedup();
        let mut others = Vec::new();
        for key in &self.keys {
            if key.0 != self.fallback {
                crate::compat::cpp_try!(vector::push(&mut others, key.1));
            }
        }
        crate::compat::sort::sort(&mut others, |a, b| a < b);
        others.dedup();
        let mut from = 0;
        for &key in &others {
            if key > from {
                self.otherwise.add(from, key - 1);
            }
            from = key.wrapping_add(1);
        }
        if others.last().is_none_or(|&last| last < max) {
            self.otherwise.add(from, max);
        }
        Ok(())
    }
    fn to(&self, target: BlockId) -> ValueSet {
        let mut s = ValueSet {
            lost: self.lost,
            ..ValueSet::default()
        };
        if self.lost {
            return s;
        }
        if target == self.fallback {
            return self.otherwise;
        }
        let mut at = crate::compat::algorithm::lower_bound(&self.keys, &(target, 0), &|a, b| a < b);
        while at < self.keys.len() && self.keys[at].0 == target {
            let mut last = at;
            while last + 1 < self.keys.len()
                && self.keys[last + 1].0 == target
                && self.keys[last + 1].1 == self.keys[last].1.wrapping_add(1)
            {
                last += 1;
            }
            s.add(self.keys[at].1, self.keys[last].1);
            at = last + 1;
        }
        s
    }
    fn reaches(&self, target: BlockId) -> bool {
        if target == self.fallback {
            return true;
        }
        if !self.lost {
            let at = crate::compat::algorithm::lower_bound(&self.keys, &(target, 0), &|a, b| a < b);
            return at < self.keys.len() && self.keys[at].0 == target;
        }
        let mut k = 1;
        while k < self.cases.len() {
            if self.cases[k].index == target {
                return true;
            }
            k += 2;
        }
        false
    }
}
fn shifted(s: ValueSet, delta: u64, bits: u32) -> ValueSet {
    let max = ones(bits);
    let mut r = ValueSet {
        lost: s.lost,
        ..ValueSet::default()
    };
    for &Interval { lo, hi } in s.intervals() {
        let a = lo.wrapping_add(delta) & max;
        let b = hi.wrapping_add(delta) & max;
        if a <= b {
            r.add(a, b);
        } else {
            r.add(0, b);
            r.add(a, max);
        }
    }
    r
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Extension {
    from: u32,
    to: u32,
    sign: bool,
    add: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RangeFact<'t> {
    root: ValidIdx<'t>,
    cx: Value,
    f: ValueSet,
    bits: u32,
    prev: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RelFact {
    a: TempId,
    b: TempId,
    ty: Type,
    pred: ComparePredicate,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DomFrame<'b> {
    block: ValidIdx<'b>,
    child: u32,
    undo: usize,
    unequal: usize,
    ranges: usize,
    rels: usize,
}

struct CompareCandidate {
    switching: bool,
    arms: Vec<(BlockId, ValueSet)>,
    tail: InstId,
    copied: u32,
    phis: u32,
    cresult: TempId,
    x: Value,
    qbits: u32,
    query: ValueSet,
    pair_rhs: Value,
    pair_phi: InstId,
    pair_ty: Type,
    pair_pred: ComparePredicate,
    on_true: BlockId,
    on_false: BlockId,
    x_phi: InstId,
    preds_begin: u32,
    preds_end: u32,
}

#[allow(clippy::too_many_arguments)]
fn switch_values_in<'a>(
    cache: &'a RefCell<IntegerMap<SwitchValues>>,
    counted: bool,
    edits: u32,
    sw: &Instruction,
    id: InstId,
    bits: u32,
    operands: &[Value],
    literals: &[Literal],
) -> Result<RefMut<'a, SwitchValues>, BadAlloc> {
    // The RefCell guards the C++ mutable cache; no entry borrow spans rehash.
    let mut v = match RefMut::filter_map(cache.borrow_mut(), |map| map.subscript(id).ok()) {
        Ok(value) => value,
        Err(_) => return Err(BadAlloc),
    };
    if counted && v.checked == edits && v.bits == bits {
        return Ok(v);
    }
    if !v.current(operands, sw, bits) {
        crate::compat::cpp_try!(v.read(operands, literals, sw, bits));
    }
    v.checked = if counted { edits } else { 0 };
    Ok(v)
}

/// The tables that the value-chain queries read, lent as one record so that
/// a query passes a single reference.
#[derive(Clone, Copy)]
struct ValueTables<'i, 't, 'a> {
    parameter_count: u32,
    tmps: IndexSpace<'t>,
    temps: DenseSlice<'t, 'a, Temp>,
    insts: IndexSpace<'i>,
    instructions: DenseSlice<'i, 'a, Instruction>,
    literals: &'a [Literal],
    /// Whether a copy that keeps a value's bits under another type is
    /// followed to the value copied.
    puns: bool,
}

/// ValueTables and what an edge fact reads besides.
#[derive(Clone, Copy)]
struct EdgeTables<'b, 'i, 't, 'a> {
    values: ValueTables<'i, 't, 'a>,
    blocks: DenseSlice<'b, 'a, Block>,
    operands: &'a [Value],
    switch_values: &'a RefCell<IntegerMap<SwitchValues>>,
    counted: bool,
    edits: u32,
}

fn stripped_dense(
    tables: &ValueTables<'_, '_, '_>,
    mut v: Value,
    chain: &mut Vec<Extension>,
) -> Result<Value, BadAlloc> {
    chain.clear();
    while v.is(ValueKind::Temp) && v.index >= tables.parameter_count && chain.len() < 4 {
        let Some(vt) = tables.tmps.get(v.index) else {
            break;
        };
        let Some(d) = tables.insts.next_link(tables.temps[vt].def) else {
            break;
        };
        let inst = &tables.instructions[d];
        let sum = BinaryOp(inst.sub);
        let width = if inst.r#type.is_integer() {
            value_bits(inst.r#type)
        } else {
            0
        };
        if inst.op == Opcode::Binary
            && (sum == BinaryOp::Add || sum == BinaryOp::Sub)
            && width != 0
            && inst.ops[0].is(ValueKind::Temp)
            && inst.ops[1].is(ValueKind::Integer)
        {
            let Some(lit) = tables.literals.get(inst.ops[1].index as usize) else {
                break;
            };
            let k = lit.low;
            crate::compat::cpp_try!(vector::push(
                chain,
                Extension {
                    from: width,
                    to: width,
                    sign: false,
                    add: (if sum == BinaryOp::Add {
                        k
                    } else {
                        0u64.wrapping_sub(k)
                    }) & ones(width),
                },
            ));
            v = inst.ops[0];
            continue;
        }
        if tables.puns
            && inst.op == Opcode::Copy
            && inst.ops[0].is(ValueKind::Temp)
            && let Some(source) = tables.tmps.get(inst.ops[0].index)
            && value_bits(inst.r#type) != 0
            && value_bits(tables.temps[source].r#type) == value_bits(inst.r#type)
        {
            // The same bits under another type, as an integer field read
            // as the pointer it holds: a fact about either is a fact about
            // both.
            v = inst.ops[0];
            continue;
        }
        if inst.op != Opcode::Convert {
            break;
        }
        let op = ConvertOp(inst.sub);
        let src_type = convert_source_type(inst);
        let from = value_bits(src_type);
        let to = value_bits(inst.r#type);
        if (op != ConvertOp::ZExt && op != ConvertOp::SExt)
            || from == 0
            || to == 0
            || from >= to
            || !src_type.is_integer()
            || !inst.r#type.is_integer()
        {
            break;
        }
        crate::compat::cpp_try!(vector::push(
            chain,
            Extension {
                from,
                to,
                sign: op == ConvertOp::SExt,
                add: 0,
            },
        ));
        v = inst.ops[0];
    }
    Ok(v)
}

fn related_dense(
    tables: &ValueTables<'_, '_, '_>,
    cx: Value,
    mut f: ValueSet,
    bits: u32,
    v: Value,
    vbits: u32,
) -> Result<ValueSet, BadAlloc> {
    let unknown = ValueSet {
        lost: true,
        ..ValueSet::default()
    };
    if cx == v {
        return Ok(if bits == vbits { f } else { unknown });
    }
    let mut down = Vec::new();
    let mut up = Vec::new();
    let a = crate::compat::cpp_try!(stripped_dense(tables, cx, &mut down));
    let b = crate::compat::cpp_try!(stripped_dense(tables, v, &mut up));
    if a != b {
        return Ok(unknown);
    }
    let mut w = bits;
    for e in &down {
        if e.to != w {
            return Ok(unknown);
        }
        f = if e.from == e.to {
            shifted(f, 0u64.wrapping_sub(e.add), w)
        } else {
            unextended(f, e.from, e.to, e.sign)
        };
        w = e.from;
    }
    for e in up.iter().rev() {
        if e.from != w {
            return Ok(unknown);
        }
        f = if e.from == e.to {
            shifted(f, e.add, w)
        } else {
            extended(f, e.from, e.to, e.sign)
        };
        w = e.to;
    }
    Ok(if w == vbits { f } else { unknown })
}

fn edge_fact_dense<'b>(
    tables: &EdgeTables<'b, '_, '_, '_>,
    cur: ValidIdx<'b>,
    to: ValidIdx<'b>,
) -> Result<Option<(Value, ValueSet, u32)>, BadAlloc> {
    let values = &tables.values;
    let Some(t) = values.insts.next_link(tables.blocks[cur].last) else {
        return Ok(None);
    };
    let br = &values.instructions[t];
    if br.op == Opcode::Switch && br.ops[0].is(ValueKind::Temp) {
        let Some(bt) = values.tmps.get(br.ops[0].index) else {
            return Ok(None);
        };
        let bits = value_bits(values.temps[bt].r#type);
        if bits == 0 {
            return Ok(None);
        }
        let values = crate::compat::cpp_try!(switch_values_in(
            tables.switch_values,
            tables.counted,
            tables.edits,
            br,
            t.raw(),
            bits,
            tables.operands,
            values.literals,
        ));
        if !values.reaches(to.raw()) {
            return Ok(None);
        }
        return Ok(Some((br.ops[0], values.to(to.raw()), bits)));
    }
    if br.op != Opcode::Branch
        || br.ops[1].index == br.ops[2].index
        || !br.ops[0].is(ValueKind::Temp)
        || (br.ops[1].index != to.raw() && br.ops[2].index != to.raw())
    {
        return Ok(None);
    }
    let taken = br.ops[1].index == to.raw();
    let c = br.ops[0];
    let Some(ct) = values.tmps.get(c.index) else {
        return Ok(None);
    };
    let d = if c.index < values.parameter_count {
        None
    } else {
        values.insts.next_link(values.temps[ct].def)
    };
    if let Some(d_idx) = d {
        let cmp = &values.instructions[d_idx];
        if cmp.op == Opcode::Compare && !cmp.r#type.is_float() {
            let (mut a, mut k) = (cmp.ops[0], cmp.ops[1]);
            let mut p = ComparePredicate(cmp.sub);
            if !a.is(ValueKind::Temp) {
                mem::swap(&mut a, &mut k);
                p = swapped(p);
            }
            let mut kc = EMPTY;
            let bits = value_bits(cmp.r#type);
            if bits != 0
                && a.is(ValueKind::Temp)
                && literal_constant_in(values.literals, k, &mut kc)
                && kc.kind == ValueKind::Integer
            {
                let f = admitted(if taken { p } else { inverted(p) }, kc.bits.low, bits);
                return Ok(Some((a, f, bits)));
            }
            return Ok(None);
        }
    }
    let bits = value_bits(values.temps[ct].r#type);
    if bits == 0 {
        return Ok(None);
    }
    let f = admitted(
        if taken {
            ComparePredicate::Ne
        } else {
            ComparePredicate::Eq
        },
        0,
        bits,
    );
    Ok(Some((c, f, bits)))
}

#[inline(always)]
fn edge_related_dense<'b>(
    tables: &EdgeTables<'b, '_, '_, '_>,
    cur: ValidIdx<'b>,
    to: ValidIdx<'b>,
    v: Value,
    qbits: u32,
) -> Result<Option<ValueSet>, BadAlloc> {
    let Some((cx, f, bits)) = crate::compat::cpp_try!(edge_fact_dense(tables, cur, to)) else {
        return Ok(None);
    };
    Ok(Some(crate::compat::cpp_try!(related_dense(
        &tables.values,
        cx,
        f,
        bits,
        v,
        qbits,
    ))))
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn on_edge_dense<'i, 't>(
    parameter_count: u32,
    tmps: IndexSpace<'t>,
    temps: DenseSlice<'t, '_, Temp>,
    insts: IndexSpace<'i>,
    instructions: DenseSlice<'i, '_, Instruction>,
    literals: &mut Vec<Literal>,
    cond: Value,
    taken: bool,
    v: Value,
) -> Result<Value, BadAlloc> {
    if !v.is(ValueKind::Temp) || v.index < parameter_count {
        return Ok(Value::none());
    }
    let c = cond;
    let Some(ct) = tmps.get(c.index) else {
        return Ok(Value::none());
    };
    let ctype = temps[ct].r#type;
    let cdef = insts.next_link(temps[ct].def);
    let compared = cdef.is_some_and(|d| instructions[d].op == Opcode::Compare);
    if v == c {
        return if compared || !taken {
            integer_value_in(
                literals,
                Literal {
                    low: u64::from(taken),
                    high: 0,
                },
            )
        } else {
            Ok(Value::none())
        };
    }
    let Some(vt) = tmps.get(v.index) else {
        return Ok(Value::none());
    };
    if let Some(vdef) = insts.next_link(temps[vt].def) {
        let sel = &instructions[vdef];
        if sel.op == Opcode::Select && sel.ops[0] == c && (ctype.is_integer() || ctype.is_pointer())
        {
            return Ok(sel.ops[if taken { 1 } else { 2 }]);
        }
    }
    let Some(cdef_idx) = cdef else {
        return Ok(Value::none());
    };
    if !compared {
        return Ok(Value::none());
    }
    let cmp = &instructions[cdef_idx];
    let pred = ComparePredicate(cmp.sub);
    let mut kc = EMPTY;
    if (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
        || cmp.r#type.is_float()
        || cmp.r#type.kind() == TypeKind::I128
        || (pred == ComparePredicate::Eq) != taken
        || cmp.ops[0] != v
        || !literal_constant_in(literals, cmp.ops[1], &mut kc)
        || kc.kind != ValueKind::Integer
        || temps[vt].r#type != cmp.r#type
    {
        return Ok(Value::none());
    }
    Ok(cmp.ops[1])
}

#[inline(always)]
fn set_known<'t>(
    t: ValidIdx<'t>,
    v: Value,
    known: &mut DenseSliceMut<'t, '_, Value>,
    undo: &mut BoundedVec<'t, '_>,
) -> Result<(), BadAlloc> {
    if known[t].is(ValueKind::None) {
        known[t] = v;
        crate::compat::cpp_try!(undo.push(t));
    }
    Ok(())
}

struct DomState<'b, 'i, 't, 'a> {
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    parameter_count: u32,
    root: ValidIdx<'b>,
    flags: DenseSlice<'b, 'a, u8>,
    preds: BoundCsr<'b, 'b, 'a>,
    blocks: DenseSlice<'b, 'a, Block>,
    instructions: DenseSliceMut<'i, 'a, Instruction>,
    temps: DenseSlice<'t, 'a, Temp>,
    operands: &'a mut [Value],
    literals: &'a mut Vec<Literal>,
    switch_values: &'a RefCell<IntegerMap<SwitchValues>>,
    edits: &'a mut u32,
    counted: bool,
    known: DenseSliceMut<'t, 'a, Value>,
    unequal: &'a mut Vec<(TempId, Value)>,
    undo: BoundedVec<'t, 'a>,
    ranges: &'a mut Vec<RangeFact<'t>>,
    range_head: DenseSliceMut<'t, 'a, i32>,
    rels: &'a mut Vec<RelFact>,
    track_rels: bool,
    o3: bool,
    chain: &'a mut Vec<Extension>,
    changed: bool,
}

impl<'b, 'i, 't> DomState<'b, 'i, 't, '_> {
    fn enter(&mut self, b: ValidIdx<'b>) -> Result<(), BadAlloc> {
        if b == self.root || self.flags[b] & BF_HANDLER != 0 {
            return Ok(());
        }
        let b_preds = self.preds.row(b);
        if b_preds.len() != 1 {
            return Ok(());
        }
        let p = b_preds[0];
        let t = self.insts.next_link(self.blocks[p].last);
        let tables = EdgeTables {
            values: ValueTables {
                parameter_count: self.parameter_count,
                tmps: self.tmps,
                temps: self.temps,
                insts: self.insts,
                instructions: self.instructions.as_ref(),
                literals: self.literals,
                puns: self.o3,
            },
            blocks: self.blocks,
            operands: self.operands,
            switch_values: self.switch_values,
            counted: self.counted,
            edits: *self.edits,
        };
        let fact = crate::compat::cpp_try!(edge_fact_dense(&tables, p, b));
        if let Some((cx, admits, fact_bits)) = fact
            && !admits.lost
            && admits.n != 0
        {
            let root = crate::compat::cpp_try!(stripped_dense(&tables.values, cx, self.chain));
            if root.is(ValueKind::Temp)
                && let Some(rt) = self.tmps.get(root.index)
            {
                crate::compat::cpp_try!(vector::push(
                    self.ranges,
                    RangeFact {
                        root: rt,
                        cx,
                        f: admits,
                        bits: fact_bits,
                        prev: self.range_head[rt],
                    },
                ));
                self.range_head[rt] = (self.ranges.len() - 1) as i32;
            }
        }
        let Some(t_idx) = t else {
            return Ok(());
        };
        let br = self.instructions[t_idx];
        if br.op != Opcode::Branch
            || br.ops[1].index == br.ops[2].index
            || !br.ops[0].is(ValueKind::Temp)
        {
            return Ok(());
        }
        let Some(c_idx) = self.tmps.get(br.ops[0].index) else {
            return Ok(());
        };
        let taken = br.ops[1].index == b.raw();
        let mut i = self.blocks[p].first;
        while let Some(idx) = self.insts.next_link(i) {
            let sel = &self.instructions[idx];
            let sel_next = sel.next;
            if sel.op == Opcode::Select
                && sel.ops[0] == br.ops[0]
                && let Some(sel_res) = self.tmps.get(sel.result)
            {
                let arm = crate::compat::cpp_try!(on_edge_dense(
                    self.parameter_count,
                    self.tmps,
                    self.temps,
                    self.insts,
                    self.instructions.as_ref(),
                    self.literals,
                    br.ops[0],
                    taken,
                    Value::temp(sel_res.raw()),
                ));
                if !arm.is(ValueKind::None) {
                    crate::compat::cpp_try!(set_known(
                        sel_res,
                        arm,
                        &mut self.known,
                        &mut self.undo,
                    ));
                }
            }
            i = sel_next;
        }
        let (def, ty) = (
            self.insts.next_link(self.temps[c_idx].def),
            self.temps[c_idx].r#type,
        );
        if !(ty.is_integer() || ty.is_pointer()) || ty.kind() == TypeKind::I128 {
            return Ok(());
        }
        let Some(def_idx) = def.filter(|&d| self.instructions[d].op == Opcode::Compare) else {
            if !taken {
                let zero = crate::compat::cpp_try!(integer_value_in(
                    self.literals,
                    Literal { low: 0, high: 0 },
                ));
                crate::compat::cpp_try!(set_known(c_idx, zero, &mut self.known, &mut self.undo));
            } else {
                let zero = crate::compat::cpp_try!(integer_value_in(
                    self.literals,
                    Literal { low: 0, high: 0 },
                ));
                crate::compat::cpp_try!(vector::push(self.unequal, (c_idx.raw(), zero)));
            }
            return Ok(());
        };
        let taken_lit = crate::compat::cpp_try!(integer_value_in(
            self.literals,
            Literal {
                low: u64::from(taken),
                high: 0,
            },
        ));
        crate::compat::cpp_try!(set_known(c_idx, taken_lit, &mut self.known, &mut self.undo));
        let cmp = &self.instructions[def_idx];
        let pred = ComparePredicate(cmp.sub);
        if self.track_rels
            && !cmp.r#type.is_float()
            && cmp.r#type.kind() != TypeKind::I128
            && cmp.ops[0].is(ValueKind::Temp)
            && cmp.ops[1].is(ValueKind::Temp)
            && cmp.ops[0].index != cmp.ops[1].index
        {
            let eff = if taken { pred } else { inverted(pred) };
            let (a, b, p) = canonical_pair(cmp.ops[0].index, cmp.ops[1].index, eff);
            crate::compat::cpp_try!(vector::push(
                self.rels,
                RelFact {
                    a,
                    b,
                    ty: cmp.r#type,
                    pred: p,
                },
            ));
        }
        if (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
            || cmp.r#type.is_float()
            || cmp.r#type.kind() == TypeKind::I128
        {
            return Ok(());
        }
        let (mut x, mut k) = (cmp.ops[0], cmp.ops[1]);
        let mut bits = Literal { low: 0, high: 0 };
        if !x.is(ValueKind::Temp) {
            mem::swap(&mut x, &mut k);
        }
        if !x.is(ValueKind::Temp) {
            return Ok(());
        }
        let Some(xt) = self.tmps.get(x.index) else {
            return Ok(());
        };
        if !literal_of(self.literals, k, &mut bits) || self.temps[xt].r#type != cmp.r#type {
            return Ok(());
        }
        if (pred == ComparePredicate::Eq) == taken {
            crate::compat::cpp_try!(set_known(xt, k, &mut self.known, &mut self.undo));
        } else {
            crate::compat::cpp_try!(vector::push(self.unequal, (xt.raw(), k)));
        }
        Ok(())
    }

    fn pair_query(
        &self,
        ty: Type,
        pred: ComparePredicate,
        x: Value,
        k: Value,
    ) -> Option<(TempId, TempId, ComparePredicate)> {
        if k.is(ValueKind::Temp) {
            return (x.index != k.index).then(|| canonical_pair(x.index, k.index, pred));
        }
        // A wrapping difference or XOR is zero exactly when its operands
        // are equal. Query the dominating relation without rewriting the
        // arithmetic: a later path can still need the remaining length.
        if !self.o3
            || !ty.is_integer()
            || !k.is(ValueKind::Integer)
            || x.index < self.parameter_count
        {
            return None;
        }
        let test = match (
            pred,
            normalize_integer(ty, self.literals[k.index as usize]).low,
        ) {
            (ComparePredicate::Eq | ComparePredicate::Ule, 0) | (ComparePredicate::Ult, 1) => {
                ComparePredicate::Eq
            }
            (ComparePredicate::Ne | ComparePredicate::Ugt, 0) | (ComparePredicate::Uge, 1) => {
                ComparePredicate::Ne
            }
            _ => return None,
        };
        let def = self
            .insts
            .next_link(self.temps[self.tmps.get(x.index)?].def)?;
        let d = &self.instructions[def];
        let [a, b, _] = d.ops;
        (d.op == Opcode::Binary
            && matches!(BinaryOp(d.sub), BinaryOp::Sub | BinaryOp::Xor)
            && d.r#type == ty
            && a.is(ValueKind::Temp)
            && b.is(ValueKind::Temp)
            && a.index != b.index)
            .then(|| canonical_pair(a.index, b.index, test))
    }

    fn rewrite(&mut self, b: ValidIdx<'b>) -> Result<(), BadAlloc> {
        let mut i = self.blocks[b].first;
        while let Some(idx) = self.insts.next_link(i) {
            let inst_ref = &mut self.instructions[idx];
            let (op, next) = (inst_ref.op, inst_ref.next);
            if op == Opcode::Phi {
                i = next;
                continue;
            }
            if !self.undo.is_empty() {
                let known = self.known.as_ref();
                let tmps = self.tmps;
                for v in &mut inst_ref.ops {
                    if v.is(ValueKind::Temp)
                        && let Some(vt) = tmps.get(v.index)
                        && !known[vt].is(ValueKind::None)
                    {
                        *v = known[vt];
                        self.changed = true;
                        if op == Opcode::Switch {
                            *self.edits = self.edits.wrapping_add(1);
                        }
                    }
                }
                if inst_ref.extra_count != 0 {
                    let start = inst_ref.extra_first as usize;
                    let end = start + inst_ref.extra_count as usize;
                    if let Some(extra) = self.operands.get_mut(start..end) {
                        for v in extra {
                            if v.is(ValueKind::Temp)
                                && let Some(vt) = tmps.get(v.index)
                                && !known[vt].is(ValueKind::None)
                            {
                                *v = known[vt];
                                self.changed = true;
                                if op == Opcode::Switch {
                                    *self.edits = self.edits.wrapping_add(1);
                                }
                            }
                        }
                    }
                }
            }
            if op != Opcode::Compare
                || inst_ref.r#type.is_float()
                || inst_ref.r#type.kind() == TypeKind::I128
            {
                i = next;
                continue;
            }
            let Some(res_idx) = self.tmps.get(inst_ref.result) else {
                i = next;
                continue;
            };
            let inst = *inst_ref;
            let mut pred = ComparePredicate(inst.sub);
            let (mut x, mut k) = (inst.ops[0], inst.ops[1]);
            if !x.is(ValueKind::Temp) {
                mem::swap(&mut x, &mut k);
                pred = swapped(pred);
            }
            if self.known[res_idx].is(ValueKind::None) && x.is(ValueKind::Temp) {
                if !self.rels.is_empty()
                    && let Some((qa, qb, qpred)) = self.pair_query(inst.r#type, pred, x, k)
                {
                    let mut checked = 0u32;
                    let (mut unsigned, mut signed) = (0b111u8, 0b111u8);
                    for &f in self.rels.iter().rev() {
                        checked += 1;
                        if checked > 32 {
                            break;
                        }
                        if f.a == qa && f.b == qb && f.ty == inst.r#type {
                            // Every recorded fact holds here, so at -O3 the
                            // orders they leave possible are intersected.
                            let holds = if self.o3 {
                                let (u, s) = pair_orders(f.pred);
                                unsigned &= u;
                                signed &= s;
                                orders_decide(unsigned, signed, qpred)
                            } else {
                                pair_decided_by(f.pred, qpred)
                            };
                            if holds >= 0 {
                                let lit = crate::compat::cpp_try!(integer_value_in(
                                    self.literals,
                                    Literal {
                                        low: u64::from(holds != 0),
                                        high: 0,
                                    },
                                ));
                                crate::compat::cpp_try!(set_known(
                                    res_idx,
                                    lit,
                                    &mut self.known,
                                    &mut self.undo,
                                ));
                                break;
                            }
                        }
                    }
                }
                if self.o3
                    && k.is(ValueKind::Temp)
                    && x.index != k.index
                    && self.known[res_idx].is(ValueKind::None)
                    && inst.r#type.is_integer()
                    && (!self.rels.is_empty()
                        || !self.unequal.is_empty()
                        || !self.ranges.is_empty())
                    && let Some(holds) =
                        crate::compat::cpp_try!(self.derived_unsigned_pair(inst.r#type, pred, x, k))
                {
                    let lit = crate::compat::cpp_try!(integer_value_in(
                        self.literals,
                        Literal {
                            low: u64::from(holds),
                            high: 0,
                        },
                    ));
                    crate::compat::cpp_try!(set_known(
                        res_idx,
                        lit,
                        &mut self.known,
                        &mut self.undo,
                    ));
                }
            }
            let mut bits = Literal { low: 0, high: 0 };
            if !x.is(ValueKind::Temp) || !literal_of(self.literals, k, &mut bits) {
                i = next;
                continue;
            }
            let qbits = value_bits(inst.r#type);
            if !self.ranges.is_empty() && qbits != 0 && self.known[res_idx].is(ValueKind::None) {
                let tables = ValueTables {
                    parameter_count: self.parameter_count,
                    tmps: self.tmps,
                    temps: self.temps,
                    insts: self.insts,
                    instructions: self.instructions.as_ref(),
                    literals: self.literals,
                    puns: self.o3,
                };
                let root = crate::compat::cpp_try!(stripped_dense(&tables, x, self.chain));
                let query = admitted(pred, bits.low, qbits);
                let mut tried = 0;
                let mut r = if root.is(ValueKind::Temp)
                    && let Some(rt) = self.tmps.get(root.index)
                {
                    self.range_head[rt]
                } else {
                    -1
                };
                while r >= 0 && tried < kRangeFacts {
                    let Some(&fact) = self.ranges.get(r as usize) else {
                        break;
                    };
                    let tables = ValueTables {
                        parameter_count: self.parameter_count,
                        tmps: self.tmps,
                        temps: self.temps,
                        insts: self.insts,
                        instructions: self.instructions.as_ref(),
                        literals: self.literals,
                        puns: self.o3,
                    };
                    let facts = crate::compat::cpp_try!(related_dense(
                        &tables, fact.cx, fact.f, fact.bits, x, qbits,
                    ));
                    let holds = decided_by(facts, query);
                    if holds >= 0 {
                        let lit = crate::compat::cpp_try!(integer_value_in(
                            self.literals,
                            Literal {
                                low: u64::from(holds != 0),
                                high: 0,
                            },
                        ));
                        crate::compat::cpp_try!(set_known(
                            res_idx,
                            lit,
                            &mut self.known,
                            &mut self.undo,
                        ));
                        break;
                    }
                    r = fact.prev;
                    tried += 1;
                }
            }
            if self.unequal.is_empty()
                || (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
            {
                i = next;
                continue;
            }
            for &(t, v) in self.unequal.iter() {
                let mut other = Literal { low: 0, high: 0 };
                if t != x.index
                    || !literal_of(self.literals, v, &mut other)
                    || !same_integer(inst.r#type, bits, other)
                {
                    continue;
                }
                let lit = crate::compat::cpp_try!(integer_value_in(
                    self.literals,
                    Literal {
                        low: u64::from(pred == ComparePredicate::Ne),
                        high: 0,
                    },
                ));
                crate::compat::cpp_try!(set_known(res_idx, lit, &mut self.known, &mut self.undo));
                break;
            }
            i = next;
        }
        Ok(())
    }

    fn bound_nonzero(&mut self, ty: Type, bound: Value) -> Result<bool, BadAlloc> {
        if !bound.is(ValueKind::Temp) {
            return Ok(false);
        }
        for &(t, v) in self.unequal.iter() {
            let mut bits = Literal { low: 0, high: 0 };
            if t == bound.index
                && literal_of(self.literals, v, &mut bits)
                && normalize_integer(ty, bits).low == 0
            {
                return Ok(true);
            }
        }
        let qbits = value_bits(ty);
        if self.ranges.is_empty() || qbits == 0 {
            return Ok(false);
        }
        let tables = ValueTables {
            parameter_count: self.parameter_count,
            tmps: self.tmps,
            temps: self.temps,
            insts: self.insts,
            instructions: self.instructions.as_ref(),
            literals: self.literals,
            puns: self.o3,
        };
        let root = crate::compat::cpp_try!(stripped_dense(&tables, bound, self.chain));
        let query = admitted(ComparePredicate::Ne, 0, qbits);
        let mut r = if root.is(ValueKind::Temp)
            && let Some(rt) = self.tmps.get(root.index)
        {
            self.range_head[rt]
        } else {
            -1
        };
        let mut tried = 0;
        while r >= 0 && tried < kRangeFacts {
            let Some(&fact) = self.ranges.get(r as usize) else {
                break;
            };
            let tables = ValueTables {
                parameter_count: self.parameter_count,
                tmps: self.tmps,
                temps: self.temps,
                insts: self.insts,
                instructions: self.instructions.as_ref(),
                literals: self.literals,
                puns: self.o3,
            };
            let facts = crate::compat::cpp_try!(related_dense(
                &tables, fact.cx, fact.f, fact.bits, bound, qbits,
            ));
            if decided_by(facts, query) == 1 {
                return Ok(true);
            }
            r = fact.prev;
            tried += 1;
        }
        Ok(false)
    }

    fn is_dec_of(&self, ty: Type, neg1: Literal, cand: Value, base: Value) -> bool {
        if !cand.is(ValueKind::Temp) || cand.index < self.parameter_count {
            return false;
        }
        let Some(ct) = self.tmps.get(cand.index) else {
            return false;
        };
        let Some(def) = self.insts.next_link(self.temps[ct].def) else {
            return false;
        };
        let d = self.instructions[def];
        if d.op != Opcode::Binary
            || d.r#type != ty
            || d.ops[0] != base
            || !d.ops[1].is(ValueKind::Integer)
        {
            return false;
        }
        let lit = normalize_integer(ty, self.literals[d.ops[1].index as usize]);
        (BinaryOp(d.sub) == BinaryOp::Sub && lit.low == 1 && lit.high == 0)
            || (BinaryOp(d.sub) == BinaryOp::Add && lit.low == neg1.low && lit.high == neg1.high)
    }

    fn derived_unsigned_pair(
        &mut self,
        ty: Type,
        pred: ComparePredicate,
        x: Value,
        k: Value,
    ) -> Result<Option<bool>, BadAlloc> {
        let neg1 = normalize_integer(
            ty,
            Literal {
                low: u64::MAX,
                high: u64::MAX,
            },
        );
        for (cand, bound, flip) in [(x, k, false), (k, x, true)] {
            if !cand.is(ValueKind::Temp) || cand.index < self.parameter_count {
                continue;
            }
            let Some(ct) = self.tmps.get(cand.index) else {
                continue;
            };
            let Some(def) = self.insts.next_link(self.temps[ct].def) else {
                continue;
            };
            let d = self.instructions[def];
            if d.op != Opcode::Binary || d.r#type != ty {
                continue;
            }
            let fact = if flip {
                ComparePredicate::Ugt
            } else {
                ComparePredicate::Ult
            };
            let holds = pair_decided_by(fact, pred);
            if holds < 0 {
                continue;
            }
            if BinaryOp(d.sub) == BinaryOp::Sub && self.is_dec_of(ty, neg1, d.ops[0], bound) {
                let idx = d.ops[1];
                let mut proven = false;
                if idx.is(ValueKind::Temp) && idx.index != bound.index && !self.rels.is_empty() {
                    let (qa, qb, q_ult) =
                        canonical_pair(idx.index, bound.index, ComparePredicate::Ult);
                    let mut checked = 0u32;
                    for &f in self.rels.iter().rev() {
                        checked += 1;
                        if checked > 32 {
                            break;
                        }
                        if f.a == qa
                            && f.b == qb
                            && f.ty == ty
                            && pair_decided_by(f.pred, q_ult) == 1
                        {
                            proven = true;
                            break;
                        }
                    }
                } else if idx.is(ValueKind::Integer)
                    && normalize_integer(ty, self.literals[idx.index as usize]).low == 0
                {
                    proven = self.bound_nonzero(ty, bound)?;
                }
                if proven {
                    return Ok(Some(holds != 0));
                }
            }
            if BinaryOp(d.sub) == BinaryOp::And
                && (self.is_dec_of(ty, neg1, d.ops[0], bound)
                    || self.is_dec_of(ty, neg1, d.ops[1], bound))
                && self.bound_nonzero(ty, bound)?
            {
                return Ok(Some(holds != 0));
            }
        }
        Ok(None)
    }

    fn visit(&mut self, b: ValidIdx<'b>, stack: &mut Vec<DomFrame<'b>>) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::push(
            stack,
            DomFrame {
                block: b,
                child: 0,
                undo: self.undo.len(),
                unequal: self.unequal.len(),
                ranges: self.ranges.len(),
                rels: self.rels.len(),
            },
        ));
        crate::compat::cpp_try!(self.enter(b));
        if !self.undo.is_empty()
            || !self.unequal.is_empty()
            || !self.ranges.is_empty()
            || !self.rels.is_empty()
        {
            crate::compat::cpp_try!(self.rewrite(b));
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn note_use_dom<'b, 't>(
    v_idx: ValidIdx<'t>,
    at: ValidIdx<'b>,
    dom_in: DenseSlice<'b, '_, u32>,
    dom_out: DenseSlice<'b, '_, u32>,
    rpo: DenseSlice<'b, '_, u32>,
    idom: DenseSlice<'b, '_, OptIdx<'b>>,
    use_dom: &mut DenseSliceMut<'t, '_, OptIdx<'b>>,
) {
    let Some(mut a) = use_dom[v_idx].get() else {
        use_dom[v_idx] = at.opt();
        return;
    };
    let mut b = at;
    if a == b || (dom_in[a] <= dom_in[b] && dom_out[b] <= dom_out[a]) {
        return;
    }
    if dom_in[b] <= dom_in[a] && dom_out[a] <= dom_out[b] {
        use_dom[v_idx] = b.opt();
        return;
    }
    while a != b {
        while rpo[a] > rpo[b] {
            a = idom[a].expect_valid();
        }
        while rpo[b] > rpo[a] {
            b = idom[b].expect_valid();
        }
    }
    use_dom[v_idx] = a.opt();
}

struct JumpThreading<'a, 'ctx> {
    // The source's c_; its body and cfg_ (which aliases c_.cfg) are reached
    // through the context's members.
    c: &'a mut FunctionContext<'ctx>,
    switch_values: RefCell<IntegerMap<SwitchValues>>,
    edits: u32,
    counted: bool,
    scratch: Vec<Value>,
    local: Vec<u32>,
    local_stamp: Vec<u32>,
    slot_of: Vec<u32>,
    inputs: Vec<Value>,
    mark: Vec<u32>,
    phi_pos: Vec<u32>,
    use_dom: Vec<BlockId>,
    read_past: Vec<u8>,
    accessed: Vec<(BlockId, TempId)>,
    accessed_built: bool,
    loop_mark: Vec<u32>,
    loop_work: Vec<BlockId>,
    loop_header: BlockId,
    heads_loop: bool,
    loop_epoch: u32,
    loop_entries: u32,
    epoch: u32,
    demoted: u32,
    touched: bool,
    moved: bool,
    // Set for the second walk of known_compares, which decides constant
    // inputs alone.
    literal_only: bool,
}
/// The working vectors of a run, empty. A thread keeps them from one function
/// to the next.
#[derive(Default)]
struct Buffers {
    scratch: Vec<Value>,
    local: Vec<u32>,
    local_stamp: Vec<u32>,
    slot_of: Vec<u32>,
    inputs: Vec<Value>,
    mark: Vec<u32>,
    phi_pos: Vec<u32>,
    use_dom: Vec<BlockId>,
    read_past: Vec<u8>,
    accessed: Vec<(BlockId, TempId)>,
    loop_mark: Vec<u32>,
    loop_work: Vec<BlockId>,
}
thread_local! {
    static BUFFERS: RefCell<Buffers> = RefCell::default();
}
impl Drop for JumpThreading<'_, '_> {
    fn drop(&mut self) {
        fn emptied<T>(from: &mut Vec<T>) -> Vec<T> {
            from.clear();
            mem::take(from)
        }
        let buffers = Buffers {
            scratch: emptied(&mut self.scratch),
            local: emptied(&mut self.local),
            local_stamp: emptied(&mut self.local_stamp),
            slot_of: emptied(&mut self.slot_of),
            inputs: emptied(&mut self.inputs),
            mark: emptied(&mut self.mark),
            phi_pos: emptied(&mut self.phi_pos),
            use_dom: emptied(&mut self.use_dom),
            read_past: emptied(&mut self.read_past),
            accessed: emptied(&mut self.accessed),
            loop_mark: emptied(&mut self.loop_mark),
            loop_work: emptied(&mut self.loop_work),
        };
        BUFFERS.with(|kept| kept.replace(buffers));
    }
}
impl HeldBody for JumpThreading<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.c.body
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.c.body
    }
}
impl<'a, 'ctx> JumpThreading<'a, 'ctx> {
    fn dominating_facts(&mut self) -> Result<bool, BadAlloc> {
        self.edits = self.edits.wrapping_add(1);
        self.counted = true;
        crate::compat::cpp_try!(self.c.ensure_dom());
        let changed = crate::compat::cpp_try!(IndexSpace::with3(
            self.c.cfg.block_count as usize,
            self.c.body.instructions.len(),
            self.c.body.temps.len(),
            |blks, insts, tmps| -> Result<bool, BadAlloc> {
                let mut known_buf = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut known_buf, tmps.len(), Value::none()));
                let mut unequal = Vec::<(TempId, Value)>::new();
                let mut undo_buf = Vec::new();
                let mut changed = false;
                let mut ranges = Vec::<RangeFact<'_>>::new();
                let mut range_head_buf = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut range_head_buf, tmps.len(), -1i32));
                let mut rels = Vec::<RelFact>::new();
                let track_rels = self.c.level >= 2;
                let o3 = self.c.level >= 3;
                let mut chain = Vec::new();
                let cfg = &self.c.cfg;
                let body = &mut self.c.body.0;
                let flags = blks.slice(&cfg.flags);
                let preds = cfg.pred.bind(blks, blks);
                let tree = cfg.tree.csr.bind(blks, blks);
                let rpo = cfg.rpo.bind(blks);
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice_mut(&mut body.instructions);
                let temps = tmps.slice(&body.temps);
                let operands = body.operands.as_mut_slice();
                let literals = &mut body.literals;
                let parameter_count = body.parameter_count;
                {
                    let inst_ref = instructions.as_ref();
                    for &p_raw in &body.layout {
                        let Some(p) = blks.get(p_raw) else {
                            continue;
                        };
                        if flags[p] & BF_REACHABLE == 0 {
                            continue;
                        }
                        let Some(t) = insts.next_link(blocks[p].last) else {
                            continue;
                        };
                        let br = &inst_ref[t];
                        if br.op != Opcode::Branch
                            || br.ops[1].index == br.ops[2].index
                            || !br.ops[0].is(ValueKind::Temp)
                        {
                            continue;
                        }
                        let br_ops = br.ops;
                        for side in 1..=2 {
                            let Some(succ_b) = blks.get(br_ops[side].index) else {
                                continue;
                            };
                            let mut i = blocks[succ_b].first;
                            while let Some(phi_idx) = insts.next_link(i) {
                                let phi = &inst_ref[phi_idx];
                                if phi.op != Opcode::Phi {
                                    break;
                                }
                                let start = phi.extra_first as usize;
                                let end = start + (phi.extra_count & !1) as usize;
                                let phi_type = phi.r#type;
                                let phi_next = phi.next;
                                if let Some(extra) = operands.get_mut(start..end) {
                                    for pair in extra.as_chunks_mut::<2>().0 {
                                        if pair[0].index == p_raw {
                                            let input = pair[1];
                                            let decided = crate::compat::cpp_try!(on_edge_dense(
                                                parameter_count,
                                                tmps,
                                                temps,
                                                insts,
                                                inst_ref,
                                                literals,
                                                br_ops[0],
                                                side == 1,
                                                input,
                                            ));
                                            if !decided.is(ValueKind::None) && decided != input {
                                                pair[1] = crate::compat::cpp_try!(phi_input_in(
                                                    literals, phi_type, decided,
                                                ));
                                                changed = true;
                                            }
                                        }
                                    }
                                }
                                i = phi_next;
                            }
                        }
                    }
                }
                let root = rpo.first().copied().must();
                let mut stack = Vec::<DomFrame<'_>>::new();
                let mut state = DomState {
                    insts,
                    tmps,
                    parameter_count,
                    root,
                    flags,
                    preds,
                    blocks,
                    instructions,
                    temps,
                    operands,
                    literals,
                    switch_values: &self.switch_values,
                    edits: &mut self.edits,
                    counted: self.counted,
                    known: tmps.slice_mut(&mut known_buf),
                    unequal: &mut unequal,
                    undo: tmps.bounded_vec(&mut undo_buf),
                    ranges: &mut ranges,
                    range_head: tmps.slice_mut(&mut range_head_buf),
                    rels: &mut rels,
                    track_rels,
                    o3,
                    chain: &mut chain,
                    changed,
                };
                crate::compat::cpp_try!(state.visit(root, &mut stack));
                while let Some(top) = stack.last_mut() {
                    let children = tree.row(top.block);
                    if let Some(&child) = children.get(top.child as usize) {
                        top.child += 1;
                        crate::compat::cpp_try!(state.visit(child, &mut stack));
                        continue;
                    }
                    let top = *top;
                    while state.undo.len() > top.undo {
                        if let Some(t) = state.undo.pop() {
                            state.known[t] = Value::none();
                        }
                    }
                    state.unequal.truncate(top.unequal);
                    while state.ranges.len() > top.ranges {
                        if let Some(last) = state.ranges.pop() {
                            state.range_head[last.root] = last.prev;
                        }
                    }
                    state.rels.truncate(top.rels);
                    stack.pop();
                }
                Ok(state.changed)
            },
        ));
        self.counted = false;
        Ok(changed)
    }
    fn nonzero_phis(&mut self) -> Result<bool, BadAlloc> {
        IndexSpace::with3(
            self.c.cfg.block_count as usize,
            self.c.body.instructions.len(),
            self.c.body.temps.len(),
            |blks, insts, tmps| -> Result<bool, BadAlloc> {
                let mut nonzero_buf = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut nonzero_buf, tmps.len(), 0u8));
                let mut phis_buf = Vec::new();
                let mut nonzero = tmps.slice_mut(&mut nonzero_buf);
                {
                    let body = &*self.c.body;
                    let cfg = &self.c.cfg;
                    let flags = blks.slice(&cfg.flags);
                    let blocks = blks.slice(&body.blocks);
                    let instructions = insts.slice(&body.instructions);
                    let temps = tmps.slice(&body.temps);
                    let operands = body.operands.as_slice();
                    let literals = body.literals.as_slice();
                    let mut phis = tmps.bounded_vec(&mut phis_buf);
                    for &b_raw in &body.layout {
                        let Some(b) = blks.get(b_raw) else {
                            continue;
                        };
                        if flags[b] & BF_REACHABLE == 0 {
                            continue;
                        }
                        if let Some(t) = insts.next_link(blocks[b].last) {
                            let br = &instructions[t];
                            if br.op == Opcode::Branch {
                                let v = tested_dense(tmps, temps, insts, instructions, br);
                                crate::compat::cpp_try!(add_nonzero_phi(
                                    tmps,
                                    temps,
                                    insts,
                                    instructions,
                                    v,
                                    &mut nonzero,
                                    &mut phis,
                                ));
                            }
                        }
                    }
                    let mut k = 0;
                    while k < phis.len() && phis.len() <= kNonzeroPhis {
                        let phi_t = phis.as_slice()[k];
                        if let Some(def) = insts.next_link(temps[phi_t].def) {
                            let phi = &instructions[def];
                            let start = phi.extra_first as usize;
                            let end = start + (phi.extra_count & !1) as usize;
                            if let Some(extra) = operands.get(start..end) {
                                for pair in extra.as_chunks::<2>().0 {
                                    crate::compat::cpp_try!(add_nonzero_phi(
                                        tmps,
                                        temps,
                                        insts,
                                        instructions,
                                        pair[1],
                                        &mut nonzero,
                                        &mut phis,
                                    ));
                                }
                            }
                        }
                        k += 1;
                    }
                    if phis.is_empty() || phis.len() > kNonzeroPhis {
                        return Ok(false);
                    }
                    let program = self.c.program();
                    let preds = cfg.pred.bind(blks, blks);
                    let idom = cfg.idom.bind_dense(blks, blks);
                    let mut dropped = true;
                    while dropped {
                        dropped = false;
                        for &block_raw in &body.layout {
                            let Some(block) = blks.get(block_raw) else {
                                continue;
                            };
                            let mut id = blocks[block].first;
                            while let Some(idx) = insts.next_link(id) {
                                let phi = &instructions[idx];
                                if phi.op != Opcode::Phi {
                                    break;
                                }
                                if let Some(res) = tmps.get(phi.result)
                                    && nonzero[res] != 0
                                {
                                    let start = phi.extra_first as usize;
                                    let end = start + (phi.extra_count & !1) as usize;
                                    if let Some(extra) = operands.get(start..end) {
                                        for pair in extra.as_chunks::<2>().0 {
                                            if let Some(p) = blks.get(pair[0].index)
                                                && flags[p] & BF_REACHABLE != 0
                                                && !input_holds_nonzero(
                                                    program,
                                                    blocks,
                                                    insts,
                                                    instructions,
                                                    tmps,
                                                    temps,
                                                    literals,
                                                    preds,
                                                    idom,
                                                    nonzero.as_ref(),
                                                    pair[1],
                                                    p,
                                                    block,
                                                )
                                            {
                                                nonzero[res] = 0;
                                                dropped = true;
                                                break;
                                            }
                                        }
                                    }
                                }
                                id = phi.next;
                            }
                        }
                    }
                }
                let mut changed = false;
                let cfg = &self.c.cfg;
                let body = &mut self.c.body.0;
                let flags = blks.slice(&cfg.flags);
                let blocks = blks.slice(&body.blocks);
                let mut instructions = insts.slice_mut(&mut body.instructions);
                let temps = tmps.slice(&body.temps);
                let literals = &mut body.literals;
                let nonzero_ref = nonzero.into_shared();
                for &b_raw in &body.layout {
                    let Some(b) = blks.get(b_raw) else {
                        continue;
                    };
                    if flags[b] & BF_REACHABLE == 0 {
                        continue;
                    }
                    let Some(t) = insts.next_link(blocks[b].last) else {
                        continue;
                    };
                    let (v, b1_raw, b2_raw) = {
                        let inst_ref = instructions.as_ref();
                        let br = &inst_ref[t];
                        if br.op != Opcode::Branch || br.ops[1].index == br.ops[2].index {
                            continue;
                        }
                        let v = tested_dense(tmps, temps, insts, inst_ref, br);
                        (v, br.ops[1].index, br.ops[2].index)
                    };
                    if !v.is(ValueKind::Temp) {
                        continue;
                    }
                    let Some(vt) = tmps.get(v.index) else {
                        continue;
                    };
                    if nonzero_ref[vt] == 0 {
                        continue;
                    }
                    let (Some(b1), Some(b2)) = (blks.get(b1_raw), blks.get(b2_raw)) else {
                        continue;
                    };
                    let (through, against) = {
                        let inst_ref = instructions.as_ref();
                        let lit_ref = literals.as_slice();
                        (
                            entered_nonzero_dense(
                                blocks, insts, inst_ref, tmps, temps, lit_ref, v, b, b1,
                            ),
                            entered_nonzero_dense(
                                blocks, insts, inst_ref, tmps, temps, lit_ref, v, b, b2,
                            ),
                        )
                    };
                    if through != against {
                        let literal = crate::compat::cpp_try!(integer_value_in(
                            literals,
                            Literal {
                                low: u64::from(through),
                                high: 0,
                            },
                        ));
                        instructions[t].ops[0] = literal;
                        changed = true;
                    }
                }
                Ok(changed)
            },
        )
    }
    // Both constant-input paths need a phi in the block that branches.
    // LowIR puts all phis first. Check the current layout after general
    // threading, which can split edges and demote phis.
    fn has_phi_test(&self) -> bool {
        let body = self.body();
        body.layout.iter().any(|&b| {
            let block = &body.blocks[b as usize];
            body.instructions
                .get(block.first as usize)
                .is_some_and(|i| i.op == Opcode::Phi)
                && body
                    .instructions
                    .get(block.last as usize)
                    .is_some_and(|i| matches!(i.op, Opcode::Branch | Opcode::Switch))
        })
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        // Each analysis/graph method ends its temporary references before the
        // next.
        crate::compat::cpp_try!(self.c.ensure_cfg());
        let mut changed = crate::compat::cpp_try!(self.dominating_facts());
        changed = crate::compat::cpp_try!(self.nonzero_phis()) || changed;
        if crate::compat::cpp_try!(self.known_edges()) {
            changed = true;
            self.c.invalidate_cfg();
            crate::compat::cpp_try!(self.c.ensure_cfg());
        }
        self.touched = changed;
        let mut counted = false;
        if self.c.level >= 1 {
            if crate::compat::cpp_try!(self.known_compares()) {
                changed = true;
            } else {
                counted = true;
            }
        }
        if !self.has_phi_test() {
            return Ok(changed);
        }
        self.touched = changed;
        self.moved = crate::compat::cpp_try!(self.constant_phis(counted));
        if self.c.level >= 3 && !self.moved && !self.c.large_scalar_graph() {
            // The pass above moves a constant input only while the values
            // its block defines stay private to one arm. Whatever it left
            // threads the general way: the block's definitions are demoted,
            // the edge bypasses the test and promotion merges them again.
            self.literal_only = true;
            let more = self.known_compares();
            self.literal_only = false;
            changed = crate::compat::cpp_try!(more) || changed;
        }
        Ok(self.moved || changed)
    }
}
fn increment(counter: &mut super::telemetry_h::Counter) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        *counter = counter.wrapping_add(1);
    }
    #[cfg(feature = "telemetry-off")]
    {
        counter.pre_increment();
    }
}
pub static FOLD_NONZERO_TESTS: PassFunction = PassFunction {
    run: fold_nonzero_tests,
};
pub static THREAD_JUMPS: PassFunction = PassFunction { run: thread_jumps };
pub static SPLIT_OR_BRANCHES: PassFunction = PassFunction {
    run: split_or_branches,
};
pub static SPECIALIZE_PHI_COMPARES: PassFunction = PassFunction {
    run: specialize_phi_compares,
};
pub static SPLIT_BRANCH_COMPARES: PassFunction = PassFunction {
    run: split_branch_compares,
};
pub fn fold_nonzero_tests(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    crate::compat::cpp_try!(context.ensure_cfg());
    // The pass object lives to the end of the scope, as in the source; the
    // context is reached through it meanwhile.
    let mut threading = JumpThreading::new(context);
    if !crate::compat::cpp_try!(threading.nonzero_phis()) {
        return Ok(false);
    }
    threading.c.invalidate_cfg();
    Ok(true)
}
pub fn thread_jumps(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // Threading's scratch remains alive through cleanup and slot promotion;
    // the context is reached through it meanwhile.
    let mut threading = JumpThreading::new(context);
    let changed = crate::compat::cpp_try!(threading.run());
    if changed {
        if threading.moved() {
            threading.c.invalidate_cfg();
        }
        crate::compat::cpp_try!(cleanup_cfg(threading.c));
        if threading.demoted() != 0 {
            crate::compat::cpp_try!(promote_slots(threading.c));
        }
    }
    Ok(changed)
}
pub fn split_or_branches(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // Defining records are copied before edits and appends; visitors only
    // edit the active successor.
    crate::compat::cpp_try!(context.entry_uses(Some(&SPLIT_OR_BRANCHES), true));
    let def_of = |body: &FunctionBody, v: Value| -> Option<Instruction> {
        if v.is(ValueKind::Temp)
            && v.index >= body.parameter_count
            && body.temps[v.index as usize].def != kNoId
        {
            Some(body.instructions[body.temps[v.index as usize].def as usize])
        } else {
            None
        }
    };
    let uses = &context.uses;
    let single = |v: Value| {
        v.is(ValueKind::Temp) && (v.index as usize) < uses.len() && uses[v.index as usize] == 1
    };
    let xor_of_load = |body: &FunctionBody, v: Value, loaded: &mut Value, constant: &mut Value| {
        let Some(x) = def_of(body, v) else {
            return false;
        };
        if !single(v) || x.op != Opcode::Binary || BinaryOp(x.sub) != BinaryOp::Xor {
            return false;
        }
        for k in 0..2 {
            if let Some(load) = def_of(body, x.ops[k])
                && load.op == Opcode::Load
                && load.flags & IF_VOLATILE.0 == 0
                && x.ops[1 - k].is(ValueKind::Integer)
            {
                *loaded = x.ops[k];
                *constant = x.ops[1 - k];
                return true;
            }
        }
        false
    };
    let mut changed = false;
    let layout = crate::compat::cpp_try!(sequence::copy(&context.body.layout));
    let mut new_layout = Vec::new();
    for &b in &layout {
        crate::compat::cpp_try!(vector::push(&mut new_layout, b));
        let body = &*context.body;
        let Some(blk) = body.blocks.get(b as usize) else {
            continue;
        };
        let last = blk.last;
        let Some(&term) = body.instructions.get(last as usize) else {
            continue;
        };
        if term.op != Opcode::Branch {
            continue;
        }
        let t = term.ops[1].index;
        let f = term.ops[2].index;
        if t == f || !single(term.ops[0]) {
            continue;
        }
        let Some(cmp) = def_of(body, term.ops[0]) else {
            continue;
        };
        if cmp.op != Opcode::Compare || !cmp.r#type.is_integer() {
            continue;
        }
        let pred = ComparePredicate(cmp.sub);
        if (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
            || !cmp.ops[1].is(ValueKind::Integer)
            || body.literals[cmp.ops[1].index as usize].low != 0
            || body.literals[cmp.ops[1].index as usize].high != 0
        {
            continue;
        }
        if !single(cmp.ops[0]) {
            continue;
        }
        let Some(orr) = def_of(body, cmp.ops[0]) else {
            continue;
        };
        if orr.op != Opcode::Binary || BinaryOp(orr.sub) != BinaryOp::Or {
            continue;
        }
        let (mut l0, mut k0, mut l1, mut k1) =
            (Value::none(), Value::none(), Value::none(), Value::none());
        if !xor_of_load(body, orr.ops[0], &mut l0, &mut k0)
            || !xor_of_load(body, orr.ops[1], &mut l1, &mut k1)
        {
            continue;
        }
        let cmp_id = body.temps[term.ops[0].index as usize].def;
        let or_id = body.temps[cmp.ops[0].index as usize].def;
        let x0_id = body.temps[orr.ops[0].index as usize].def;
        let x1_id = body.temps[orr.ops[1].index as usize].def;
        let l1_id = body.temps[l1.index as usize].def;
        let mut here = [false; 5];
        let (mut past_load, mut writes) = (false, false);
        let program = context.program();
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            here[0] = here[0] || i == cmp_id;
            here[1] = here[1] || i == or_id;
            here[2] = here[2] || i == x0_id;
            here[3] = here[3] || i == x1_id;
            here[4] = here[4] || i == l1_id;
            if past_load && i != last && may_write_memory(program, &body.instructions[i as usize]) {
                writes = true;
            }
            past_load = past_load || i == l1_id;
            i = body.instructions[i as usize].next;
        }
        if !here[0] || !here[1] || !here[2] || !here[3] {
            continue;
        }
        let move_load = here[4] && single(l1) && !writes;
        let t0 = body.instructions[x0_id as usize].r#type;
        let t1 = body.instructions[x1_id as usize].r#type;
        let equal_taken = pred == ComparePredicate::Eq;
        let body = &mut *context.body;
        body.instructions[cmp_id as usize].r#type = t0;
        body.instructions[cmp_id as usize].sub = if equal_taken {
            ComparePredicate::Eq.0
        } else {
            ComparePredicate::Ne.0
        };
        body.instructions[cmp_id as usize].ops[0] = l0;
        body.instructions[cmp_id as usize].ops[1] = k0;
        let split = crate::compat::cpp_try!(append_block(body, BlockKind::Split));
        let mismatch = if equal_taken { f } else { t };
        body.instructions[last as usize].ops[1] = Value::block(if equal_taken { split } else { t });
        body.instructions[last as usize].ops[2] = Value::block(if equal_taken { f } else { split });
        for gone in [or_id, x0_id, x1_id] {
            let prev = previous_in_block(body, b, gone);
            unlink_after(body, b, prev, gone);
        }
        let mut after = kNoId;
        if move_load {
            let prev = previous_in_block(body, b, l1_id);
            unlink_after(body, b, prev, l1_id);
            insert_after(body, split, kNoId, l1_id);
            after = l1_id;
        }
        let mut second = make_instruction(Opcode::Compare, t1);
        second.sub = if equal_taken {
            ComparePredicate::Eq.0
        } else {
            ComparePredicate::Ne.0
        };
        second.ops[0] = l1;
        second.ops[1] = k1;
        second.location = term.location;
        let at = crate::compat::cpp_try!(append_instruction(&mut *body, second));
        let tcond = body.temps[term.ops[0].index as usize].r#type;
        let result = crate::compat::cpp_try!(append_temp(body, tcond, at));
        body.instructions[at as usize].result = result;
        insert_after(body, split, after, at);
        let mut branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        branch.ops[0] = Value::temp(body.instructions[at as usize].result);
        branch.ops[1] = Value::block(t);
        branch.ops[2] = Value::block(f);
        branch.location = term.location;
        let id = crate::compat::cpp_try!(append_instruction(&mut *body, branch));
        insert_after(body, split, at, id);
        rename_phi_incoming(body, if mismatch == f { t } else { f }, b, split);
        i = body.blocks[mismatch as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let v = phi_incoming(body, &body.instructions[i as usize], b);
            let phi = body.instructions[i as usize];
            let mut pairs = crate::compat::cpp_try!(sequence::copy(
                &body.operands
                    [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
            ));
            crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(split)));
            crate::compat::cpp_try!(vector::push(&mut pairs, v));
            let first = {
                let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                crate::compat::cpp_try!(hoisted)
            };
            body.instructions[i as usize].extra_first = first;
            body.instructions[i as usize].extra_count = pairs.len() as u32;
            i = body.instructions[i as usize].next;
        }
        crate::compat::cpp_try!(vector::push(&mut new_layout, split));
        changed = true;
    }
    if changed {
        mem::swap(&mut context.body.layout, &mut new_layout);
        context.invalidate_cfg();
    }
    Ok(changed)
}
pub fn specialize_phi_compares(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // Context demands finish before the cfg is read. Instruction copies
    // retain no vector borrows, and every successor edit is confined to its
    // slot.
    crate::compat::cpp_try!(context.entry_uses(Some(&SPECIALIZE_PHI_COMPARES), true));
    crate::compat::cpp_try!(context.ensure_cfg());
    let has_phi = |body: &FunctionBody, b: BlockId| {
        let first = body.blocks[b as usize].first;
        first != kNoId && body.instructions[first as usize].op == Opcode::Phi
    };
    let mut changed = false;
    let layout = crate::compat::cpp_try!(sequence::copy(&context.body.layout));
    let mut extra = Vec::new();
    let cfg = &context.cfg;
    let uses = &context.uses;
    let body = &mut *context.body;
    let layout0 = layout.first().copied().unwrap_or(kNoId);
    for &j in &layout {
        let Some(blk) = body.blocks.get(j as usize) else {
            continue;
        };
        let phi_id = blk.first;
        if phi_id == kNoId
            || cfg.pred_count(j) < 2
            || cfg.pred_count(j) > kPhiComparePreds
            || j == layout0
        {
            continue;
        }
        let Some(&phi) = body.instructions.get(phi_id as usize) else {
            continue;
        };
        let cmp_id = phi.next;
        if phi.op != Opcode::Phi
            || cmp_id == kNoId
            || !phi.r#type.is_integer()
            || phi.result as usize >= uses.len()
            || uses[phi.result as usize] != 1
        {
            continue;
        }
        let cmp = body.instructions[cmp_id as usize];
        let br_id = cmp.next;
        if cmp.op != Opcode::Compare
            || br_id == kNoId
            || cmp.result as usize >= uses.len()
            || uses[cmp.result as usize] != 1
        {
            continue;
        }
        let br = body.instructions[br_id as usize];
        if br.op != Opcode::Branch || br.next != kNoId || br.ops[0] != Value::temp(cmp.result) {
            continue;
        }
        let side = if cmp.ops[0] == Value::temp(phi.result) {
            0
        } else if cmp.ops[1] == Value::temp(phi.result) {
            1
        } else {
            2
        };
        if side == 2 || cmp.ops[1 - side] == Value::temp(phi.result) {
            continue;
        }
        let t = br.ops[1].index;
        let f = br.ops[2].index;
        if t == f || has_phi(body, t) || has_phi(body, f) || cfg.flags[j as usize] & BF_HANDLER != 0
        {
            continue;
        }
        let mut preds = Vec::new();
        for &p in cfg.pred.row_slice(j) {
            if !preds.contains(&p) {
                crate::compat::cpp_try!(vector::push(&mut preds, p));
            }
        }
        let mut ok = true;
        for &p in &preds {
            ok = ok
                && cfg.flags[p as usize] & BF_HANDLER == 0
                && body.blocks[p as usize].last != kNoId
                && (body.instructions[body.blocks[p as usize].last as usize].op == Opcode::Branch
                    || body.instructions[body.blocks[p as usize].last as usize].op == Opcode::Jump);
        }
        if !ok {
            continue;
        }
        let phi_copy = phi;
        let cmp_copy = cmp;
        let br_copy = br;
        for &p in &preds {
            let incoming = phi_incoming(body, &phi_copy, p);
            let e = crate::compat::cpp_try!(append_block(body, BlockKind::Thread));
            let mut copy = cmp_copy;
            copy.next = kNoId;
            copy.ops[side] = incoming;
            let c_id = crate::compat::cpp_try!(append_instruction(&mut *body, copy));
            let t = body.temps[cmp_copy.result as usize].r#type;
            let result = crate::compat::cpp_try!(append_temp(body, t, c_id));
            body.instructions[c_id as usize].result = result;
            insert_after(body, e, kNoId, c_id);
            let mut b2 = br_copy;
            b2.next = kNoId;
            b2.ops[0] = Value::temp(body.instructions[c_id as usize].result);
            let id = crate::compat::cpp_try!(append_instruction(&mut *body, b2));
            insert_after(body, e, c_id, id);
            let last = body.blocks[p as usize].last;
            redirect_successors(body, last, j, e);
            crate::compat::cpp_try!(vector::push(&mut extra, e));
        }
        changed = true;
    }
    if changed {
        crate::compat::cpp_try!(sequence::insert(&mut body.layout, &extra));
        context.invalidate_cfg();
        crate::compat::cpp_try!(cleanup_cfg(context));
    }
    Ok(changed)
}
pub fn split_branch_compares(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    crate::compat::cpp_try!(context.entry_uses(Some(&SPLIT_BRANCH_COMPARES), true));
    crate::compat::cpp_try!(context.entry_block_of(Some(&SPLIT_BRANCH_COMPARES), true));
    let mut branch_uses = Vec::new();
    crate::compat::cpp_try!(vector::assign(
        &mut branch_uses,
        context.body.temps.len(),
        0u32,
    ));
    let mut select_uses = Vec::new();
    crate::compat::cpp_try!(vector::assign(
        &mut select_uses,
        context.body.temps.len(),
        0u32,
    ));
    let body = &mut context.body.0;
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| {
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let mut bu = tmps.slice_mut(&mut branch_uses);
            let mut su = tmps.slice_mut(&mut select_uses);
            for &b_raw in &body.layout {
                let Some(b) = blks.get(b_raw) else {
                    continue;
                };
                if let Some(last) = insts.next_link(blocks[b].last) {
                    let term = &instructions[last];
                    if term.op == Opcode::Branch
                        && term.ops[0].is(ValueKind::Temp)
                        && let Some(t) = tmps.get(term.ops[0].index)
                    {
                        bu[t] = bu[t].wrapping_add(1);
                    }
                }
                let mut i = blocks[b].first;
                while let Some(idx) = insts.next_link(i) {
                    let inst = &instructions[idx];
                    if inst.op == Opcode::Select
                        && inst.ops[0].is(ValueKind::Temp)
                        && let Some(t) = tmps.get(inst.ops[0].index)
                    {
                        su[t] = su[t].wrapping_add(1);
                    }
                    i = inst.next;
                }
            }
        },
    );
    let mut changed = false;
    let layout_len = body.layout.len();
    let mut l = 0usize;
    while l < layout_len {
        let hit = IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            branch_uses.len(),
            |blks, insts, orig_tmps| {
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let temps = orig_tmps.slice(&body.temps);
                let uses = orig_tmps.slice(&context.uses);
                let bu = orig_tmps.slice(&branch_uses);
                let su = orig_tmps.slice(&select_uses);
                let block_of = &context.block_of;
                for (offset, &b_raw) in body.layout[l..layout_len].iter().enumerate() {
                    let Some(b) = blks.get(b_raw) else {
                        continue;
                    };
                    let Some(last) = insts.next_link(blocks[b].last) else {
                        continue;
                    };
                    let term = &instructions[last];
                    if term.op != Opcode::Branch || !term.ops[0].is(ValueKind::Temp) {
                        continue;
                    }
                    let Some(cond) = orig_tmps.get(term.ops[0].index) else {
                        continue;
                    };
                    let Some(def) = insts.next_link(temps[cond].def) else {
                        continue;
                    };
                    if uses[cond] < 1
                        || bu[cond].wrapping_add(su[cond]) != uses[cond]
                        || block_of.get(def.usize()).copied().unwrap_or(b_raw) == b_raw
                    {
                        continue;
                    }
                    let cmp = instructions[def];
                    if cmp.op != Opcode::Compare
                        || cmp.r#type.kind() == TypeKind::I128
                        || cmp.r#type.kind() == TypeKind::F80
                    {
                        continue;
                    }
                    return Some((offset + 1, b_raw, last.raw(), cmp, temps[cond].r#type));
                }
                None
            },
        );
        let Some((step, b, last, mut copy, t)) = hit else {
            break;
        };
        l += step;
        copy.next = kNoId;
        let at = crate::compat::cpp_try!(append_instruction(&mut *body, copy));
        let result = crate::compat::cpp_try!(append_temp(body, t, at));
        body.instructions[at as usize].result = result;
        let prev = previous_in_block(body, b, last);
        insert_after(body, b, prev, at);
        body.instructions[last as usize].ops[0] = Value::temp(result);
        changed = true;
    }
    let mut l = 0usize;
    let mut resume_prev = kNoId;
    let mut resume_i = kNoId;
    let mut resuming = false;
    while l < layout_len {
        let hit = IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            branch_uses.len(),
            |blks, insts, orig_tmps| {
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let temps = orig_tmps.slice(&body.temps);
                let uses = orig_tmps.slice(&context.uses);
                let bu = orig_tmps.slice(&branch_uses);
                let su = orig_tmps.slice(&select_uses);
                for (offset, &b_raw) in body.layout[l..layout_len].iter().enumerate() {
                    let Some(b) = blks.get(b_raw) else {
                        continue;
                    };
                    let (mut prev, mut i) = if offset == 0 && resuming {
                        (resume_prev, resume_i)
                    } else {
                        (kNoId, blocks[b].first)
                    };
                    while let Some(idx) = insts.next_link(i) {
                        let inst = &instructions[idx];
                        let next = inst.next;
                        if inst.op == Opcode::Select
                            && inst.ops[0].is(ValueKind::Temp)
                            && let Some(cond) = orig_tmps.get(inst.ops[0].index)
                            && let Some(def) = insts.next_link(temps[cond].def)
                            && def.raw() != prev
                            && uses[cond] >= 1
                            && bu[cond].wrapping_add(su[cond]) == uses[cond]
                        {
                            let cmp = instructions[def];
                            if cmp.op == Opcode::Compare
                                && cmp.r#type.kind() != TypeKind::I128
                                && cmp.r#type.kind() != TypeKind::F80
                                && !(cmp.r#type.is_float()
                                    && (ComparePredicate(cmp.sub) == ComparePredicate::Eq
                                        || ComparePredicate(cmp.sub) == ComparePredicate::Ne))
                            {
                                return Some((
                                    offset,
                                    b_raw,
                                    prev,
                                    idx.raw(),
                                    next,
                                    cmp,
                                    temps[cond].r#type,
                                ));
                            }
                        }
                        prev = idx.raw();
                        i = next;
                    }
                }
                None
            },
        );
        let Some((offset, b, prev, i, next, mut copy, t)) = hit else {
            break;
        };
        l += offset;
        copy.next = kNoId;
        let at = crate::compat::cpp_try!(append_instruction(&mut *body, copy));
        let result = crate::compat::cpp_try!(append_temp(body, t, at));
        body.instructions[at as usize].result = result;
        insert_after(body, b, prev, at);
        body.instructions[i as usize].ops[0] = Value::temp(result);
        changed = true;
        resume_prev = i;
        resume_i = next;
        resuming = true;
    }
    if changed {
        crate::compat::cpp_try!(count_uses(body, &mut context.uses));
        IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            branch_uses.len(),
            |blks, insts, orig_tmps| {
                let mut blocks = blks.slice_mut(&mut body.blocks);
                let mut instructions = insts.slice_mut(&mut body.instructions);
                let uses = orig_tmps.slice(&context.uses);
                let bu = orig_tmps.slice(&branch_uses);
                let su = orig_tmps.slice(&select_uses);
                for &b_raw in &body.layout {
                    let Some(b) = blks.get(b_raw) else {
                        continue;
                    };
                    let mut prev = OptIdx::NONE;
                    let mut i = blocks[b].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = instructions[idx];
                        let next = inst.next;
                        if inst.op == Opcode::Compare
                            && let Some(res) = orig_tmps.get(inst.result)
                            && uses[res] == 0
                            && bu[res].wrapping_add(su[res]) != 0
                        {
                            unlink_after_dense(&mut blocks, &mut instructions, b, prev, idx);
                        } else {
                            prev = idx.opt();
                        }
                        i = next;
                    }
                }
            },
        );
        crate::compat::cpp_try!(map_instruction_blocks(body, &mut context.block_of));
        context.invalidate_uses();
        context.invalidate_block_of();
    }
    split_masked_branch_compares(context, changed)
}

fn split_masked_branch_compares(
    context: &mut FunctionContext,
    mut changed: bool,
) -> Result<bool, BadAlloc> {
    let body = &mut context.body.0;
    let layout_len = body.layout.len();
    let mut l = 0usize;
    while l < layout_len {
        let hit = IndexSpace::with3(
            body.blocks.len(),
            context.block_of.len(),
            context.uses.len(),
            |blks, orig_insts, orig_tmps| {
                let blocks = blks.slice(&body.blocks);
                let instructions = orig_insts.slice(&body.instructions);
                let temps = orig_tmps.slice(&body.temps);
                let uses = orig_tmps.slice(&context.uses);
                let block_of = orig_insts.slice(&context.block_of);
                let literals = body.literals.as_slice();
                for (offset, &b_raw) in body.layout[l..layout_len].iter().enumerate() {
                    let Some(b) = blks.get(b_raw) else {
                        continue;
                    };
                    let Some(last) = orig_insts.next_link(blocks[b].last) else {
                        continue;
                    };
                    let term = &instructions[last];
                    if term.op != Opcode::Branch || !term.ops[0].is(ValueKind::Temp) {
                        continue;
                    }
                    let Some(mut x) = orig_tmps.get(term.ops[0].index) else {
                        continue;
                    };
                    if let Some(def) = orig_insts.next_link(temps[x].def)
                        && instructions[def].op == Opcode::Compare
                    {
                        let cmp = &instructions[def];
                        let pred = ComparePredicate(cmp.sub);
                        let mut zero = EMPTY;
                        if uses[x] != 1
                            || block_of[def] != b_raw
                            || (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
                            || !cmp.ops[0].is(ValueKind::Temp)
                            || !literal_constant_in(literals, cmp.ops[1], &mut zero)
                            || zero.kind != ValueKind::Integer
                            || zero.bits.low != 0
                            || zero.bits.high != 0
                        {
                            continue;
                        }
                        let Some(cx) = orig_tmps.get(cmp.ops[0].index) else {
                            continue;
                        };
                        x = cx;
                    }
                    let Some(and_id) = orig_insts.next_link(temps[x].def) else {
                        continue;
                    };
                    let and_inst = &instructions[and_id];
                    if uses[x] != 1
                        || block_of[and_id] != b_raw
                        || and_inst.op != Opcode::Binary
                        || BinaryOp(and_inst.sub) != BinaryOp::And
                    {
                        continue;
                    }
                    for k in 0..2 {
                        let m = and_inst.ops[k];
                        let Some(mt) = (if m.is(ValueKind::Temp) {
                            orig_tmps.get(m.index)
                        } else {
                            None
                        }) else {
                            continue;
                        };
                        let Some(shl) = orig_insts.next_link(temps[mt].def) else {
                            continue;
                        };
                        let shl_inst = &instructions[shl];
                        if shl_inst.op != Opcode::Binary
                            || BinaryOp(shl_inst.sub) != BinaryOp::Shl
                            || shl_inst.r#type != and_inst.r#type
                        {
                            continue;
                        }
                        let mut one = EMPTY;
                        if !literal_constant_in(literals, shl_inst.ops[0], &mut one)
                            || one.kind != ValueKind::Integer
                            || one.bits.low != 1
                            || one.bits.high != 0
                        {
                            continue;
                        }
                        if uses[mt] == 1 && block_of[shl] == b_raw {
                            break;
                        }
                        return Some((
                            offset + 1,
                            b_raw,
                            and_id.raw(),
                            k,
                            *shl_inst,
                            temps[mt].r#type,
                        ));
                    }
                }
                None
            },
        );
        let Some((step, b, and_id, k, mut copy, t)) = hit else {
            break;
        };
        l += step;
        copy.next = kNoId;
        let at = crate::compat::cpp_try!(append_instruction(&mut *body, copy));
        let mask = crate::compat::cpp_try!(append_temp(body, t, at));
        body.instructions[at as usize].result = mask;
        let prev = previous_in_block(body, b, and_id);
        insert_after(body, b, prev, at);
        body.instructions[and_id as usize].ops[k] = Value::temp(mask);
        changed = true;
    }
    Ok(changed)
}

#[path = "jump_threading/branch_facts.rs"]
mod branch_facts;
use branch_facts::{add_nonzero_phi, entered_nonzero_dense, input_holds_nonzero, tested_dense};
#[path = "jump_threading/merge_edges.rs"]
mod merge_edges;
