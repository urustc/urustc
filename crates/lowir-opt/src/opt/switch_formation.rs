use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_model_h::BlockKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::ContextBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::{integer_of, literal_constant};
use super::switch_plan_h::{kNativeSearchGaps, kNativeSearchRuns, kNativeSwitchClusters};
use crate::compat::{BadAlloc, sequence, sort, stable_sort, vector};
use std::mem;

type Ranges = Vec<(i64, i64)>;

fn clip(s: &Ranges, lo: i64, hi: i64) -> Result<Ranges, BadAlloc> {
    let mut out = Vec::new();
    for r in s {
        let a = if r.0 > lo { r.0 } else { lo };
        let b = if r.1 < hi { r.1 } else { hi };
        if a <= b {
            crate::compat::cpp_try!(vector::push(&mut out, (a, b)));
        }
    }
    Ok(out)
}
fn normalize(s: &mut Ranges) {
    if s.len() < 2 {
        return;
    }
    sort::sort(s, |a, b| a < b);
    let mut last = 0;
    for k in 1..s.len() {
        if s[last].1 == i64::MAX || s[k].0 <= s[last].1 + 1 {
            s[last].1 = if s[k].1 > s[last].1 {
                s[k].1
            } else {
                s[last].1
            };
        } else {
            last += 1;
            s[last] = s[k];
        }
    }
    s.truncate(last + 1);
}
fn unite(a: &Ranges, b: &Ranges) -> Result<Ranges, BadAlloc> {
    let mut all = sequence::copy(a)?;
    sequence::insert(&mut all, b)?;
    normalize(&mut all);
    Ok(all)
}
fn holds(s: &Ranges, v: i64) -> bool {
    let after = s.partition_point(|r| *r <= (v, i64::MAX));
    after != 0 && s[after - 1].1 >= v
}
fn subtract(all: &Ranges, part: &Ranges, tmin: i64, tmax: i64) -> Result<Ranges, BadAlloc> {
    let mut out: Ranges = Vec::new();
    let mut at = 0;
    let mut keep = |from: i64, to: i64| -> Result<(), BadAlloc> {
        while at < all.len() && all[at].1 < from {
            at += 1;
        }
        let mut k = at;
        while k < all.len() && all[k].0 <= to {
            let a = if all[k].0 > from { all[k].0 } else { from };
            let b = if all[k].1 < to { all[k].1 } else { to };
            if a <= b {
                if !out.is_empty()
                    && (out.last().unwrap().1 == i64::MAX || a <= out.last().unwrap().1 + 1)
                {
                    let last = out.last_mut().unwrap();
                    last.1 = if b > last.1 { b } else { last.1 };
                } else {
                    vector::push(&mut out, (a, b))?;
                }
            }
            k += 1;
        }
        Ok(())
    };
    let mut from = tmin;
    let mut open = true;
    for p in part {
        if p.0 > from {
            keep(from, p.0 - 1)?;
        }
        open = p.1 != tmax;
        if !open {
            break;
        }
        from = p.1 + 1;
    }
    if open {
        keep(from, tmax)?;
    }
    Ok(out)
}
fn count(s: &Ranges) -> u64 {
    let mut n = 0u64;
    for r in s {
        let width = (r.1 as u64).wrapping_sub(r.0 as u64);
        n = n.wrapping_add(if width >= 1 << 62 { 1 << 62 } else { width + 1 });
        if n >= 1 << 62 {
            return 1 << 62;
        }
    }
    n
}
fn bounds_of(kind: TypeKind, lo: &mut i64, hi: &mut i64) -> bool {
    match kind {
        TypeKind::I8 => {
            *lo = i8::MIN as i64;
            *hi = i8::MAX as i64;
            true
        }
        TypeKind::U8 => {
            *lo = 0;
            *hi = u8::MAX as i64;
            true
        }
        TypeKind::I16 => {
            *lo = i16::MIN as i64;
            *hi = i16::MAX as i64;
            true
        }
        TypeKind::U16 => {
            *lo = 0;
            *hi = u16::MAX as i64;
            true
        }
        TypeKind::I32 => {
            *lo = i32::MIN as i64;
            *hi = i32::MAX as i64;
            true
        }
        TypeKind::U32 => {
            *lo = 0;
            *hi = u32::MAX as i64;
            true
        }
        TypeKind::I64 => {
            *lo = i64::MIN;
            *hi = i64::MAX;
            true
        }
        _ => false,
    }
}

fn test_integer_type(r#type: Type) -> Type {
    if r#type.is_pointer() {
        Type::scalar(if r#type.pointer_bytes() == 4 {
            TypeKind::I32
        } else {
            TypeKind::I64
        })
    } else {
        r#type
    }
}
fn intersect(a: &Ranges, b: &Ranges) -> Result<Ranges, BadAlloc> {
    let mut out = Vec::new();
    for r in b {
        out = unite(&out, &clip(a, r.0, r.1)?)?;
    }
    Ok(out)
}
fn true_side(pred: ComparePredicate, k: i64, lo: i64, hi: i64) -> Result<Ranges, BadAlloc> {
    let all = sequence::copy(&[(lo, hi)])?;
    match pred {
        ComparePredicate::Eq => clip(&all, k, k),
        ComparePredicate::Ne => subtract(&all, &clip(&all, k, k)?, lo, hi),
        ComparePredicate::Lt | ComparePredicate::Ult => {
            if k == lo {
                Ok(Vec::new())
            } else {
                clip(&all, lo, k - 1)
            }
        }
        ComparePredicate::Le | ComparePredicate::Ule => clip(&all, lo, k),
        ComparePredicate::Gt | ComparePredicate::Ugt => {
            if k == hi {
                Ok(Vec::new())
            } else {
                clip(&all, k + 1, hi)
            }
        }
        _ => clip(&all, k, hi),
    }
}
/// The `i64` values whose distance from `first`, as an unsigned number,
/// compares with `k` by the unsigned order `pred`.
fn unsigned_side(pred: ComparePredicate, k: u64, first: i64) -> Result<Ranges, BadAlloc> {
    let with_k = pred == ComparePredicate::Ule || pred == ComparePredicate::Ugt;
    let below = pred == ComparePredicate::Ult || pred == ComparePredicate::Ule;
    let last = if with_k { Some(k) } else { k.checked_sub(1) };
    let low = match last {
        None => Vec::new(),
        Some(u64::MAX) => sequence::copy(&[(i64::MIN, i64::MAX)])?,
        Some(last) => {
            let past = first.wrapping_add(last as i64);
            if first <= past {
                sequence::copy(&[(first, past)])?
            } else {
                sequence::copy(&[(i64::MIN, past), (first, i64::MAX)])?
            }
        }
    };
    if below {
        return Ok(low);
    }
    let all = sequence::copy(&[(i64::MIN, i64::MAX)])?;
    subtract(&all, &low, i64::MIN, i64::MAX)
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Piece {
    lo: i64,
    hi: i64,
    delta: i64,
}
const kChainLinks: usize = 4;
const kChainPieces: usize = 16;
fn narrow_bits(r#type: Type) -> u32 {
    match r#type.kind() {
        TypeKind::I8 | TypeKind::U8 => 8,
        TypeKind::I16 | TypeKind::U16 => 16,
        TypeKind::I32 | TypeKind::U32 => 32,
        _ => 0,
    }
}
fn wrap(pieces: &mut Vec<Piece>, bits: u32, sign: bool) -> Result<bool, BadAlloc> {
    let m = 1i64 << bits;
    let low = if sign { -(m / 2) } else { 0 };
    let turns = |v: i64| {
        if v - low >= 0 {
            (v - low) / m
        } else {
            -((low - v + m - 1) / m)
        }
    };
    let mut out = Vec::new();
    for p in pieces.iter() {
        let a = p.lo + p.delta;
        let b = p.hi + p.delta;
        let mut q = turns(a);
        while q <= turns(b) {
            let first = low + q * m;
            let last = first + m - 1;
            let from = if a > first { a } else { first };
            let to = if b < last { b } else { last };
            vector::push(
                &mut out,
                Piece {
                    lo: from - p.delta,
                    hi: to - p.delta,
                    delta: p.delta - q * m,
                },
            )?;
            if out.len() > kChainPieces {
                return Ok(false);
            }
            q += 1;
        }
    }
    mem::swap(pieces, &mut out);
    Ok(true)
}
fn roots_of(pieces: &[Piece], derived: &Ranges) -> Result<Ranges, BadAlloc> {
    let mut out = Vec::new();
    for p in pieces {
        for r in derived {
            let a = if r.0 - p.delta > p.lo {
                r.0 - p.delta
            } else {
                p.lo
            };
            let b = if r.1 - p.delta < p.hi {
                r.1 - p.delta
            } else {
                p.hi
            };
            if a <= b {
                out = unite(&out, &sequence::copy(&[(a, b)])?)?;
            }
        }
    }
    Ok(out)
}
#[repr(C)]
struct Test {
    x: TempId,
    r#type: Type,
    pointer: bool,
    term: InstId,
    is_switch: bool,
    yes: Ranges,
    cases: Vec<(i64, BlockId)>,
    decides: Vec<u8>,
    hoist: Vec<InstId>,
    on_true: BlockId,
    on_false: BlockId,
    cost: u32,
}
// Rust initializes the source's unread default scalar fields to inert values.
const EMPTY_TEST: Test = Test {
    x: 0,
    r#type: Type(0),
    pointer: false,
    term: 0,
    is_switch: false,
    yes: Vec::new(),
    cases: Vec::new(),
    decides: Vec::new(),
    hoist: Vec::new(),
    on_true: 0,
    on_false: 0,
    cost: 0,
};
impl Drop for Test {
    fn drop(&mut self) {
        drop(mem::take(&mut self.hoist));
        drop(mem::take(&mut self.decides));
        drop(mem::take(&mut self.cases));
        drop(mem::take(&mut self.yes));
    }
}
const kMaxCases: u64 = 256;
/// The most blocks of tests one switch can replace: as many as it can have
/// cases, for a match tests one variant in each block.
const kRegionBlocks: usize = kMaxCases as usize;
/// A region of up to this many blocks that makes no switch is tried again
/// without its last block, a larger one without its last half.
const kShortRegion: usize = 24;
const kTableRuns: u64 = kNativeSwitchClusters as u64;
const kPassing: usize = 4;

#[repr(C)]
struct Exit {
    to: BlockId,
    first: u32,
    values: Ranges,
}

/// One way out of a test, with the range of `Flow::values` that takes it.
#[derive(Clone, Copy)]
struct Way {
    to: BlockId,
    first: u32,
    end: u32,
}

/// Which values reach the tests of a region and which leave each of them where.
/// All predecessors of a block come before it in the region, so this holds as
/// well for the smaller regions that are tried when a region makes no switch.
#[derive(Default)]
struct Flow {
    /// The values that enter each test.
    entry: Vec<Ranges>,
    /// The ways out of each test, or `None` while no region has asked.
    rows: Vec<Option<(u32, u32)>>,
    ways: Vec<Way>,
    values: Ranges,
}

struct SwitchFormer<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    consumed: Vec<u8>,
    /// The predecessors of the blocks that a switch made in this run leads to,
    /// in the order in which a new graph would have them. The rest is read from
    /// the graph as it was before the run: a switch changes nothing else about
    /// blocks that are not consumed, and the order of the blocks behind a test
    /// that only it leads to stays the same.
    entered: Vec<Vec<BlockId>>,
    /// One more than a block's place in `entered`, or 0.
    entered_at: Vec<u32>,
    flow: Flow,
    /// The exits of the region being tried, and emptied lists for the values
    /// of the next ones.
    exits: Vec<Exit>,
    spare: Vec<Ranges>,
    exit_at: Vec<u32>,
    /// One more than a block's place in the region, or 0 outside it.
    region_at: Vec<u32>,
    /// Blocks of a region above `kShortRegion` that made no switch.
    short: Vec<u8>,
    passing: Vec<u8>,
    asked: Vec<BlockId>,
    exit_values: Vec<Value>,
    path: Vec<BlockId>,
}

/// The place of `block` in the region, whose last blocks can be left out.
fn place_in(region_at: &[u32], region: &[BlockId], block: BlockId) -> Option<usize> {
    let at = (region_at[block as usize] as usize).checked_sub(1)?;
    (at < region.len()).then_some(at)
}

/// The predecessors of a block after the switches made so far.
fn preds_of<'r>(
    cfg: &'r Cfg,
    entered: &'r [Vec<BlockId>],
    entered_at: &[u32],
    block: BlockId,
) -> &'r [BlockId] {
    match (entered_at[block as usize] as usize).checked_sub(1) {
        Some(at) => &entered[at],
        None => cfg.pred.row_slice(block),
    }
}

fn searched(exits: &[Exit], def: usize) -> Result<bool, BadAlloc> {
    let mut all = Ranges::new();
    for (e, exit_entry) in exits.iter().enumerate() {
        if e != def {
            sequence::insert(&mut all, &exit_entry.values)?;
        }
    }
    if all.len() < kNativeSearchRuns as usize {
        return Ok(false);
    }
    sort::sort(&mut all, |a, b| a < b);
    let mut gaps = 0u32;
    for k in 1..all.len() {
        gaps += u32::from(all[k].0 - 1 > all[k - 1].1);
    }
    Ok(gaps >= kNativeSearchGaps)
}

fn bit_tested(exits: &[Exit], def: usize) -> bool {
    if exits.len() != 2 {
        return false;
    }
    let set = &exits[1 - def].values;
    set.len() >= 4 && (set.last().unwrap().1 as u64).wrapping_sub(set[0].0 as u64) < 64
}

fn same_input(body: &FunctionBody, a: Value, b: Value) -> bool {
    if a == b {
        return true;
    }
    let mut x = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    let mut y = x;
    literal_constant(body, a, &mut x)
        && literal_constant(body, b, &mut y)
        && x.kind == y.kind
        && x.float_kind == y.float_kind
        && x.bits.low == y.bits.low
        && x.bits.high == y.bits.high
}

impl<'ctx> ContextBody<'ctx> for SwitchFormer<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}

impl<'a, 'ctx> SwitchFormer<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            consumed: Vec::new(),
            entered: Vec::new(),
            entered_at: Vec::new(),
            flow: Flow::default(),
            exits: Vec::new(),
            spare: Vec::new(),
            exit_at: Vec::new(),
            region_at: Vec::new(),
            short: Vec::new(),
            passing: Vec::new(),
            asked: Vec::new(),
            exit_values: Vec::new(),
            path: Vec::new(),
        }
    }
    fn root_of(
        &self,
        x: TempId,
        root: &mut TempId,
        pieces: &mut Vec<Piece>,
        links: &mut Vec<InstId>,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        links.clear();
        *root = x;
        while links.len() < kChainLinks && *root >= body.parameter_count {
            let d = body.temps[*root as usize].def;
            if d == kNoId {
                break;
            }
            let inst = body.instructions[d as usize];
            if narrow_bits(inst.r#type) == 0 || !inst.ops[0].is(ValueKind::Temp) {
                break;
            }
            let sum = BinaryOp(inst.sub);
            let ext = ConvertOp(inst.sub);
            let adds = inst.op == Opcode::Binary
                && (sum == BinaryOp::Add || sum == BinaryOp::Sub)
                && inst.ops[1].is(ValueKind::Integer)
                && body.temps[inst.ops[0].index as usize].r#type == inst.r#type;
            let extends = inst.op == Opcode::Convert
                && (ext == ConvertOp::ZExt || ext == ConvertOp::SExt)
                && narrow_bits(convert_source_type(&inst)) != 0
                && narrow_bits(convert_source_type(&inst)) <= narrow_bits(inst.r#type)
                && body.temps[inst.ops[0].index as usize].r#type == convert_source_type(&inst);
            if !adds && !extends {
                break;
            }
            vector::push(links, d)?;
            *root = inst.ops[0].index;
        }
        let (mut lo, mut hi) = (0, 0);
        let r#type = body.temps[*root as usize].r#type;
        if !bounds_of(test_integer_type(r#type).kind(), &mut lo, &mut hi) {
            return Ok(false);
        }
        vector::assign(pieces, 1, Piece { lo, hi, delta: 0 })?;
        for k in (0..links.len()).rev() {
            let inst = body.instructions[links[k] as usize];
            bounds_of(inst.r#type.kind(), &mut lo, &mut hi);
            if inst.op == Opcode::Binary {
                let mut literal = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                let mut bits = Literal { low: 0, high: 0 };
                if !literal_constant(body, inst.ops[1], &mut literal)
                    || !integer_of(inst.r#type, &literal, &mut bits)
                {
                    return Ok(false);
                }
                let k1 = bits.low as i64;
                for p in pieces.iter_mut() {
                    p.delta += if BinaryOp(inst.sub) == BinaryOp::Add {
                        k1
                    } else {
                        -k1
                    };
                }
            } else if !wrap(
                pieces,
                narrow_bits(convert_source_type(&inst)),
                ConvertOp(inst.sub) == ConvertOp::SExt,
            )? {
                return Ok(false);
            }
            if !wrap(pieces, narrow_bits(inst.r#type), lo < 0)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    /// The `i64` that `x` is a distance from a constant of, and that constant:
    /// an enum's tag less its first value, which a range test takes. A value
    /// that is no such difference is its own distance from zero.
    fn distance_of(
        &self,
        x: TempId,
        root: &mut TempId,
        links: &mut Vec<InstId>,
    ) -> Result<i64, BadAlloc> {
        let body = self.body();
        links.clear();
        *root = x;
        let def = body.temps[x as usize].def;
        if x < body.parameter_count || def == kNoId {
            return Ok(0);
        }
        let inst = body.instructions[def as usize];
        let op = BinaryOp(inst.sub);
        let mut literal = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = Literal { low: 0, high: 0 };
        if inst.op != Opcode::Binary
            || !(op == BinaryOp::Add || op == BinaryOp::Sub)
            || inst.r#type.kind() != TypeKind::I64
            || !inst.ops[0].is(ValueKind::Temp)
            || body.temps[inst.ops[0].index as usize].r#type != inst.r#type
            || !literal_constant(body, inst.ops[1], &mut literal)
            || !integer_of(inst.r#type, &literal, &mut bits)
        {
            return Ok(0);
        }
        vector::push(links, def)?;
        *root = inst.ops[0].index;
        let constant = bits.low as i64;
        Ok(if op == BinaryOp::Sub {
            constant
        } else {
            constant.wrapping_neg()
        })
    }
    fn only_links(
        &self,
        block: BlockId,
        head: bool,
        test: InstId,
        links: &[InstId],
        hoist: &mut Vec<InstId>,
    ) -> Result<bool, BadAlloc> {
        hoist.clear();
        if head {
            return Ok(true);
        }
        let body = self.body();
        let last = body.blocks[block as usize].last;
        let mut i = body.blocks[block as usize].first;
        while i != test {
            if i == last || !links.contains(&i) {
                return Ok(false);
            }
            vector::push(hoist, i)?;
            i = body.instructions[i as usize].next;
        }
        Ok(test == last || body.instructions[test as usize].next == last)
    }
    fn test_of(&self, block: BlockId, head: bool, test: &mut Test) -> Result<bool, BadAlloc> {
        let body = self.body();
        let c = &*self.c;
        let last = body.blocks[block as usize].last;
        if last != kNoId && body.instructions[last as usize].op == Opcode::Switch {
            return self.switch_of(block, head, test);
        }
        if last == kNoId || body.instructions[last as usize].op != Opcode::Branch {
            return Ok(false);
        }
        let branch = body.instructions[last as usize];
        if !branch.ops[0].is(ValueKind::Temp) || branch.ops[1].index == branch.ops[2].index {
            return Ok(false);
        }
        let def = body.temps[branch.ops[0].index as usize].def;
        if def == kNoId || c.uses[branch.ops[0].index as usize] != 1 {
            return Ok(false);
        }
        let cmp = body.instructions[def as usize];
        if cmp.op != Opcode::Compare || c.block_of[def as usize] != block {
            return Ok(false);
        }
        let mut pred = ComparePredicate(cmp.sub);
        let mut x = cmp.ops[0];
        let mut k = cmp.ops[1];
        if !x.is(ValueKind::Temp) {
            mem::swap(&mut x, &mut k);
            pred = swapped(pred);
        }
        let mut literal = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !x.is(ValueKind::Temp)
            || !literal_constant(body, k, &mut literal)
            || body.temps[x.index as usize].r#type != cmp.r#type
        {
            return Ok(false);
        }
        let (mut lo, mut hi) = (0, 0);
        let pointer = cmp.r#type.is_pointer();
        let r#type = test_integer_type(cmp.r#type);
        if !bounds_of(r#type.kind(), &mut lo, &mut hi)
            || (pointer && pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
        {
            return Ok(false);
        }
        let sign = lo < 0;
        let ordered_signed = pred == ComparePredicate::Lt
            || pred == ComparePredicate::Le
            || pred == ComparePredicate::Gt
            || pred == ComparePredicate::Ge;
        let ordered_unsigned = pred == ComparePredicate::Ult
            || pred == ComparePredicate::Ule
            || pred == ComparePredicate::Ugt
            || pred == ComparePredicate::Uge;
        let mut bits = Literal { low: 0, high: 0 };
        let mut pieces = Vec::new();
        let mut links = Vec::new();
        if ordered_unsigned && r#type.kind() == TypeKind::I64 {
            if !integer_of(r#type, &literal, &mut bits) {
                return Ok(false);
            }
            let first = self.distance_of(x.index, &mut test.x, &mut links)?;
            test.pointer = false;
            test.r#type = r#type;
            test.term = last;
            test.is_switch = false;
            test.yes = unsigned_side(pred, bits.low, first)?;
            test.cases.clear();
            test.on_true = branch.ops[1].index;
            test.on_false = branch.ops[2].index;
            test.cost = 1;
            return self.only_links(block, head, def, &links, &mut test.hoist);
        }
        if (ordered_signed && !sign) || (ordered_unsigned && sign) {
            return Ok(false);
        }
        if !integer_of(r#type, &literal, &mut bits)
            || !self.root_of(x.index, &mut test.x, &mut pieces, &mut links)?
            || !self.only_links(block, head, def, &links, &mut test.hoist)?
        {
            return Ok(false);
        }
        test.pointer = pointer;
        test.r#type = if links.is_empty() {
            r#type
        } else {
            body.temps[test.x as usize].r#type
        };
        test.term = last;
        test.is_switch = false;
        test.yes = roots_of(&pieces, &true_side(pred, bits.low as i64, lo, hi)?)?;
        test.cases.clear();
        test.on_true = branch.ops[1].index;
        test.on_false = branch.ops[2].index;
        test.cost = 1;
        Ok(true)
    }
    fn switch_of(&self, block: BlockId, head: bool, test: &mut Test) -> Result<bool, BadAlloc> {
        let body = self.body();
        let last = body.blocks[block as usize].last;
        let term = body.instructions[last as usize];
        let (mut lo, mut hi) = (0, 0);
        if !term.ops[0].is(ValueKind::Temp) {
            return Ok(false);
        }
        let r#type = body.temps[term.ops[0].index as usize].r#type;
        let mut pieces = Vec::new();
        let mut links = Vec::new();
        if !bounds_of(r#type.kind(), &mut lo, &mut hi)
            || (!term.r#type.is_void() && term.r#type != r#type)
            || !self.root_of(term.ops[0].index, &mut test.x, &mut pieces, &mut links)?
            || !self.only_links(block, head, last, &links, &mut test.hoist)?
        {
            return Ok(false);
        }
        test.cases.clear();
        let mut cases = Vec::new();
        let mut k = 0u32;
        while k.wrapping_add(1) < term.extra_count {
            let mut literal = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut bits = Literal { low: 0, high: 0 };
            if !literal_constant(
                body,
                body.operands[(term.extra_first + k) as usize],
                &mut literal,
            ) || !integer_of(r#type, &literal, &mut bits)
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::push(
                &mut cases,
                (
                    bits.low as i64,
                    body.operands[(term.extra_first + k + 1) as usize].index,
                ),
            ));
            let roots = roots_of(
                &pieces,
                &sequence::copy(&[(bits.low as i64, bits.low as i64)])?,
            )?;
            if !roots.is_empty() {
                vector::push(
                    &mut test.cases,
                    (
                        roots[0].0,
                        body.operands[(term.extra_first + k + 1) as usize].index,
                    ),
                )?;
            }
            k = k.wrapping_add(2);
        }
        stable_sort::stable_sort(&mut cases, |a, b| a.0 < b.0);
        vector::assign(&mut test.decides, test.cases.len(), 1)?;
        let mut rising = true;
        let mut k = 1;
        while k < test.cases.len() && rising {
            rising = test.cases[k - 1].0 < test.cases[k].0;
            k += 1;
        }
        if !rising {
            let mut by_value = Vec::new();
            vector::assign(&mut by_value, test.cases.len(), 0u32)?;
            for (k, value_entry) in by_value.iter_mut().enumerate() {
                *value_entry = k as u32;
            }
            sort::sort(&mut by_value, |a, b| {
                if test.cases[a as usize].0 != test.cases[b as usize].0 {
                    test.cases[a as usize].0 < test.cases[b as usize].0
                } else {
                    a < b
                }
            });
            for k in 1..by_value.len() {
                if test.cases[by_value[k] as usize].0 == test.cases[by_value[k - 1] as usize].0 {
                    test.decides[by_value[k] as usize] = 0;
                }
            }
        }
        test.r#type = body.temps[test.x as usize].r#type;
        test.pointer = false;
        test.yes.clear();
        test.term = last;
        test.is_switch = true;
        test.on_false = term.ops[1].index;
        test.on_true = test.on_false;
        test.cost = 0;
        for k in 0..cases.len() {
            if k == 0
                || cases[k].1 != cases[k - 1].1
                || cases[k].0 != cases[k - 1].0.wrapping_add(1)
            {
                test.cost = test.cost.wrapping_add(1);
            }
        }
        Ok(true)
    }
    fn preds(&self, block: BlockId) -> &[BlockId] {
        preds_of(&self.c.cfg, &self.entered, &self.entered_at, block)
    }

    /// Works out the ways that leave test `r` of the region being formed. The
    /// tests before it have been asked already.
    fn leave(&mut self, tests: &[Test], r: usize, tmin: i64, tmax: i64) -> Result<(), BadAlloc> {
        let Flow {
            entry,
            rows,
            ways,
            values,
        } = &mut self.flow;
        let mut entering = mem::take(&mut entry[r]);
        normalize(&mut entering);
        let begin = ways.len();
        let mut add = |to: BlockId, taken: &[(i64, i64)]| -> Result<(), BadAlloc> {
            let first = values.len() as u32;
            sequence::insert(values, taken)?;
            let end = values.len() as u32;
            vector::push(ways, Way { to, first, end })?;
            let at = self.region_at[to as usize] as usize;
            if at > r + 1 {
                sequence::insert(&mut entry[at - 1], taken)?;
            }
            Ok(())
        };
        let t = &tests[r];
        if t.is_switch {
            let mut taken = Vec::new();
            for (&(value, to), &decides) in t.cases.iter().zip(&t.decides) {
                if decides != 0 && holds(&entering, value) {
                    vector::push(&mut taken, (value, value))?;
                    add(to, &[(value, value)])?;
                } else {
                    add(to, &[])?;
                }
            }
            normalize(&mut taken);
            add(t.on_false, &subtract(&entering, &taken, tmin, tmax)?)?;
        } else {
            let yes = intersect(&entering, &t.yes)?;
            add(t.on_true, &yes)?;
            add(t.on_false, &subtract(&entering, &yes, tmin, tmax)?)?;
        }
        rows[r] = Some((begin as u32, ways.len() as u32));
        Ok(())
    }
    /// Whether a region can grow from `head`: one of the two sides of its test
    /// ends in a test too and has no other way in. A switch may change alone.
    fn may_form(&self, head: BlockId) -> bool {
        let body = self.body();
        let end = |block: BlockId| {
            body.instructions
                .get(body.blocks[block as usize].last as usize)
        };
        let Some(term) = end(head) else {
            return false;
        };
        if term.op != Opcode::Branch {
            return term.op == Opcode::Switch;
        }
        [term.ops[1].index, term.ops[2].index].iter().any(|&side| {
            end(side).is_some_and(|last| matches!(last.op, Opcode::Branch | Opcode::Switch))
                && self.preds(side).iter().all(|&from| from == head)
        })
    }
    fn form(&mut self, head: BlockId) -> Result<bool, BadAlloc> {
        if !self.may_form(head) {
            return Ok(false);
        }
        let mut region = Vec::new();
        let formed = self.form_from(head, &mut region);
        for &b in &region {
            self.region_at[b as usize] = 0;
        }
        formed
    }
    fn form_from(&mut self, head: BlockId, region: &mut Vec<BlockId>) -> Result<bool, BadAlloc> {
        let mut first = EMPTY_TEST;
        if !crate::compat::cpp_try!(self.test_of(head, true, &mut first)) {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::push(region, head));
        self.region_at[head as usize] = 1;
        let most = if self.short[head as usize] != 0 {
            kShortRegion
        } else {
            kRegionBlocks
        };
        let mut tests = Vec::new();
        vector::push(&mut tests, first)?;
        {
            // The growth loop only reads the body and graph; the borrows end
            // before form_region edits them.
            let body = &*self.c.body;
            let cfg = &self.c.cfg;
            let mut grew = true;
            while grew && region.len() < most {
                grew = false;
                let mut r = 0;
                while r < region.len() && region.len() < most {
                    let mut outs = crate::compat::cpp_try!(sequence::copy(&[tests[r].on_true]));
                    crate::compat::cpp_try!(vector::push(&mut outs, tests[r].on_false));
                    if tests[r].is_switch {
                        let term = body.instructions[tests[r].term as usize];
                        let mut k = 1u32;
                        while k < term.extra_count {
                            crate::compat::cpp_try!(vector::push(
                                &mut outs,
                                body.operands[(term.extra_first + k) as usize].index,
                            ));
                            k = k.wrapping_add(2);
                        }
                    }
                    for s in outs.iter().copied() {
                        let mut t = EMPTY_TEST;
                        if self.region_at[s as usize] != 0
                            || self.consumed[s as usize] != 0
                            || cfg.flags[s as usize] & BF_HANDLER != 0
                            || s == cfg.rpo[0]
                            || !crate::compat::cpp_try!(self.test_of(s, false, &mut t))
                            || t.x != tests[0].x
                        {
                            continue;
                        }
                        let preds = self.preds(s);
                        let all = !preds.is_empty()
                            && preds.iter().all(|&p| self.region_at[p as usize] != 0);
                        if !all || region.len() >= most {
                            continue;
                        }
                        crate::compat::cpp_try!(vector::push(region, s));
                        self.region_at[s as usize] = region.len() as u32;
                        vector::push(&mut tests, t)?;
                        grew = true;
                    }
                    r += 1;
                }
            }
        }
        self.flow.rows.clear();
        self.flow.ways.clear();
        self.flow.values.clear();
        self.flow.entry.clear();
        vector::resize(&mut self.flow.rows, region.len(), None)?;
        self.flow
            .entry
            .try_reserve(region.len())
            .map_err(|_| BadAlloc)?;
        self.flow.entry.resize_with(region.len(), Vec::new);
        let mut order = Vec::new();
        order
            .try_reserve_exact(region.len())
            .map_err(|_| BadAlloc)?;
        order.extend(0..region.len());
        let cfg = &self.c.cfg;
        sort::sort(&mut order, |a, b| {
            cfg.rpo_index[region[a] as usize] < cfg.rpo_index[region[b] as usize]
        });
        let mut tried = region.len();
        while tried >= 2 {
            order.retain(|&r| r < tried);
            if self.form_region(&region[..tried], &tests[..tried], &order)? {
                return Ok(true);
            }
            tried = if tried > kShortRegion {
                for &b in &region[..tried] {
                    self.short[b as usize] = 1;
                }
                (tried / 2).max(kShortRegion)
            } else {
                tried - 1
            };
        }
        Ok(tests[0].is_switch && self.reroot(&tests[0])?)
    }
    fn reroot(&mut self, test: &Test) -> Result<bool, BadAlloc> {
        let c = &mut *self.c;
        let body = &mut *c.body;
        let term = body.instructions[test.term as usize];
        let r#type = body.temps[test.x as usize].r#type;
        if !term.ops[0].is(ValueKind::Temp)
            || term.ops[0].index == test.x
            || !r#type.is_integer()
            || test.cases.len() * 2 != term.extra_count as usize
        {
            return Ok(false);
        }
        for k in 0..test.cases.len() {
            let value = integer_value(body, integer_literal(test.cases[k].0))?;
            body.operands[term.extra_first as usize + 2 * k] = value;
        }
        c.uses[term.ops[0].index as usize] = c.uses[term.ops[0].index as usize].wrapping_sub(1);
        c.uses[test.x as usize] = c.uses[test.x as usize].wrapping_add(1);
        body.instructions[test.term as usize].ops[0] = Value::temp(test.x);
        body.instructions[test.term as usize].r#type = r#type;
        Ok(true)
    }
    fn passes(&mut self, region: &[BlockId], block: BlockId) -> Result<bool, BadAlloc> {
        if self.passing[block as usize] != 0 {
            return Ok(self.passing[block as usize] == 1);
        }
        self.passing[block as usize] = 3;
        vector::push(&mut self.asked, block)?;
        let body = self.body();
        let cfg = &self.c.cfg;
        let b = body.blocks[block as usize];
        let mut ok = b.first != b.last
            && place_in(&self.region_at, region, block).is_none()
            && self.consumed[block as usize] == 0
            && block != cfg.rpo[0]
            && cfg.flags[block as usize] & (BF_HANDLER | BF_EH | BF_ADDRESS) == 0
            && body.instructions[b.last as usize].op == Opcode::Jump
            && body.instructions[b.last as usize].ops[0].index != block;
        let to = if ok {
            body.instructions[b.last as usize].ops[0].index
        } else {
            kNoId
        };
        let mut i = b.first;
        while ok && i != b.last {
            let phi = body.instructions[i as usize];
            let mut read = 0u32;
            let mut j = body.blocks[to as usize].first;
            while phi.op == Opcode::Phi
                && j != kNoId
                && body.instructions[j as usize].op == Opcode::Phi
            {
                let incoming = phi_incoming(body, &body.instructions[j as usize], block);
                read = read.wrapping_add(u32::from(incoming == Value::temp(phi.result)));
                j = body.instructions[j as usize].next;
            }
            ok = phi.op == Opcode::Phi && read == self.c.uses[phi.result as usize];
            i = body.instructions[i as usize].next;
        }
        // The recursion below edits the pass's marks, so each read of the
        // graph borrows it again.
        let mut p = 0;
        while ok && let Some(&pred) = self.preds(block).get(p) {
            ok = place_in(&self.region_at, region, pred).is_some() || self.passes(region, pred)?;
            p += 1;
        }
        self.passing[block as usize] = if ok { 1 } else { 2 };
        Ok(ok)
    }

    fn destination(
        &mut self,
        region: &[BlockId],
        from: BlockId,
        mut to: BlockId,
        exit: &mut Exit,
    ) -> Result<bool, BadAlloc> {
        vector::assign(&mut self.path, 1, from)?;
        while self.passes(region, to)? {
            if self.path.len() > kPassing {
                return Ok(false);
            }
            vector::push(&mut self.path, to)?;
            let body = self.body();
            to = body.instructions[body.blocks[to as usize].last as usize].ops[0].index;
        }
        if place_in(&self.region_at, region, to).is_some() {
            return Ok(false);
        }
        exit.to = to;
        exit.first = self.exit_values.len() as u32;
        let c = &*self.c;
        let body = &*c.body;
        let mut i = body.blocks[to as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let mut v = phi_incoming(
                body,
                &body.instructions[i as usize],
                *self.path.last().unwrap(),
            );
            let mut k = self.path.len() - 1;
            while k > 0 && v.is(ValueKind::Temp) {
                let def = body.temps[v.index as usize].def;
                if def != kNoId
                    && body.instructions[def as usize].op == Opcode::Phi
                    && c.block_of[def as usize] == self.path[k]
                {
                    v = phi_incoming(body, &body.instructions[def as usize], self.path[k - 1]);
                }
                k -= 1;
            }
            vector::push(&mut self.exit_values, v)?;
            i = body.instructions[i as usize].next;
        }
        Ok(true)
    }

    /// The exit that the way from `from` to `to` belongs to, which can be a new
    /// one, or `None` if the region cannot be left there.
    fn exit_to(
        &mut self,
        region: &[BlockId],
        from: BlockId,
        to: BlockId,
        exits: &mut Vec<Exit>,
    ) -> Result<Option<usize>, BadAlloc> {
        let mut exit = Exit {
            to: kNoId,
            first: 0,
            values: Vec::new(),
        };
        if !self.destination(region, from, to, &mut exit)? {
            return Ok(None);
        }
        let to = exit.to as usize;
        let first = exit.first as usize;
        let phis = self.exit_values.len() - first;
        let known = (self.exit_at[to] as usize)
            .checked_sub(1)
            .unwrap_or(exits.len());
        for (e, other) in exits.iter().enumerate().skip(known) {
            let same = other.to == exit.to
                && (0..phis).all(|k| {
                    same_input(
                        self.body(),
                        self.exit_values[other.first as usize + k],
                        self.exit_values[first + k],
                    )
                });
            if same {
                self.exit_values.truncate(first);
                return Ok(Some(e));
            }
        }
        exit.values = self.spare.pop().unwrap_or_default();
        vector::push(exits, exit)?;
        if self.exit_at[to] == 0 {
            self.exit_at[to] = exits.len() as u32;
        }
        Ok(Some(exits.len() - 1))
    }

    fn spread(
        &mut self,
        region: &[BlockId],
        tests: &[Test],
        order: &[usize],
        exits: &mut Vec<Exit>,
        replaced: &mut u32,
    ) -> Result<bool, BadAlloc> {
        let head = region[0];
        let (mut tmin, mut tmax) = (0, 0);
        bounds_of(tests[0].r#type.kind(), &mut tmin, &mut tmax);
        if self.flow.rows[0].is_none() {
            self.flow.entry[0] = sequence::copy(&[(tmin, tmax)])?;
        }
        *replaced = 0;
        for &r in order {
            *replaced = replaced.wrapping_add(tests[r].cost);
            if self.flow.rows[r].is_none() {
                self.leave(tests, r, tmin, tmax)?;
            }
            let (begin, end) = self.flow.rows[r].unwrap_or_default();
            for way in begin..end {
                let Way { to, first, end } = self.flow.ways[way as usize];
                if to == head {
                    return Ok(false);
                }
                if place_in(&self.region_at, region, to).is_some() {
                    let cfg = &self.c.cfg;
                    if cfg.rpo_index[to as usize] <= cfg.rpo_index[region[r] as usize] {
                        return Ok(false);
                    }
                    continue;
                }
                let Some(e) = self.exit_to(region, region[r], to, exits)? else {
                    return Ok(false);
                };
                let values = &self.flow.values[first as usize..end as usize];
                sequence::insert(&mut exits[e].values, values)?;
            }
        }
        for exit in exits {
            normalize(&mut exit.values);
        }
        Ok(true)
    }

    fn retarget(
        &mut self,
        region: &[BlockId],
        exits: &[Exit],
        def: usize,
        target: &mut Vec<BlockId>,
    ) -> Result<(), BadAlloc> {
        let head = region[0];
        // Reads use the original graph while the body is rewritten; the graph,
        // the use counts and the block map are disjoint members of the context.
        let c = &mut *self.c;
        let cfg = &c.cfg;
        let uses = &mut c.uses;
        let body = &mut *c.body;
        {
            let location = body.instructions[body.blocks[head as usize].last as usize].location;
            vector::assign(target, exits.len(), kNoId)?;
            let mut done = Vec::<u8>::new();
            vector::assign(&mut done, exits.len(), 0)?;
            let mut preds = Vec::new();
            let mut pairs = Vec::new();
            let input = |body: &mut FunctionBody, uses: &mut Vec<u32>, v: Value| {
                if v.is(ValueKind::Temp) {
                    uses[v.index as usize] = uses[v.index as usize].wrapping_add(1);
                }
                if !v.is(ValueKind::Integer) && !v.is(ValueKind::Float) {
                    return Ok(v);
                }
                let bits = body.literals[v.index as usize];
                literal_value(body, v.kind, v.float_kind, bits)
            };
            for e in 0..exits.len() {
                if done[e] != 0 {
                    continue;
                }
                let to = exits[e].to;
                let mut direct = exits.len();
                for k in e..exits.len() {
                    if exits[k].to == to {
                        done[k] = 1;
                        if (k == def || !exits[k].values.is_empty())
                            && (direct == exits.len() || k == def)
                        {
                            direct = k;
                        }
                    }
                }
                let mut from_head = false;
                let mut keep = kNoId;
                preds.clear();
                let mut others = Vec::new();
                for &pred in preds_of(cfg, &self.entered, &self.entered_at, to) {
                    if place_in(&self.region_at, region, pred).is_none()
                        && self.passing[pred as usize] != 1
                    {
                        vector::push(&mut others, pred)?;
                        continue;
                    }
                    vector::push(&mut preds, pred)?;
                    from_head = from_head || pred == head;
                    if pred != head && keep == kNoId {
                        keep = pred;
                    }
                }
                keep = if direct == exits.len() {
                    kNoId
                } else if from_head {
                    head
                } else {
                    keep
                };
                for k in e..exits.len() {
                    if exits[k].to != to || (k != def && exits[k].values.is_empty()) {
                        continue;
                    }
                    target[k] = to;
                    if k == direct {
                        vector::push(&mut others, head)?;
                        continue;
                    }
                    target[k] = append_block(body, BlockKind::SwitchCase)?;
                    vector::push(&mut others, target[k])?;
                    let layout = &mut body.layout;
                    let at = layout.iter().position(|b| *b == to).unwrap_or(layout.len());
                    vector::reserve_one(layout)?;
                    layout.insert(at, target[k]);
                    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
                    jump.ops[0] = Value::block(to);
                    jump.location = location;
                    let id = append_instruction(&mut *body, jump)?;
                    insert_after(body, target[k], kNoId, id);
                }
                if others.is_empty() && to != cfg.rpo[0] {
                    // No value goes there, so nothing does any more.
                    self.consumed[to as usize] = 1;
                }
                others.sort_unstable();
                if self.entered_at[to as usize] == 0 {
                    vector::push(&mut self.entered, Vec::new())?;
                    self.entered_at[to as usize] = self.entered.len() as u32;
                }
                self.entered[self.entered_at[to as usize] as usize - 1] = others;
                let mut n = 0;
                let mut i = body.blocks[to as usize].first;
                while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                    pairs.clear();
                    let phi = body.instructions[i as usize];
                    for k in (0..phi.extra_count).step_by(2) {
                        let at = phi.extra_first + k;
                        let mut from = body.operands[at as usize].index;
                        let mut v = body.operands[(at + 1) as usize];
                        if preds.contains(&from) {
                            let w = if from == keep {
                                self.exit_values[exits[direct].first as usize + n]
                            } else {
                                Value::none()
                            };
                            if v.is(ValueKind::Temp) && (from != keep || !same_input(body, v, w)) {
                                uses[v.index as usize] = uses[v.index as usize].wrapping_sub(1);
                            }
                            if from != keep {
                                continue;
                            }
                            if !same_input(body, v, w) {
                                v = input(body, uses, w)?;
                            }
                            from = head;
                        }
                        vector::push(&mut pairs, Value::block(from))?;
                        vector::push(&mut pairs, v)?;
                    }
                    for k in e..exits.len() {
                        if exits[k].to == to && k != direct && target[k] != kNoId {
                            vector::push(&mut pairs, Value::block(target[k]))?;
                            let v =
                                input(body, uses, self.exit_values[exits[k].first as usize + n])?;
                            vector::push(&mut pairs, v)?;
                        }
                    }
                    if pairs.len() <= phi.extra_count as usize {
                        let first = phi.extra_first as usize;
                        body.operands[first..first + pairs.len()].copy_from_slice(&pairs);
                    } else {
                        let first = append_operands(body, &pairs, pairs.len() as u32)?;
                        body.instructions[i as usize].extra_first = first;
                    }
                    body.instructions[i as usize].extra_count = pairs.len() as u32;
                    i = body.instructions[i as usize].next;
                    n += 1;
                }
            }
            vector::resize(&mut self.consumed, body.blocks.len(), 1)?;
            vector::resize(&mut self.exit_at, body.blocks.len(), 0)?;
            vector::resize(&mut self.entered_at, body.blocks.len(), 0)?;
            vector::resize(&mut self.region_at, body.blocks.len(), 0)?;
            vector::resize(&mut self.short, body.blocks.len(), 0)?;
            vector::resize(&mut self.passing, body.blocks.len(), 0)?;
            vector::resize(&mut c.block_of, body.instructions.len(), kNoId)?;
            for e in 0..exits.len() {
                if target[e] != exits[e].to && target[e] != kNoId {
                    c.block_of[body.blocks[target[e] as usize].first as usize] = target[e];
                }
            }
        }
        Ok(())
    }

    /// Tries the first blocks that were grown; `order` names them in the order
    /// in which control reaches them.
    fn form_region(
        &mut self,
        region: &[BlockId],
        tests: &[Test],
        order: &[usize],
    ) -> Result<bool, BadAlloc> {
        for &b in &self.asked {
            self.passing[b as usize] = 0;
        }
        self.asked.clear();
        self.exit_values.clear();
        let mut exits = mem::take(&mut self.exits);
        let mut replaced = 0;
        let whole = self.spread(region, tests, order, &mut exits, &mut replaced)?;
        for exit in &exits {
            self.exit_at[exit.to as usize] = 0;
        }
        let formed = whole && self.form_switch(region, tests, order, &exits, replaced)?;
        while let Some(mut exit) = exits.pop() {
            exit.values.clear();
            vector::push(&mut self.spare, exit.values)?;
        }
        self.exits = exits;
        Ok(formed)
    }

    fn form_switch(
        &mut self,
        region: &[BlockId],
        tests: &[Test],
        order: &[usize],
        exits: &[Exit],
        replaced: u32,
    ) -> Result<bool, BadAlloc> {
        let head = region[0];
        let first = &tests[0];
        let mut def = exits.len();
        for e in 0..exits.len() {
            if def == exits.len()
                || count(&exits[e].values) > count(&exits[def].values)
                || (count(&exits[e].values) == count(&exits[def].values)
                    && exits[e].values.len() > exits[def].values.len())
            {
                def = e;
            }
        }
        if exits.len() < 2 {
            return Ok(false);
        }
        let (mut cases, mut runs) = (0u64, 0u64);
        for (e, exit_entry) in exits.iter().enumerate() {
            if e != def {
                cases = cases.wrapping_add(count(&exit_entry.values));
                runs = runs.wrapping_add(exit_entry.values.len() as u64);
            }
        }
        if cases > kMaxCases
            || runs > replaced as u64
            || (runs == replaced as u64
                && runs < kTableRuns
                && !searched(exits, def)?
                && !bit_tested(exits, def))
        {
            return Ok(false);
        }
        let mut target = Vec::new();
        self.retarget(region, exits, def, &mut target)?;
        // The rest edits the body, its use counts and its block map, which
        // are disjoint members of the context.
        let c = &mut *self.c;
        let uses = &mut c.uses;
        let block_of = &mut c.block_of;
        let body = &mut *c.body;
        let mut pairs = Vec::new();
        for e in 0..exits.len() {
            if e == def {
                continue;
            }
            for r in &exits[e].values {
                let mut v = r.0;
                loop {
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        crate::compat::cpp_try!(integer_value(body, integer_literal(v),)),
                    ));
                    crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(target[e]),));
                    if v == r.1 {
                        break;
                    }
                    v += 1;
                }
            }
        }
        let mut selector = Value::temp(first.x);
        if first.pointer {
            let mut prev = kNoId;
            let mut i = body.blocks[head as usize].first;
            while i != body.blocks[head as usize].last {
                prev = i;
                i = body.instructions[i as usize].next;
            }
            let mut copy = make_instruction(Opcode::Copy, first.r#type);
            copy.ops[0] = selector;
            copy.location = body.instructions[body.blocks[head as usize].last as usize].location;
            let id = append_instruction(&mut *body, copy)?;
            let temp = append_temp(body, first.r#type, id)?;
            body.instructions[id as usize].result = temp;
            insert_after(body, head, prev, id);
            selector = Value::temp(body.instructions[id as usize].result);
            vector::resize(uses, body.temps.len(), 1)?;
            vector::resize(block_of, body.instructions.len(), head)?;
        }
        let read_outside = |body: &FunctionBody, uses: &[u32], block: BlockId, chain: &[InstId]| {
            for &link in chain {
                let v = Value::temp(body.instructions[link as usize].result);
                let mut inside_uses = 0u32;
                let mut i = body.blocks[block as usize].first;
                while i != kNoId {
                    for_each_operand_const(body, &body.instructions[i as usize], |u| {
                        inside_uses = inside_uses.wrapping_add(u32::from(*u == v));
                        Ok::<(), BadAlloc>(())
                    })
                    .unwrap();
                    i = body.instructions[i as usize].next;
                }
                if uses[v.index as usize] != inside_uses {
                    return true;
                }
            }
            false
        };
        for ordered_id in order.iter() {
            let r = *ordered_id;
            if r == 0 || !read_outside(body, uses, region[r], &tests[r].hoist) {
                continue;
            }
            for &link in &tests[r].hoist {
                let prev = previous_in_block(body, region[r], link);
                unlink_after(body, region[r], prev, link);
                let prev = previous_in_block(body, head, body.blocks[head as usize].last);
                insert_after(body, head, prev, link);
                block_of[link as usize] = head;
            }
        }
        let lone = if exits.len() == 2 { 1 - def } else { def };
        if lone != def && !first.pointer && count(&exits[lone].values) == 1 {
            let mut cmp = make_instruction(Opcode::Compare, first.r#type);
            cmp.sub = ComparePredicate::Eq.0;
            cmp.ops[0] = selector;
            cmp.ops[1] = integer_value(body, integer_literal(exits[lone].values[0].0))?;
            cmp.location = body.instructions[body.blocks[head as usize].last as usize].location;
            let id = append_instruction(&mut *body, cmp)?;
            let temp = append_temp(body, Type::scalar(TypeKind::I64), id)?;
            body.instructions[id as usize].result = temp;
            let prev = previous_in_block(body, head, body.blocks[head as usize].last);
            insert_after(body, head, prev, id);
            vector::resize(uses, body.temps.len(), 1)?;
            vector::resize(block_of, body.instructions.len(), head)?;
            let term = body.blocks[head as usize].last;
            let result = body.instructions[id as usize].result;
            let branch = &mut body.instructions[term as usize];
            branch.op = Opcode::Branch;
            branch.sub = 0;
            branch.flags = 0;
            branch.r#type = Type::scalar(TypeKind::Void);
            branch.ops[0] = Value::temp(result);
            branch.ops[1] = Value::block(target[lone]);
            branch.ops[2] = Value::block(target[def]);
            branch.extra_first = 0;
            branch.extra_count = 0;
        } else {
            let term = body.blocks[head as usize].last;
            body.instructions[term as usize].op = Opcode::Switch;
            body.instructions[term as usize].sub = 0;
            body.instructions[term as usize].r#type = first.r#type;
            body.instructions[term as usize].ops[0] = selector;
            body.instructions[term as usize].ops[1] = Value::block(target[def]);
            body.instructions[term as usize].ops[2] = Value::none();
            let extra_first = {
                let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                crate::compat::cpp_try!(hoisted)
            };
            body.instructions[term as usize].extra_first = extra_first;
            body.instructions[term as usize].extra_count = pairs.len() as u32;
        }
        let end_unreachable = |body: &mut FunctionBody, uses: &mut [u32], block: BlockId| {
            let term = body.blocks[block as usize].last;
            let end = body.instructions[term as usize];
            if end.ops[0].is(ValueKind::Temp) {
                uses[end.ops[0].index as usize] = uses[end.ops[0].index as usize].wrapping_sub(1);
            }
            let end = &mut body.instructions[term as usize];
            end.op = Opcode::Unreachable;
            end.sub = 0;
            end.flags = 0;
            end.r#type = Type::scalar(TypeKind::Void);
            end.ops = [Value::none(); 3];
            end.extra_first = 0;
            end.extra_count = 0;
        };
        for region_entry in region.iter().skip(1) {
            end_unreachable(body, uses, *region_entry);
        }
        for &b in &self.asked {
            if self.passing[b as usize] != 1 {
                continue;
            }
            while body.blocks[b as usize].first != body.blocks[b as usize].last {
                let first = body.blocks[b as usize].first;
                let phi = body.instructions[first as usize];
                for k in (1..phi.extra_count).step_by(2) {
                    let v = body.operands[(phi.extra_first + k) as usize];
                    if v.is(ValueKind::Temp) {
                        uses[v.index as usize] = uses[v.index as usize].wrapping_sub(1);
                    }
                }
                block_of[first as usize] = kNoId;
                unlink_after(body, b, kNoId, first);
            }
            end_unreachable(body, uses, b);
            self.consumed[b as usize] = 1;
        }
        for &b in region {
            self.consumed[b as usize] = 1;
        }
        Ok(true)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.c.ensure_cfg_light());
        let blocks = self.body().blocks.len();
        vector::assign(&mut self.entered_at, blocks, 0)?;
        if !self.c.cfg.rpo.iter().any(|&b| self.may_form(b)) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.c.entry_uses(Some(&FORM_SWITCHES), true));
        crate::compat::cpp_try!(self.c.entry_block_of(Some(&FORM_SWITCHES), true));
        crate::compat::cpp_try!(vector::assign(&mut self.consumed, blocks, 0,));
        vector::assign(&mut self.exit_at, blocks, 0)?;
        vector::assign(&mut self.region_at, blocks, 0)?;
        vector::assign(&mut self.short, blocks, 0)?;
        vector::assign(&mut self.passing, blocks, 0)?;
        self.asked.clear();
        let mut changed = false;
        let rpo = crate::compat::cpp_try!(sequence::copy(&self.c.cfg.rpo));
        for &b in &rpo {
            if self.consumed[b as usize] != 0 || !crate::compat::cpp_try!(self.form(b)) {
                continue;
            }
            changed = true;
        }
        if changed {
            self.c.invalidate_cfg();
        }
        Ok(changed)
    }
}

impl Drop for SwitchFormer<'_, '_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.path));
        drop(mem::take(&mut self.exit_values));
        drop(mem::take(&mut self.asked));
        drop(mem::take(&mut self.passing));
        drop(mem::take(&mut self.short));
        drop(mem::take(&mut self.region_at));
        drop(mem::take(&mut self.exit_at));
        drop(mem::take(&mut self.consumed));
    }
}

pub static FORM_SWITCHES: PassFunction = PassFunction { run: form_switches };
pub fn form_switches(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = SwitchFormer::new(context);
    pass.run()
}
