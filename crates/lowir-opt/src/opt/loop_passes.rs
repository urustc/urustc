use super::allocation_origins_h::AllocationOrigins;
use super::function_ir_h::*;
use super::ir_symbol_model_h as ir_model;
use super::loop_unrolling_cpp::{
    clone_counted_loop, from_induction, has_contiguous_float_work, indexes_local_array,
    indirect_word_reduction, loop_uses_vectors, recurrence_bound, straighten_single_pass_loop,
    unrolled_size,
};
use super::loops_cpp::{
    counted_trips, find_loops, fold_header_phis, in_loop, locate, locate_offset, make_loop_latch,
    make_loop_preheader, read_before_loop, read_in_preheader, strided_address, strided_apart,
    table_entry,
};
use super::loops_h::{CountedUnrollGuard, Located, Loop, LoopForest, Strided};
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::HeldBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::normalize_integer;
use super::target_model_h;
use crate::compat::indexed::LoopFilter;
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, sequence, vector};
use std::mem;

// Each projection ends before an append, demand, or other conflicting access.
macro_rules! r {
    ($p:expr, pred_first, $i:expr) => {
        ($p).pred.offsets()[$i as usize]
    };
    ($p:expr, preds, $i:expr) => {
        ($p).pred.targets()[$i as usize]
    };
    ($p:expr, succ_first, $i:expr) => {
        ($p).succ.offsets()[$i as usize]
    };
    ($p:expr, succs, $i:expr) => {
        ($p).succ.targets()[$i as usize]
    };
    ($p:expr, handler_first, $i:expr) => {
        ($p).handler.offsets()[$i as usize]
    };
    ($p:expr, handlers, $i:expr) => {
        ($p).handler.targets()[$i as usize]
    };
    ($p:expr, $f:ident, $i:expr) => {
        (&($p).$f)[$i as usize]
    };
}
macro_rules! w {
    ($p:expr, $f:ident, $i:expr) => {
        (&mut ($p).$f)[$i as usize]
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Induction {
    phi: InstId,
    value: TempId,
    init: Value,
    next: TempId,
    step_bytes: i64,
    pointer: bool,
}
impl Default for Induction {
    fn default() -> Self {
        Self {
            phi: kNoId,
            value: kNoId,
            init: Value::none(),
            next: kNoId,
            step_bytes: 0,
            pointer: false,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct ExitTest {
    exiting: BlockId,
    exit: BlockId,
    compared: Value,
    bound: Value,
    exit_value: Value,
    trips: i64,
    ordered: bool,
    entered: ComparePredicate,
}
impl Default for ExitTest {
    fn default() -> Self {
        Self {
            exiting: kNoId,
            exit: kNoId,
            compared: Value::none(),
            bound: Value::none(),
            exit_value: Value::none(),
            trips: -1,
            ordered: false,
            entered: ComparePredicate::Lt,
        }
    }
}
#[derive(Clone, Copy)]
struct LoopInvariance<'a> {
    params: u32,
    non_param_temps: &'a [Temp],
    block_of: &'a [BlockId],
    filter: LoopFilter<'a>,
}

impl<'a> LoopInvariance<'a> {
    #[inline(always)]
    fn new(
        body: &'a FunctionBody,
        block_of: &'a [BlockId],
        forest: &'a LoopForest,
        lp: u32,
    ) -> Self {
        Self::with_filter(body, block_of, forest.innermost.filter(lp))
    }

    #[inline(always)]
    fn with_filter(
        body: &'a FunctionBody,
        block_of: &'a [BlockId],
        filter: LoopFilter<'a>,
    ) -> Self {
        let temps_len = body.temps.len().min(kNoId as usize);
        let params = body.parameter_count;
        let non_param_temps = if (params as usize) <= temps_len {
            &body.temps[params as usize..temps_len]
        } else {
            &[]
        };
        let block_of = &block_of[..block_of.len().min(kNoId as usize)];
        Self {
            params,
            non_param_temps,
            block_of,
            filter,
        }
    }

    #[inline(always)]
    fn is_invariant_temp(self, index: TempId) -> bool {
        debug_assert!(
            index < self.params
                || (index.wrapping_sub(self.params) as usize) < self.non_param_temps.len(),
            "temp index out of bounds"
        );
        let Some(temp) = self
            .non_param_temps
            .get(index.wrapping_sub(self.params) as usize)
        else {
            return true;
        };
        let def = temp.def;
        match self.block_of.get(def as usize) {
            Some(&def_block) => def_block != kNoId && !self.filter.contains(def_block),
            None => def != kNoId,
        }
    }

    #[inline(always)]
    fn is_invariant(self, v: Value) -> bool {
        !v.is(ValueKind::Temp) || self.is_invariant_temp(v.index)
    }
}

struct LoopPass<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // body_ and cfg_ are reached through c at each use, without a retained
    // borrow.
    // Rust drops fields in declaration order, so list the owning fields
    // in the order their C++ destructors run.
    // Set whenever hoist_from runs: hoist_loads, its only caller, resets it
    // to the current body's origins before the first call and never clears
    // it (the source dereferences origins_ there unconditionally).
    origins: NullableOwned<AllocationOrigins>,
    live_objects: Vec<u64>,
    read_temps: Vec<TempId>,
    loop_reads: Vec<u32>,
    hoist_escaped: Vec<u8>,
    hoist_uses: Vec<u32>,
    latches_made: Vec<BlockId>,
    forest: LoopForest,
}
impl HeldBody for LoopPass<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        &self.c.body
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.c.body
    }
}
impl<'a, 'ctx> LoopPass<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            latches_made: Vec::new(),
            hoist_uses: Vec::new(),
            hoist_escaped: Vec::new(),
            loop_reads: Vec::new(),
            read_temps: Vec::new(),
            live_objects: Vec::new(),
            origins: NullableOwned::default(),
        }
    }
    fn innermost(&self, lp: u32) -> bool {
        for l in &self.forest.loops {
            if l.parent == lp {
                return false;
            }
        }
        true
    }
    #[inline(always)]
    fn invariant(&self, lp: u32, v: Value) -> bool {
        Self::invariant_at(self.body(), &self.c.block_of, &self.forest, lp, v)
    }

    #[inline(always)]
    fn invariant_at(
        body: &FunctionBody,
        block_of: &[BlockId],
        forest: &LoopForest,
        lp: u32,
        v: Value,
    ) -> bool {
        Self::invariant_with_filter(body, block_of, forest.innermost.filter(lp), v)
    }

    #[inline(always)]
    fn invariant_with_filter(
        body: &FunctionBody,
        block_of: &[BlockId],
        filter: LoopFilter<'_>,
        v: Value,
    ) -> bool {
        LoopInvariance::with_filter(body, block_of, filter).is_invariant(v)
    }
    fn induction(&self, lp: u32, id: InstId, out: &mut Induction, several: bool) -> bool {
        let body = self.body();
        // This query only reads the body, so the phi and step records are read
        // in place, as the source's references do.
        {
            let l = &self.forest.loops[lp as usize];
            let phi = &r!(body, instructions, id);
            if phi.op != Opcode::Phi
                || l.latches.is_empty()
                || (if several {
                    phi.extra_count as usize != 2 * l.latches.len() + 2
                } else {
                    phi.extra_count != 4 || l.latches.len() != 1
                })
            {
                return false;
            }
            out.phi = id;
            out.value = phi.result;
            out.init = phi_incoming(
                body,
                phi,
                if l.preheader != kNoId {
                    l.preheader
                } else {
                    kNoId
                },
            );
            let next = phi_incoming(body, phi, l.latches[0]);
            let mut entering = 0u32;
            for k in (0..phi.extra_count).step_by(2) {
                let value = r!(body, operands, phi.extra_first + k + 1);
                if !l
                    .latches
                    .contains(&r!(body, operands, phi.extra_first + k).index)
                {
                    out.init = value;
                    entering = entering.wrapping_add(1);
                } else if value != next {
                    return false;
                }
            }
            if (several && entering != 1)
                || !next.is(ValueKind::Temp)
                || !self.invariant(lp, out.init)
            {
                return false;
            }
            let def = r!(body, temps, next.index).def;
            if def == kNoId {
                return false;
            }
            let step = &r!(body, instructions, def);
            if !(step.ops[0].is(ValueKind::Temp) && step.ops[0].index == phi.result)
                || !step.ops[1].is(ValueKind::Integer)
            {
                return false;
            }
            let c = r!(body, literals, step.ops[1].index).low as i64;
            out.next = next.index;
            if step.op == Opcode::Index && phi.r#type.is_pointer() {
                out.pointer = true;
                out.step_bytes = c.wrapping_mul(storage_bytes(step.r#type) as i64);
                return out.step_bytes != 0;
            }
            if step.op == Opcode::Binary
                && step.r#type == phi.r#type
                && phi.r#type.is_integer()
                && (BinaryOp(step.sub) == BinaryOp::Add || BinaryOp(step.sub) == BinaryOp::Sub)
            {
                let bits = normalize_integer(step.r#type, r!(body, literals, step.ops[1].index));
                let signed_c = bits.low as i64;
                out.step_bytes = if BinaryOp(step.sub) == BinaryOp::Add {
                    signed_c
                } else {
                    signed_c.wrapping_neg()
                };
                return out.step_bytes != 0;
            }
            false
        }
    }
}
fn fixed_address(body: &FunctionBody, v: Value) -> bool {
    let at = locate(body, v);
    at.known && (at.root.is(ValueKind::Slot) || at.root.is(ValueKind::Symbol))
}

fn extended_trips(
    body: &FunctionBody,
    extend: &Instruction,
    pred: ComparePredicate,
    continuation: bool,
    (init, bound, step, next): (Value, Value, i64, bool),
    (trips, last): (&mut i64, &mut i128),
) -> bool {
    let width = integer_bits(convert_source_type(extend).kind());
    let sign = extend.sub == ConvertOp::SExt.0;
    let full = 1_i128 << width;
    let low = if sign { (-full / 2) as i64 } else { 0 };
    let high = (if sign { full / 2 - 1 } else { full - 1 }) as i64;
    let mut start = (body.literals[init.index as usize].low & (full - 1) as u64) as i64;
    if sign && start > high {
        start = (i128::from(start) - full) as i64;
    }
    let limit = normalize_integer(extend.r#type, body.literals[bound.index as usize]).low as i64;
    counted_trips(
        extend.r#type,
        pred,
        continuation,
        (i128::from(start), i128::from(step), i128::from(limit), next),
        (trips, last),
    ) && *last >= i128::from(low)
        && *last <= i128::from(high)
}

impl<'a, 'ctx> LoopPass<'a, 'ctx> {
    fn add_narrow_accumulators(&self, lp: u32, ivs: &mut Vec<Induction>) -> Result<(), BadAlloc> {
        let body = self.body();
        let l = &self.forest.loops[lp as usize];
        if l.latches.len() != 1 {
            return Ok(());
        }
        // Copy snapshots replace nullable instruction references.
        {
            let convert_of = move |v: Value, trunc: bool| {
                if !v.is(ValueKind::Temp) || r!(body, temps, v.index).def == kNoId {
                    return None;
                }
                let def = r!(body, instructions, r!(body, temps, v.index).def);
                if def.op != Opcode::Convert {
                    return None;
                }
                let op = ConvertOp(def.sub);
                if if trunc {
                    op == ConvertOp::Trunc
                } else {
                    op == ConvertOp::SExt || op == ConvertOp::ZExt
                } {
                    Some(def)
                } else {
                    None
                }
            };
            let mut i = r!(body, blocks, l.header).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                let phi = r!(body, instructions, i);
                // A single-iteration block preserves the C++ continue increment.
                'candidate: {
                    if phi.extra_count != 4 || !phi.r#type.is_integer() {
                        break 'candidate;
                    }
                    let defaults = Induction::default();
                    let mut iv = Induction {
                        phi: i,
                        value: phi.result,
                        ..defaults
                    };
                    let next = phi_incoming(body, &phi, l.latches[0]);
                    for k in (0..4).step_by(2) {
                        if r!(body, operands, phi.extra_first + k).index != l.latches[0] {
                            iv.init = r!(body, operands, phi.extra_first + k + 1);
                        }
                    }
                    let narrow = convert_of(next, true);
                    if narrow.is_none() {
                        break 'candidate;
                    }
                    let narrow = narrow.unwrap();
                    if narrow.r#type != phi.r#type
                        || !self.invariant(lp, iv.init)
                        || !narrow.ops[0].is(ValueKind::Temp)
                        || r!(body, temps, narrow.ops[0].index).def == kNoId
                    {
                        break 'candidate;
                    }
                    let sum = r!(body, instructions, r!(body, temps, narrow.ops[0].index).def);
                    if sum.op != Opcode::Binary
                        || !sum.ops[1].is(ValueKind::Integer)
                        || (BinaryOp(sum.sub) != BinaryOp::Add
                            && BinaryOp(sum.sub) != BinaryOp::Sub)
                    {
                        break 'candidate;
                    }
                    let wide = convert_of(sum.ops[0], false);
                    if wide.is_none() {
                        break 'candidate;
                    }
                    let wide = wide.unwrap();
                    if convert_source_type(&wide) != phi.r#type
                        || !wide.ops[0].is(ValueKind::Temp)
                        || wide.ops[0].index != phi.result
                    {
                        break 'candidate;
                    }
                    let c = normalize_integer(phi.r#type, r!(body, literals, sum.ops[1].index)).low
                        as i64;
                    iv.next = next.index;
                    iv.step_bytes = if BinaryOp(sum.sub) == BinaryOp::Add {
                        c
                    } else {
                        c.wrapping_neg()
                    };
                    if iv.step_bytes != 0 {
                        crate::compat::cpp_try!(vector::push(ivs, iv));
                    }
                }
                i = r!(body, instructions, i).next;
            }
        }
        Ok(())
    }
    fn unroll_bound(&self, lp: u32, tested: BlockId, iv_temp: &mut TempId) -> i64 {
        let body = self.body();
        let c = &*self.c;
        let l = &self.forest.loops[lp as usize];
        // All instruction/value projections are copied before further queries.
        {
            let term = r!(body, instructions, r!(body, blocks, tested).last);
            if term.op != Opcode::Branch
                || !term.ops[0].is(ValueKind::Temp)
                || in_loop(&self.forest, lp, term.ops[1].index)
                    == in_loop(&self.forest, lp, term.ops[2].index)
            {
                return -1;
            }
            let cmp_id = r!(body, temps, term.ops[0].index).def;
            if cmp_id == kNoId
                || r!(body, instructions, cmp_id).op != Opcode::Compare
                || r!(c, block_of, cmp_id) != tested
            {
                return -1;
            }
            let cmp = r!(body, instructions, cmp_id);
            let leave_on_true = !in_loop(&self.forest, lp, term.ops[1].index);
            let mut i = r!(body, blocks, l.header).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                let mut iv = Induction::default();
                if self.induction(lp, i, &mut iv, l.latches.len() > 1) {
                    for side in 0..2 {
                        let v = cmp.ops[side];
                        let other = cmp.ops[1 - side];
                        if !v.is(ValueKind::Temp) || (v.index != iv.value && v.index != iv.next) {
                            continue;
                        }
                        let pred = if side == 0 {
                            ComparePredicate(cmp.sub)
                        } else {
                            swapped(ComparePredicate(cmp.sub))
                        };
                        let start;
                        let bound;
                        let mut ty = cmp.r#type;
                        if iv.pointer {
                            let equality = (pred == ComparePredicate::Ne && !leave_on_true)
                                || (pred == ComparePredicate::Eq && leave_on_true);
                            let relative =
                                c.level >= 3 && c.program().target == target_model_h::Target::Linux;
                            let from = locate_offset(body, iv.init, relative);
                            let to = locate_offset(body, other, relative);
                            if !equality
                                || !from.known
                                || !to.known
                                || from.root != to.root
                                || from.root.is(ValueKind::None)
                            {
                                continue;
                            }
                            start = from.offset as i128;
                            bound = to.offset as i128;
                            ty = Type::scalar(TypeKind::I64);
                        } else {
                            if !iv.init.is(ValueKind::Integer)
                                || !other.is(ValueKind::Integer)
                                || !ty.is_integer()
                            {
                                continue;
                            }
                            start = normalize_integer(ty, r!(body, literals, iv.init.index)).low
                                as i64 as i128;
                            bound = normalize_integer(ty, r!(body, literals, other.index)).low
                                as i64 as i128;
                        }
                        let mut last = 0;
                        let mut trips = 0;
                        if counted_trips(
                            ty,
                            pred,
                            !leave_on_true,
                            (start, iv.step_bytes as i128, bound, v.index == iv.next),
                            (&mut trips, &mut last),
                        ) {
                            *iv_temp = iv.value;
                            return trips + i64::from(tested != l.header);
                        }
                    }
                }
                i = r!(body, instructions, i).next;
            }
            -1
        }
    }
    fn induction_extension(&self, ty: Type, value: Value) -> Option<Instruction> {
        let body = self.body();
        // A copied instruction keeps the extension description through literal
        // interning.
        {
            if !value.is(ValueKind::Temp)
                || !ty.is_integer()
                || r!(body, temps, value.index).def == kNoId
            {
                return None;
            }
            let inst = r!(body, instructions, r!(body, temps, value.index).def);
            if inst.op != Opcode::Convert
                || inst.r#type != ty
                || !inst.ops[0].is(ValueKind::Temp)
                || (inst.sub != ConvertOp::SExt.0 && inst.sub != ConvertOp::ZExt.0)
            {
                return None;
            }
            let from = convert_source_type(&inst);
            if from.is_integer()
                && integer_bits(from.kind()) < integer_bits(ty.kind())
                && integer_bits(ty.kind()) <= 64
            {
                Some(inst)
            } else {
                None
            }
        }
    }
    fn exit_test(
        &mut self,
        lp: u32,
        out: &mut ExitTest,
        ivs: &mut Vec<Induction>,
        fixed_bounds: bool,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        let cfg = &self.c.cfg;
        // Every borrow of the body ends before its literal growth, which
        // returns at once; loop snapshots are owned.
        {
            let l = &self.forest.loops[lp as usize];
            let mut exits = 0u32;
            for &b in &l.blocks {
                for k in r!(cfg, succ_first, b)..r!(cfg, succ_first, b + 1) {
                    if !in_loop(&self.forest, lp, r!(cfg, succs, k)) {
                        exits = exits.wrapping_add(1);
                        out.exiting = b;
                        out.exit = r!(cfg, succs, k);
                    }
                }
            }
            if exits != 1 || r!(cfg, flags, out.exit) & BF_HANDLER != 0 {
                return Ok(false);
            }
            let mut i = r!(body, blocks, l.header).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                let mut iv = Induction::default();
                if self.induction(lp, i, &mut iv, false) {
                    crate::compat::cpp_try!(vector::push(ivs, iv));
                }
                i = r!(body, instructions, i).next;
            }
            let term = r!(body, instructions, r!(body, blocks, out.exiting).last);
            if term.op != Opcode::Branch
                || !term.ops[0].is(ValueKind::Temp)
                || term.ops[1].index == term.ops[2].index
            {
                return Ok(false);
            }
            let def = r!(body, temps, term.ops[0].index).def;
            if def == kNoId || r!(body, instructions, def).op != Opcode::Compare {
                return Ok(false);
            }
            let cmp = r!(body, instructions, def);
            let leave_on_true = term.ops[1].index == out.exit;
            let mut ordered = false;
            let mut ordered_compared = Value::none();
            let mut ordered_bound = Value::none();
            for iv in ivs {
                for side in 0..2 {
                    let mut v = cmp.ops[side];
                    let other = cmp.ops[1 - side];
                    let extension = if fixed_bounds && other.is(ValueKind::Integer) {
                        self.induction_extension(cmp.r#type, v)
                    } else {
                        None
                    };
                    if let Some(extend) = extension {
                        v = extend.ops[0];
                    }
                    if !v.is(ValueKind::Temp) || (v.index != iv.value && v.index != iv.next) {
                        continue;
                    }
                    if !self.invariant(lp, other)
                        && !(fixed_bounds && iv.pointer && fixed_address(body, other))
                    {
                        continue;
                    }
                    let mut pred = if side == 0 {
                        ComparePredicate(cmp.sub)
                    } else {
                        swapped(ComparePredicate(cmp.sub))
                    };
                    if other.is(ValueKind::Integer)
                        && r!(body, literals, other.index).low == 0
                        && r!(body, literals, other.index).high == 0
                    {
                        if pred == ComparePredicate::Ugt {
                            pred = ComparePredicate::Ne;
                        } else if pred == ComparePredicate::Ule {
                            pred = ComparePredicate::Eq;
                        }
                    }
                    out.compared = v;
                    out.bound = other;
                    out.exit_value = other;
                    out.trips = -1;
                    if !iv.pointer
                        && iv.init.is(ValueKind::Integer)
                        && other.is(ValueKind::Integer)
                        && cmp.r#type.is_integer()
                    {
                        let a = normalize_integer(cmp.r#type, r!(body, literals, iv.init.index));
                        let b = normalize_integer(cmp.r#type, r!(body, literals, other.index));
                        let mut last = 0;
                        let mut trips = 0;
                        let counted = if let Some(extend) = extension {
                            extended_trips(
                                body,
                                &extend,
                                pred,
                                !leave_on_true,
                                (iv.init, other, iv.step_bytes, v.index == iv.next),
                                (&mut trips, &mut last),
                            )
                        } else {
                            counted_trips(
                                cmp.r#type,
                                pred,
                                !leave_on_true,
                                (
                                    a.low as i64 as i128,
                                    iv.step_bytes as i128,
                                    b.low as i64 as i128,
                                    v.index == iv.next,
                                ),
                                (&mut trips, &mut last),
                            )
                        };
                        if counted {
                            out.trips = trips;
                            let bits = Literal {
                                low: last as u64,
                                high: (last >> 64) as u64,
                            };
                            out.exit_value = crate::compat::cpp_try!(integer_value(
                                self.body_mut(),
                                normalize_integer(cmp.r#type, bits),
                            ));
                            return Ok(true);
                        }
                    }
                    if extension.is_some() {
                        continue;
                    }
                    let equality = (pred == ComparePredicate::Ne && !leave_on_true)
                        || (pred == ComparePredicate::Eq && leave_on_true);
                    let from = locate(body, iv.init);
                    let to = locate(body, other);
                    if iv.pointer
                        && equality
                        && from.known
                        && to.known
                        && from.root == to.root
                        && !from.root.is(ValueKind::None)
                    {
                        let mut last = 0;
                        let mut trips = 0;
                        if counted_trips(
                            Type::scalar(TypeKind::I64),
                            pred,
                            !leave_on_true,
                            (
                                from.offset as i128,
                                iv.step_bytes as i128,
                                to.offset as i128,
                                v.index == iv.next,
                            ),
                            (&mut trips, &mut last),
                        ) {
                            out.trips = trips;
                            return Ok(true);
                        }
                    }
                    if equality && (iv.pointer || iv.step_bytes == 1 || iv.step_bytes == -1) {
                        return Ok(true);
                    }
                    let stays = if leave_on_true { inverted(pred) } else { pred };
                    let towards = if iv.step_bytes == 1 {
                        stays == ComparePredicate::Lt || stays == ComparePredicate::Ult
                    } else {
                        stays == ComparePredicate::Gt || stays == ComparePredicate::Ugt
                    };
                    if !iv.pointer
                        && v.index == iv.value
                        && (iv.step_bytes == 1 || iv.step_bytes == -1)
                        && towards
                        && cmp.r#type.is_integer()
                    {
                        ordered = true;
                        out.entered = stays;
                        ordered_compared = v;
                        ordered_bound = other;
                    }
                }
            }
            if ordered {
                out.compared = ordered_compared;
                out.bound = ordered_bound;
                out.exit_value = ordered_bound;
                out.trips = -1;
                out.ordered = true;
            }
            Ok(false)
        }
    }
    fn effect_free(&self, lp: u32) -> bool {
        let body = self.body();
        {
            for &b in &self.forest.loops[lp as usize].blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op != Opcode::Jump && inst.op != Opcode::Branch {
                        if !is_pure(&inst) {
                            return false;
                        }
                        if inst.op == Opcode::Binary {
                            let op = BinaryOp(inst.sub);
                            if op == BinaryOp::Div
                                || op == BinaryOp::Mod
                                || op == BinaryOp::UDiv
                                || op == BinaryOp::UMod
                            {
                                return false;
                            }
                        }
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            true
        }
    }
    fn private_values(&self, lp: u32, test: &ExitTest, _ivs: &[Induction]) -> bool {
        let body = self.body();
        let instructions = InstructionWindow::new(body);
        let invariance = LoopInvariance::new(body, &self.c.block_of, &self.forest, lp);
        let mut ok = true;
        // The const traversal retains no references and makes no mutation.
        {
            for &b in &body.layout {
                if invariance.filter.contains(b) {
                    continue;
                }
                let mut i = r!(body, blocks, b).first;
                while ok {
                    let Some(inst) = instructions.link(i) else {
                        break;
                    };
                    for_each_operand_const(body, inst, |v| {
                        if v.is(ValueKind::Temp)
                            && !invariance.is_invariant_temp(v.index)
                            && *v != test.compared
                        {
                            ok = false;
                        }
                        Ok::<_, BadAlloc>(())
                    })
                    .expect("infallible observer");
                    i = inst.next;
                }
            }
        }
        ok
    }
    fn exit_reads(
        &self,
        lp: u32,
        test: &ExitTest,
        ivs: &[Induction],
        read: &mut Vec<u8>,
        tested: &mut Option<usize>,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        if test.exiting != self.forest.loops[lp as usize].header
            || !test.compared.is(ValueKind::Temp)
        {
            return Ok(false);
        }
        // The body stays read only; outputs own independent storage.
        {
            for (k, iv) in ivs.iter().enumerate() {
                if iv.value == test.compared.index {
                    *tested = Some(k);
                }
            }
            let Some(tested_k) = *tested else {
                return Ok(false);
            };
            let tested = &ivs[tested_k];
            if test.trips < 0
                && !tested.pointer
                && tested.step_bytes != 1
                && tested.step_bytes != -1
            {
                return Ok(false);
            }
            let fits = |t: Type| {
                t.is_pointer()
                    || (t.is_integer() && t.kind() != TypeKind::I128 && t.kind() != TypeKind::I1)
            };
            if !fits(r!(body, temps, tested.value).r#type) {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::assign(read, ivs.len(), 0u8));
            let instructions = InstructionWindow::new(body);
            let invariance = LoopInvariance::new(body, &self.c.block_of, &self.forest, lp);
            let mut ok = true;
            for &b in &body.layout {
                if invariance.filter.contains(b) {
                    continue;
                }
                let mut i = r!(body, blocks, b).first;
                while ok {
                    let Some(inst) = instructions.link(i) else {
                        break;
                    };
                    let walked = for_each_operand_const(body, inst, |v| {
                        if !v.is(ValueKind::Temp) || invariance.is_invariant_temp(v.index) {
                            return Ok::<_, BadAlloc>(());
                        }
                        let mut found = false;
                        for k in 0..ivs.len() {
                            if ivs[k].value == v.index {
                                read[k] = 1;
                                found = true;
                            }
                        }
                        ok = ok && found;
                        Ok(())
                    });
                    crate::compat::cpp_try!(walked);
                    i = inst.next;
                }
            }
            if !ok {
                return Ok(false);
            }
            for k in 0..ivs.len() {
                if read[k] != 0 && !fits(r!(body, temps, ivs[k].value).r#type) {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
    fn final_values(
        &mut self,
        lp: u32,
        test: &mut ExitTest,
        ivs: &[Induction],
    ) -> Result<bool, BadAlloc> {
        let mut read = Vec::new();
        let mut tested = None;
        if self.forest.loops[lp as usize].preheader == kNoId
            || !crate::compat::cpp_try!(self.exit_reads(lp, test, ivs, &mut read, &mut tested,))
        {
            return Ok(false);
        }
        let tested_k = tested.expect("exit_reads found tested induction");
        let tested = &ivs[tested_k];
        // Copy records and ephemeral projections cross no growth; the emitters
        // take the body as an argument, and callbacks mutate only their current
        // operand.
        {
            let body = &mut *self.c.body;
            let l = &self.forest.loops[lp as usize];
            let pre = l.preheader;
            let term = r!(body, blocks, pre).last;
            let at = std::cell::Cell::new(previous_in_block(body, pre, term));
            let location = r!(body, instructions, term).location;
            let at_ref = &at;
            let mut emit =
                move |mut inst: Instruction, body: &mut FunctionBody| -> Result<Value, BadAlloc> {
                    inst.location = location;
                    let id = crate::compat::cpp_try!(append_instruction(body, inst));
                    let result_type = if inst.op == Opcode::Index {
                        body.pointer_type()
                    } else {
                        inst.r#type
                    };
                    let result = crate::compat::cpp_try!(append_temp(body, result_type, id));
                    w!(body, instructions, id).result = result;
                    insert_after(body, pre, at_ref.get(), id);
                    at_ref.set(id);
                    Ok(Value::temp(r!(body, instructions, id).result))
                };
            // Explicit closure parameters retain the two C++ lambdas' shared
            // emitter state without overlapping mutable closure captures.
            let binary = |op: BinaryOp,
                          ty: Type,
                          a: Value,
                          b: Value,
                          emit: &mut dyn FnMut(
                Instruction,
                &mut FunctionBody,
            ) -> Result<Value, BadAlloc>,
                          body: &mut FunctionBody| {
                let mut inst = make_instruction(Opcode::Binary, ty);
                inst.sub = op.0;
                inst.ops[0] = a;
                inst.ops[1] = b;
                emit(inst, body)
            };
            let literal =
                move |v: i64, body: &mut FunctionBody| integer_value(body, integer_literal(v));
            let i64 = Type::scalar(TypeKind::I64);

            let trips = if test.trips >= 0 {
                crate::compat::cpp_try!(literal(test.trips, body))
            } else if tested.pointer {
                let bytes = crate::compat::cpp_try!(binary(
                    BinaryOp::Sub,
                    body.pointer_type(),
                    test.bound,
                    tested.init,
                    &mut emit,
                    body,
                ));
                let mut count = make_instruction(Opcode::Binary, i64);
                count.sub = BinaryOp::Div.0;
                count.flags = IF_EXACT.0;
                count.ops[0] = bytes;
                count.ops[1] = crate::compat::cpp_try!(literal(tested.step_bytes, body));
                crate::compat::cpp_try!(emit(count, body))
            } else {
                let ty = r!(body, temps, tested.value).r#type;
                let mut diff = if tested.step_bytes == 1 {
                    crate::compat::cpp_try!(binary(
                        BinaryOp::Sub,
                        ty,
                        test.bound,
                        tested.init,
                        &mut emit,
                        body,
                    ))
                } else {
                    crate::compat::cpp_try!(binary(
                        BinaryOp::Sub,
                        ty,
                        tested.init,
                        test.bound,
                        &mut emit,
                        body,
                    ))
                };
                if test.ordered {
                    let mut entered = make_instruction(Opcode::Compare, ty);
                    entered.sub = test.entered.0;
                    entered.ops[0] = tested.init;
                    entered.ops[1] = test.bound;
                    entered.location = location;
                    let id = crate::compat::cpp_try!(append_instruction(body, entered));
                    let result = crate::compat::cpp_try!(append_temp(body, i64, id));
                    w!(body, instructions, id).result = result;
                    insert_after(body, pre, at.get(), id);
                    at.set(id);
                    let runs = Value::temp(r!(body, instructions, id).result);
                    let choose = |first, second, body: &mut FunctionBody| {
                        let mut inst = make_instruction(Opcode::Select, ty);
                        inst.ops[0] = runs;
                        inst.ops[1] = first;
                        inst.ops[2] = second;
                        emit(inst, body)
                    };
                    diff = crate::compat::cpp_try!(choose(
                        diff,
                        crate::compat::cpp_try!(literal(0, body)),
                        body,
                    ));
                    test.exit_value =
                        crate::compat::cpp_try!(choose(test.bound, tested.init, body));
                }
                let mut t = diff;
                if ty.kind() != TypeKind::I64 {
                    let mut widen = make_instruction(Opcode::Convert, i64);
                    widen.sub = ConvertOp::ZExt.0;
                    widen.ops[0] = diff;
                    set_convert_source_type(&mut widen, ty);
                    t = crate::compat::cpp_try!(emit(widen, body));
                }
                t
            };
            let mut exit = {
                let mut v = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut v, ivs.len(), Value::none()));
                v
            };
            for k in 0..ivs.len() {
                if read[k] == 0 {
                    continue;
                }
                let iv = &ivs[k];
                if k == tested_k {
                    exit[k] = test.exit_value;
                    continue;
                }
                let ty = r!(body, temps, iv.value).r#type;
                if iv.pointer {
                    let bytes = crate::compat::cpp_try!(binary(
                        BinaryOp::Mul,
                        i64,
                        trips,
                        crate::compat::cpp_try!(literal(iv.step_bytes, body)),
                        &mut emit,
                        body,
                    ));
                    let mut step = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                    step.ops[0] = iv.init;
                    step.ops[1] = bytes;
                    exit[k] = crate::compat::cpp_try!(emit(step, body));
                    continue;
                }
                let mut count = trips;
                if ty.kind() != TypeKind::I64 {
                    let mut narrow = make_instruction(Opcode::Convert, ty);
                    narrow.sub = ConvertOp::Trunc.0;
                    narrow.ops[0] = trips;
                    set_convert_source_type(&mut narrow, i64);
                    count = crate::compat::cpp_try!(emit(narrow, body));
                }
                let product = crate::compat::cpp_try!(binary(
                    BinaryOp::Mul,
                    ty,
                    count,
                    crate::compat::cpp_try!(literal(iv.step_bytes, body)),
                    &mut emit,
                    body,
                ));
                exit[k] = crate::compat::cpp_try!(binary(
                    BinaryOp::Add,
                    ty,
                    iv.init,
                    product,
                    &mut emit,
                    body,
                ));
            }
            for bi in 0..body.layout.len() {
                let b = r!(body, layout, bi);
                if in_loop(&self.forest, lp, b) {
                    continue;
                }
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let called = for_each_operand_mut(
                        &mut body.operands,
                        &mut body.instructions[i as usize],
                        |v| {
                            if !(*v).is(ValueKind::Temp) || v.index == test.compared.index {
                                return Ok::<_, BadAlloc>(());
                            }
                            for k in 0..ivs.len() {
                                if read[k] != 0 && ivs[k].value == v.index {
                                    *v = exit[k];
                                }
                            }
                            Ok(())
                        },
                    );
                    crate::compat::cpp_try!(called);
                    i = r!(body, instructions, i).next;
                }
            }
            let c = &mut *self.c;
            crate::compat::cpp_try!(map_instruction_blocks(&c.body, &mut c.block_of));
            c.invalidate_block_of();
            Ok(true)
        }
    }
    fn bypass(&mut self, lp: u32, test: &ExitTest) -> Result<bool, BadAlloc> {
        // Snapshots survive append/reallocation. Callbacks edit only their
        // successor or operand slot and capture owned scalar ids.
        {
            let body = &mut *self.c.body;
            let cfg = &self.c.cfg;
            let l = &self.forest.loops[lp as usize];
            let mut entries = Vec::new();
            for k in r!(cfg, pred_first, l.header)..r!(cfg, pred_first, l.header + 1) {
                if !in_loop(&self.forest, lp, r!(cfg, preds, k)) {
                    crate::compat::cpp_try!(vector::push(&mut entries, r!(cfg, preds, k)));
                }
            }
            let exit_value = |v: Value| {
                if v == test.compared {
                    test.exit_value
                } else {
                    v
                }
            };
            for &p in &entries {
                let mut conflict = false;
                let mut i = r!(body, blocks, test.exit).first;
                while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                    let phi = r!(body, instructions, i);
                    let existing = phi_incoming(body, &phi, p);
                    conflict = conflict
                        || (!existing.is(ValueKind::None)
                            && existing != exit_value(phi_incoming(body, &phi, test.exiting)));
                    i = r!(body, instructions, i).next;
                }
                let mut from = p;
                if conflict {
                    from = crate::compat::cpp_try!(append_block(body, BlockKind::LoopExit,));
                    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
                    jump.ops[0] = Value::block(test.exit);
                    let id = crate::compat::cpp_try!(append_instruction(body, jump));
                    insert_after(body, from, kNoId, id);
                    let mut layout = Vec::new();
                    for &b in &body.layout {
                        crate::compat::cpp_try!(vector::push(&mut layout, b));
                        if b == p {
                            crate::compat::cpp_try!(vector::push(&mut layout, from));
                        }
                    }
                    mem::swap(&mut body.layout, &mut layout);
                    let id = r!(body, blocks, p).last;
                    redirect_successors(body, id, l.header, from);
                } else {
                    let id = r!(body, blocks, p).last;
                    redirect_successors(body, id, l.header, test.exit);
                }
                let mut i = r!(body, blocks, test.exit).first;
                while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                    let phi = r!(body, instructions, i);
                    if phi_incoming(body, &phi, from).is(ValueKind::None) {
                        let mut pairs = crate::compat::cpp_try!(sequence::copy(
                            &body.operands[phi.extra_first as usize
                                ..(phi.extra_first + phi.extra_count) as usize],
                        ));
                        crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(from),));
                        crate::compat::cpp_try!(vector::push(
                            &mut pairs,
                            exit_value(phi_incoming(body, &phi, test.exiting)),
                        ));
                        let called = append_operands(body, &pairs, pairs.len() as u32);
                        let first = crate::compat::cpp_try!(called);
                        w!(body, instructions, i).extra_first = first;
                        w!(body, instructions, i).extra_count = pairs.len() as u32;
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            remove_phi_incoming(body, test.exit, test.exiting);
            let mut layout = Vec::new();
            for &b in &body.layout {
                if !in_loop(&self.forest, lp, b) {
                    crate::compat::cpp_try!(vector::push(&mut layout, b));
                }
            }
            mem::swap(&mut body.layout, &mut layout);
            if !self.invariant(lp, test.compared) {
                let body = &mut *self.c.body;
                for bi in 0..body.layout.len() {
                    let b = r!(body, layout, bi);
                    if !in_loop(&self.forest, lp, b) {
                        let mut i = r!(body, blocks, b).first;
                        while i != kNoId {
                            let called = for_each_operand_mut(
                                &mut body.operands,
                                &mut body.instructions[i as usize],
                                |v| {
                                    if *v == test.compared {
                                        *v = test.exit_value;
                                    }
                                    Ok::<_, BadAlloc>(())
                                },
                            );
                            crate::compat::cpp_try!(called);
                            i = r!(body, instructions, i).next;
                        }
                    }
                }
            }
            Ok(true)
        }
    }
    fn fill_symbol(&mut self) -> Result<SymbolId, BadAlloc> {
        let body = self.body();
        // These scalar reads end before builtin_symbol mutates the program.
        let types = {
            let size = Type::scalar(if body.pointer_bytes == 4 {
                TypeKind::I32
            } else {
                TypeKind::I64
            });
            [body.pointer_type(), Type::scalar(TypeKind::I32), size]
        };
        self.builtin_symbol(
            b"__cppgm_builtin_memset",
            b"cppgm_builtin_memset",
            &types,
            3,
        )
    }
}
const kMemsetChunkBytes: u64 = 128;
const kIndexedTrips: i64 = 64;
const kIndexedBytes: u64 = 256;
const kIndexedStores: u32 = 4;
const kUnrollTrips: i64 = 4;
const kUnrollBody: u32 = 64;
const kUnrollCallFreeTrips: i64 = 8;
const kUnrollCallFreeBody: u32 = 512;
const kNestedReductionTrips: i64 = 32;
const kSearchTrips: i64 = 16;
const kUnrollRounds: u32 = 16;
const kSearchBody: u32 = 256;
const kUnrollCopies: u32 = 2048;
const kUnrollBranchBody: u32 = 160;
const kUnrollArrayBody: u32 = 640;
const kShortTrips: i64 = 8;

impl<'a, 'ctx> LoopPass<'a, 'ctx> {
    fn run(&mut self, fresh: bool) -> Result<bool, BadAlloc> {
        // No reference survives a whole-context call. All loop counter arrays
        // own independent storage with source lifetimes.
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            if self.forest.loops.is_empty() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&REMOVE_LOOPS), fresh));
            let n = self.forest.loops.len() as u32;
            let mut stores = {
                let mut v = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut v, n as usize, 0u32));
                v
            };
            let mut loads = {
                let mut v = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut v, n as usize, 0u32));
                v
            };
            let mut others = {
                let mut v = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut v, n as usize, 0u32));
                v
            };
            let mut traps = {
                let mut v = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut v, n as usize, 0u32));
                v
            };
            // This count only reads the body, so its instructions are read
            // in place.
            let body = self.body();
            let instructions = InstructionWindow::new(body);
            for &b in &body.layout {
                let x = if (b as usize) < self.forest.innermost.len() {
                    self.forest.innermost[b as usize]
                } else {
                    kNoId
                };
                if x == kNoId {
                    continue;
                }
                let x = x as usize;
                let mut i = r!(body, blocks, b).first;
                while let Some(inst) = instructions.link(i) {
                    if inst.op == Opcode::Store {
                        stores[x] = stores[x].wrapping_add(1);
                    } else if inst.op == Opcode::Load {
                        loads[x] = loads[x].wrapping_add(1);
                    } else if inst.op == Opcode::Binary
                        && (BinaryOp(inst.sub) == BinaryOp::Div
                            || BinaryOp(inst.sub) == BinaryOp::Mod
                            || BinaryOp(inst.sub) == BinaryOp::UDiv
                            || BinaryOp(inst.sub) == BinaryOp::UMod)
                    {
                        traps[x] = traps[x].wrapping_add(1);
                    } else if !is_pure(inst) && inst.op != Opcode::Jump && inst.op != Opcode::Branch
                    {
                        others[x] = others[x].wrapping_add(1);
                    }
                    i = inst.next;
                }
            }
            for k in (0..n as usize).rev() {
                let p = self.forest.loops[k].parent;
                if p == kNoId {
                    continue;
                }
                let p = p as usize;
                stores[p] = stores[p].wrapping_add(stores[k]);
                loads[p] = loads[p].wrapping_add(loads[k]);
                others[p] = others[p].wrapping_add(others[k]);
                traps[p] = traps[p].wrapping_add(traps[k]);
            }
            for k in (0..n as usize).rev() {
                if crate::compat::cpp_try!(straighten_single_pass_loop(
                    self.c,
                    &self.forest,
                    k as u32
                )) {
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.c.stats.loops_removed = self.c.stats.loops_removed.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    self.c.stats.loops_removed.pre_increment();
                    return Ok(true);
                }
            }
            for k in (0..n as usize).rev() {
                if others[k] == 0
                    && stores[k] != 0
                    && crate::compat::cpp_try!(self.count_to_pointer(k as u32))
                {
                    return Ok(true);
                }
            }
            for k in (0..n as usize).rev() {
                if others[k] == 0
                    && stores[k] == 1
                    && loads[k] == 1
                    && crate::compat::cpp_try!(self.hoist_stored_load(k as u32))
                {
                    return Ok(true);
                }
            }
            let mut tries = 0;
            let mut k = n;
            loop {
                let previous = k;
                k = k.wrapping_sub(1);
                if previous == 0 || tries >= kLoopTries {
                    break;
                }
                let x = k as usize;
                let bypassable = stores[x] == 0 && loads[x] == 0 && others[x] == 0 && traps[x] == 0;
                let fill = stores[x] == 1 && loads[x] <= 1 && others[x] == 0;
                let indexed = self.c.level >= 2
                    && stores[x] > 1
                    && stores[x] <= kIndexedStores
                    && loads[x] <= stores[x]
                    && others[x] == 0
                    && traps[x] == 0;
                if !bypassable && !fill && !indexed {
                    continue;
                }
                tries += 1;
                if crate::compat::cpp_try!(self.try_loop(k)) {
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}
const kLoopTries: u32 = 16;
const kLoopRegisters: u32 = 10;
#[repr(C)]
struct LoopWrite {
    at: Located,
    bytes: u64,
    r#type: Type,
    typed: bool,
    fields: Strided,
    error_number: bool,
}

fn dominates_exits(exits: &[BlockId], b: BlockId, cfg: &Cfg) -> bool {
    if exits.is_empty() {
        return false;
    }
    for &e in exits {
        if !cfg.dominates(b, e) {
            return false;
        }
    }
    true
}

fn moved_reads(load: InstId, steps: &[InstId], body: &FunctionBody, loop_reads: &mut [u32]) {
    for k in 0..=steps.len() {
        let x = &body.instructions[if k < steps.len() { steps[k] } else { load } as usize];
        for o in 0..(if x.op == Opcode::Load { 1 } else { 3 }) {
            if x.ops[o].is(ValueKind::Temp)
                && (x.ops[o].index as usize) < loop_reads.len()
                && loop_reads[x.ops[o].index as usize] != 0
            {
                loop_reads[x.ops[o].index as usize] -= 1;
            }
        }
    }
}

fn frees_one(
    load: InstId,
    steps: &[InstId],
    body: &FunctionBody,
    invariance: LoopInvariance<'_>,
    loop_reads: &[u32],
) -> bool {
    let mut frees = false;
    let mut k = 0;
    while k <= steps.len() && !frees {
        let x = &body.instructions[if k < steps.len() { steps[k] } else { load } as usize];
        let mut o = 0;
        while o < (if x.op == Opcode::Load { 1 } else { 3 }) && !frees {
            let v = x.ops[o];
            if v.is(ValueKind::Temp)
                && (v.index as usize) < loop_reads.len()
                && invariance.is_invariant_temp(v.index)
            {
                let mut chain = 0u32;
                for j in 0..=steps.len() {
                    let y =
                        &body.instructions[if j < steps.len() { steps[j] } else { load } as usize];
                    for q in 0..(if y.op == Opcode::Load { 1 } else { 3 }) {
                        chain = chain.wrapping_add(u32::from(y.ops[q] == v));
                    }
                }
                frees = chain == loop_reads[v.index as usize];
            }
            o += 1;
        }
        k += 1;
    }
    frees
}

fn movable_step(d: InstId, body: &FunctionBody, invariance: LoopInvariance<'_>) -> bool {
    let def = &body.instructions[d as usize];
    if !(def.op == Opcode::Index
        || def.op == Opcode::Addr
        || (def.op == Opcode::Copy && def.r#type.is_pointer()))
    {
        return false;
    }
    let mut ok = true;
    for k in 1..3 {
        ok = ok && invariance.is_invariant(def.ops[k]);
    }
    ok
}
impl<'a, 'ctx> LoopPass<'a, 'ctx> {
    fn entry_objects_kept(&mut self, lp: u32, parameter: u32) -> Result<bool, BadAlloc> {
        let c = &*self.c;
        let body = &*c.body;
        let cfg = &c.cfg;
        if parameter >= 64 {
            return Ok(false);
        }
        // Program and signature references are read only. The dataflow
        // vectors own their allocations; no graph mutation occurs.
        {
            let n = cfg.block_count;
            if self.live_objects.len() != n as usize {
                let program = c.program();
                let function =
                    &program.functions[program.symbols[c.symbol as usize].detail as usize];
                let sig = &program.signatures[function.signature as usize];
                let count = body.parameter_count.min(sig.parameter_count).min(64);
                let mut calls = {
                    let mut v = Vec::new();
                    crate::compat::cpp_try!(vector::assign(&mut v, n as usize, 0u8));
                    v
                };
                let mut accessed = {
                    let mut v = Vec::new();
                    crate::compat::cpp_try!(vector::assign(&mut v, n as usize, 0u64));
                    v
                };
                let instructions = InstructionWindow::new(body);
                for &b in &cfg.rpo {
                    let mut i = r!(body, blocks, b).first;
                    while let Some(inst) = instructions.link(i) {
                        if inst.op == Opcode::Call && call_may_write_memory(program, inst) {
                            calls[b as usize] = 1;
                            accessed[b as usize] = 0;
                            i = inst.next;
                            continue;
                        }
                        if inst.op == Opcode::Load || inst.op == Opcode::Store {
                            let at =
                                locate(body, inst.ops[if inst.op == Opcode::Load { 0 } else { 1 }]);
                            if at.root.is(ValueKind::Temp)
                                && at.root.index < count
                                && at.known
                                && at.offset >= 0
                            {
                                let param = program.parameters
                                    [sig.first_parameter as usize + at.root.index as usize];
                                if param.metadata.pass == ir_model::PPM_BY_ADDRESS
                                    && (at.offset as u64) < param.metadata.object_bytes
                                {
                                    accessed[b as usize] |= 1u64 << at.root.index;
                                }
                            }
                        }
                        i = inst.next;
                    }
                }
                let all = if count == 64 {
                    u64::MAX
                } else {
                    (1u64 << count) - 1
                };
                crate::compat::cpp_try!(vector::assign(&mut self.live_objects, n as usize, all,));
                let entry = if cfg.rpo.is_empty() {
                    kNoId
                } else {
                    r!(cfg, rpo, 0)
                };
                let mut changed = true;
                while changed {
                    changed = false;
                    for &b in &cfg.rpo {
                        let mut input = if b == entry
                            || (r!(cfg, flags, b) & BF_HANDLER == 0 && cfg.pred_count(b) != 0)
                        {
                            all
                        } else {
                            0
                        };
                        for &p in cfg.pred.row_slice(b) {
                            if input == 0 {
                                break;
                            }
                            input &= self.live_objects[p as usize];
                        }
                        let out =
                            (if calls[b as usize] != 0 { 0 } else { input }) | accessed[b as usize];
                        if out != self.live_objects[b as usize] {
                            self.live_objects[b as usize] = out;
                            changed = true;
                        }
                    }
                }
            }
            let l = &self.forest.loops[lp as usize];
            let loop_filter = self.forest.innermost.filter(lp);
            for &p in cfg.pred.row_slice(l.header) {
                if !loop_filter.contains(p) && (self.live_objects[p as usize] >> parameter & 1) == 0
                {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
    fn hoist_exits(&self, lp: u32, quiet: bool) -> Result<Vec<BlockId>, BadAlloc> {
        let mut exits = Vec::new();
        if quiet && self.forest.loops[lp as usize].blocks.len() > 1 {
            let cfg = &self.c.cfg;
            let loop_filter = self.forest.innermost.filter(lp);
            for &b in &self.forest.loops[lp as usize].blocks {
                for &succ in cfg.succ.row_slice(b) {
                    if !loop_filter.contains(succ)
                        && (exits.is_empty() || *exits.last().unwrap() != b)
                    {
                        crate::compat::cpp_try!(vector::push(&mut exits, b));
                    }
                }
            }
        }

        Ok(exits)
    }
    fn hoist_from(&mut self, lp: u32, apply: bool) -> Result<bool, BadAlloc> {
        // The forest and work buffers are owned apart from the context. Each
        // graph projection ends before relocation; Instruction, Signature and
        // Parameter snapshots are Copy. No operand callback retains a
        // reference or edits graph storage.
        {
            let pre = self.forest.loops[lp as usize].preheader;
            let header = self.forest.loops[lp as usize].header;
            if apply && pre == kNoId {
                return Ok(false);
            }
            let mut writes = Vec::new();
            let body = &*self.c.body;
            let program = self.c.program();
            let result_bytes = exclusive_result_bytes(program, self.c.symbol);
            let noalias_params = noalias_param_mask(program, self.c.symbol);
            let instructions = InstructionWindow::new(body);
            let (mut cleanup, mut end) = (false, false);
            let mut quiet = true;
            for &b in &self.forest.loops[lp as usize].blocks {
                let mut i = r!(body, blocks, b).first;
                while let Some(inst) = instructions.link(i) {
                    quiet = quiet && inst.op != Opcode::Call && !may_unwind(program, inst);
                    if inst.op == Opcode::Store {
                        let write = LoopWrite {
                            at: locate(body, inst.ops[1]),
                            bytes: storage_bytes(inst.r#type),
                            r#type: inst.r#type,
                            typed: inst.flags & IF_TYPED.0 != 0 && inst.flags & IF_VOLATILE.0 == 0,
                            fields: {
                                let hoisted = strided_address(body, inst.ops[1]);
                                crate::compat::cpp_try!(hoisted)
                            },
                            error_number: false,
                        };
                        crate::compat::cpp_try!(vector::push(&mut writes, write));
                    } else if inst.op == Opcode::CopyObject || inst.op == Opcode::ZeroInit {
                        crate::compat::cpp_try!(vector::push(
                            &mut writes,
                            LoopWrite {
                                at: locate(
                                    body,
                                    inst.ops[if inst.op == Opcode::CopyObject { 1 } else { 0 }],
                                ),
                                bytes: inst.immediate as u64,
                                r#type: Type::scalar(TypeKind::Void),
                                typed: false,
                                fields: Strided::default(),
                                error_number: false,
                            },
                        ));
                    } else if errno_only_call(program, inst) {
                        let unknown = Located {
                            root: Value::none(),
                            offset: 0,
                            known: false,
                        };
                        crate::compat::cpp_try!(vector::push(
                            &mut writes,
                            LoopWrite {
                                at: unknown,
                                bytes: 4,
                                r#type: Type::scalar(TypeKind::I32),
                                typed: true,
                                fields: Strided::default(),
                                error_number: true,
                            },
                        ));
                    } else if let Some(summary) = bounded_call_writes(program, inst) {
                        let address = r!(body, operands, inst.extra_first + summary.parameter);
                        let write = LoopWrite {
                            at: locate(body, address),
                            bytes: summary.bytes,
                            r#type: Type::scalar(TypeKind::Void),
                            typed: false,
                            fields: {
                                let hoisted = strided_address(body, address);
                                crate::compat::cpp_try!(hoisted)
                            },
                            error_number: false,
                        };
                        crate::compat::cpp_try!(vector::push(&mut writes, write));
                    } else if may_write_memory(program, inst)
                        || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 != 0)
                    {
                        // A checked access can have a cleanup around it even
                        // when the only throwing call is on an exit path.
                        match inst.op {
                            Opcode::EhCleanup if !cleanup => cleanup = true,
                            Opcode::EhEnd if !end => end = true,
                            _ => return Ok(false),
                        }
                    }
                    i = inst.next;
                }
            }
            // The markers themselves do not write. Only cross a single
            // cleanup pair in a read-only loop with no calls or unwind
            // edges. Keep all the usual load and preheader safety checks.
            if cleanup != end || (cleanup && (!quiet || !writes.is_empty())) {
                return Ok(false);
            }
            if !writes.is_empty() && self.hoist_escaped.len() != body.slots.len() {
                self.hoist_escaped = crate::compat::cpp_try!(escaped_slots(body, true));
            }
            let function =
                &program.functions[program.symbols[self.c.symbol as usize].detail as usize];
            let sig = program.signatures[function.signature as usize];
            let mut live_in = 0u32;
            for &temp in &self.read_temps {
                self.loop_reads[temp as usize] = 0;
            }
            self.read_temps.clear();
            if self.loop_reads.len() < body.temps.len() {
                crate::compat::cpp_try!(vector::resize(&mut self.loop_reads, body.temps.len(), 0,));
            }
            let invariance = LoopInvariance::new(body, &self.c.block_of, &self.forest, lp);
            let loop_reads: &mut [u32] = &mut self.loop_reads;
            let read_temps = &mut self.read_temps;
            for &b in &self.forest.loops[lp as usize].blocks {
                let mut i = r!(body, blocks, b).first;
                while let Some(inst) = instructions.link(i) {
                    if b == header && inst.op == Opcode::Phi {
                        live_in = live_in.wrapping_add(1);
                    }
                    let walked = for_each_operand_const(body, inst, |v| {
                        if !v.is(ValueKind::Temp) {
                            return Ok::<_, BadAlloc>(());
                        }
                        let Some(slot) = loop_reads.get_mut(v.index as usize) else {
                            return Ok(());
                        };
                        let old = *slot;
                        *slot = old.wrapping_add(1);
                        if old != 0 {
                            return Ok(());
                        }
                        crate::compat::cpp_try!(vector::push(read_temps, v.index));
                        live_in =
                            live_in.wrapping_add(u32::from(invariance.is_invariant_temp(v.index)));
                        Ok(())
                    });
                    crate::compat::cpp_try!(walked);
                    i = inst.next;
                }
            }
            let limit = kLoopRegisters.saturating_sub(live_in);
            let exits = self.hoist_exits(lp, quiet)?;
            let mut changed = self.hoist_invariant_loads(
                (lp, header, pre),
                apply,
                &writes,
                (result_bytes, noalias_params, sig),
                limit,
                &exits,
            )?;
            if changed && !apply {
                return Ok(true);
            }
            if self.hoist_uses.is_empty() {
                crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.hoist_uses));
            }
            let uses = &self.hoist_uses;
            let loop_filter = self.forest.innermost.filter(lp);
            let mut progress = true;
            while progress {
                progress = false;
                for &b in &self.forest.loops[lp as usize].blocks {
                    let mut i = self.c.body.blocks[b as usize].first;
                    'block: while i != kNoId {
                        let hoist = {
                            let body = &*self.c.body;
                            let instructions = InstructionWindow::new(body);
                            let invariance =
                                LoopInvariance::with_filter(body, &self.c.block_of, loop_filter);
                            let mut found = None;
                            while let Some(inst) = instructions.link(i) {
                                let next = inst.next;
                                let bop = BinaryOp(inst.sub);
                                let cop = ConvertOp(inst.sub);
                                let arithmetic = inst.result != kNoId
                                    && (inst.r#type.is_integer() || inst.r#type.is_pointer())
                                    && inst.r#type.kind() != TypeKind::I128
                                    && ((inst.op == Opcode::Binary
                                        && bop != BinaryOp::Div
                                        && bop != BinaryOp::Mod
                                        && bop != BinaryOp::UDiv
                                        && bop != BinaryOp::UMod)
                                        || (inst.op == Opcode::Convert
                                            && convert_source_type(inst).is_integer()
                                            && (cop == ConvertOp::ZExt
                                                || cop == ConvertOp::SExt
                                                || cop == ConvertOp::Trunc)));
                                let to_float = inst.op == Opcode::Convert
                                    && (cop == ConvertOp::SIToFP || cop == ConvertOp::UIToFP)
                                    && (inst.r#type.kind() == TypeKind::F32
                                        || inst.r#type.kind() == TypeKind::F64)
                                    && convert_source_type(inst).kind() != TypeKind::I128;
                                let mut all = arithmetic || to_float;
                                let mut dying = to_float;
                                let mut k = 0;
                                while k < 3 && all {
                                    let v = inst.ops[k];
                                    all = invariance.is_invariant(v);
                                    if v.is(ValueKind::Temp) {
                                        let mut here = 0u32;
                                        for w in inst.ops {
                                            here = here.wrapping_add(u32::from(w == v));
                                        }
                                        dying = dying || uses[v.index as usize] == here;
                                    }
                                    k += 1;
                                }
                                if all && dying {
                                    found = Some((i, next));
                                    break;
                                }
                                i = next;
                            }
                            found
                        };
                        let Some((inst_id, next)) = hoist else {
                            break 'block;
                        };
                        if !apply {
                            return Ok(true);
                        }
                        let c = &mut *self.c;
                        let body = &mut *c.body;
                        let previous = previous_in_block(body, b, inst_id);
                        unlink_after(body, b, previous, inst_id);
                        let previous = previous_in_block(body, pre, r!(body, blocks, pre).last);
                        insert_after(body, pre, previous, inst_id);
                        w!(body, instructions, inst_id).flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
                        w!(c, block_of, inst_id) = pre;
                        c.invalidate_block_of();
                        changed = true;
                        progress = true;
                        i = next;
                    }
                }
            }
            Ok(changed)
        }
    }

    fn hoist_invariant_loads(
        &mut self,
        (lp, header, pre): (u32, BlockId, BlockId),
        apply: bool,
        writes: &[LoopWrite],
        (result_bytes, noalias_params, sig): (u64, NoaliasParams, Signature),
        limit: u32,
        exits: &[BlockId],
    ) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let mut moved = 0;

        let mut progress = true;
        while progress {
            progress = false;
            for bi in 0..self.forest.loops[lp as usize].blocks.len() {
                let b = self.forest.loops[lp as usize].blocks[bi];
                let mut header_clear = b == header;
                let mut i = r!(self.body(), blocks, b).first;
                'block: while i != kNoId {
                    let candidate = {
                        let body = &*self.c.body;
                        let program = self.c.program();
                        let instructions = InstructionWindow::new(body);
                        let invariance =
                            LoopInvariance::new(body, &self.c.block_of, &self.forest, lp);
                        let mut found = None;
                        while let Some(inst) = instructions.link(i) {
                            let next = inst.next;
                            if inst.op == Opcode::Call || may_unwind(program, inst) {
                                header_clear = false;
                            }
                            if inst.op != Opcode::Load
                                || inst.flags & IF_VOLATILE.0 != 0
                                || inst.r#type.is_object()
                                || inst.result == kNoId
                            {
                                i = next;
                                continue;
                            }
                            let mut steps = Vec::new();
                            let mut a = inst.ops[0];
                            while !invariance.is_invariant(a)
                                && a.is(ValueKind::Temp)
                                && r!(body, temps, a.index).def != kNoId
                                && movable_step(r!(body, temps, a.index).def, body, invariance)
                                && steps.len() < 4
                            {
                                crate::compat::cpp_try!(vector::push(
                                    &mut steps,
                                    r!(body, temps, a.index).def,
                                ));
                                a = r!(body, instructions, *steps.last().expect("just pushed")).ops
                                    [0];
                            }
                            if !invariance.is_invariant(a) {
                                i = next;
                                continue;
                            }
                            found = Some((i, next, *inst, steps));
                            break;
                        }
                        found
                    };
                    let Some((inst_id, next, inst, steps)) = candidate else {
                        break 'block;
                    };
                    let body = &*self.c.body;
                    let program = self.c.program();
                    let at = locate(body, inst.ops[0]);
                    let bytes = storage_bytes(inst.r#type);
                    let typed = inst.flags & IF_TYPED.0 != 0;
                    let fields = {
                        let hoisted = strided_address(body, inst.ops[0]);
                        crate::compat::cpp_try!(hoisted)
                    };
                    let in_object = at.known
                        && at.root.is(ValueKind::Temp)
                        && at.root.index < body.parameter_count
                        && inside_larger_object(
                            program,
                            self.c.symbol,
                            at.root.index,
                            at.offset,
                            bytes,
                        );
                    let mut clobbered = false;
                    if !writes.is_empty() {
                        let origins = self.origins.get().expect("hoist_from origins");
                        for w in writes {
                            clobbered = clobbered
                                || (!(w.error_number && in_object)
                                    && may_overlap(
                                        (program, self.c.symbol, noalias_params),
                                        body,
                                        w,
                                        &at,
                                        (&fields, bytes),
                                        (inst.r#type, typed),
                                        (&self.hoist_escaped, result_bytes, origins),
                                    ));
                        }
                    }
                    let on_entry =
                        (header_clear && b == header) || dominates_exits(exits, b, &self.c.cfg);
                    let mut readable = on_entry;
                    if !readable
                        && at.known
                        && (at.root.is(ValueKind::Slot) || at.root.is(ValueKind::Symbol))
                    {
                        readable = true;
                    }
                    if !readable && !at.known && table_entry(body, inst.ops[0], bytes) {
                        readable = true;
                    }
                    if !readable
                        && crate::compat::cpp_try!(read_before_loop(
                            body,
                            &self.c.cfg,
                            &self.forest,
                            lp,
                            &at,
                            inst.r#type,
                        ))
                    {
                        readable = true;
                    }
                    if !readable
                        && at.known
                        && at.offset >= 0
                        && at.root.is(ValueKind::Temp)
                        && at.root.index < body.parameter_count
                        && at.root.index < sig.parameter_count
                    {
                        let param = program.parameters
                            [sig.first_parameter as usize + at.root.index as usize];
                        readable = param.metadata.object_bytes != 0
                            && (at.offset as u64).wrapping_add(bytes)
                                <= param.metadata.object_bytes
                            && crate::compat::cpp_try!(self.entry_objects_kept(lp, at.root.index));
                    }
                    let free = !on_entry
                        && !clobbered
                        && readable
                        && moved >= limit
                        && frees_one(
                            inst_id,
                            &steps,
                            &self.c.body,
                            LoopInvariance::new(&self.c.body, &self.c.block_of, &self.forest, lp),
                            &self.loop_reads,
                        );
                    if clobbered || !readable || (moved >= limit && !on_entry && !free) {
                        i = next;
                        continue;
                    }
                    if !apply {
                        return Ok(true);
                    }
                    if !free {
                        moved = moved.wrapping_add(1);
                    }
                    moved_reads(inst_id, &steps, &self.c.body, &mut self.loop_reads);
                    let result = inst.result;
                    for k in (0..steps.len()).rev() {
                        let s = steps[k];
                        let c = &mut *self.c;
                        let sb = r!(c, block_of, s);
                        let body = &mut *c.body;
                        let previous = previous_in_block(body, sb, s);
                        unlink_after(body, sb, previous, s);
                        let previous = previous_in_block(body, pre, r!(body, blocks, pre).last);
                        insert_after(body, pre, previous, s);
                        if !on_entry {
                            w!(body, instructions, s).flags &=
                                !(IF_NO_WRAP.0 | IF_EXACT.0 | IF_NONNULL.0);
                            if r!(body, instructions, s).op == Opcode::Index {
                                w!(body, instructions, s).set_index_bounds(IndexBounds::None);
                            }
                        }
                        w!(c, block_of, s) = pre;
                        c.invalidate_block_of();
                    }
                    let body = self.body_mut();
                    let previous = previous_in_block(body, b, inst_id);
                    unlink_after(body, b, previous, inst_id);
                    changed = true;
                    progress = true;
                    let c = &*self.c;
                    let known = read_in_preheader(c.program(), &c.body, &c.cfg, pre, &inst);
                    if !known.is(ValueKind::None) {
                        if known.is(ValueKind::Temp)
                            && (known.index as usize) < self.hoist_uses.len()
                        {
                            self.hoist_uses[known.index as usize] = self.hoist_uses
                                [known.index as usize]
                                .wrapping_add(self.hoist_uses[result as usize]);
                        }
                        if known.is(ValueKind::Temp)
                            && (known.index as usize) < self.loop_reads.len()
                            && (result as usize) < self.loop_reads.len()
                        {
                            if self.loop_reads[known.index as usize] == 0 {
                                crate::compat::cpp_try!(vector::push(
                                    &mut self.read_temps,
                                    known.index,
                                ));
                            }
                            self.loop_reads[known.index as usize] = self.loop_reads
                                [known.index as usize]
                                .wrapping_add(self.loop_reads[result as usize]);
                        }
                        replace_all_uses(self.body_mut(), result, known);
                        fold_header_phis(&mut self.c.body, header, known, &mut self.hoist_uses);
                        i = next;
                        continue;
                    }
                    let c = &mut *self.c;
                    let body = &mut *c.body;
                    let previous = previous_in_block(body, pre, r!(body, blocks, pre).last);
                    insert_after(body, pre, previous, inst_id);
                    if !on_entry {
                        w!(body, instructions, inst_id).flags &= !IF_TYPED.0;
                    }
                    w!(c, block_of, inst_id) = pre;
                    c.invalidate_block_of();
                    i = next;
                }
            }
        }

        Ok(changed)
    }

    fn hoist_loads(&mut self) -> Result<bool, BadAlloc> {
        // No reference spans a whole-context demand or invalidation.
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            if self.forest.loops.is_empty() {
                return Ok(false);
            }
            let c = &*self.c;
            self.origins
                .reset(Some(crate::compat::cpp_try!(Owned::try_new_with(|| {
                    AllocationOrigins::new(c.program(), &c.body)
                }))));
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&HOIST_LOOP_LOADS), true));
            let mut made = false;
            for _round in 0..16 {
                let mut one = false;
                let mut lp = 0;
                while lp < self.forest.loops.len() {
                    one = (self.forest.loops[lp].preheader == kNoId
                        && crate::compat::cpp_try!(self.hoist_from(lp as u32, false))
                        && crate::compat::cpp_try!(self.make_preheader(lp as u32)))
                        || one;
                    lp += 1;
                }
                if !one {
                    break;
                }
                made = true;
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                self.live_objects.clear();
                crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
                let c = &mut *self.c;
                crate::compat::cpp_try!(map_instruction_blocks(&c.body, &mut c.block_of,));
                c.invalidate_block_of();
            }
            let mut changed = made;
            for lp in (0..self.forest.loops.len()).rev() {
                changed = crate::compat::cpp_try!(self.hoist_from(lp as u32, true)) || changed;
            }
            Ok(changed)
        }
    }
}
fn step_root(body: &FunctionBody, root: Value) -> bool {
    if !root.is(ValueKind::Temp)
        || root.index < body.parameter_count
        || body.temps[root.index as usize].def == kNoId
    {
        return false;
    }
    let def = body.instructions[body.temps[root.index as usize].def as usize];
    def.op == Opcode::Addr
        || def.op == Opcode::Index
        || (def.op == Opcode::Copy && def.r#type.is_pointer())
}
fn may_overlap(
    (program, symbol, noalias_params): (&Program, SymbolId, NoaliasParams),
    body: &FunctionBody,
    w: &LoopWrite,
    at: &Located,
    (fields, bytes): (&Strided, u64),
    (ty, typed): (Type, bool),
    (escaped, result_bytes, origins): (&[u8], u64, &AllocationOrigins),
) -> bool {
    if origins.apart(w.at.root, at.root) {
        return false;
    }
    if strided_apart(&w.fields, w.bytes, fields, bytes) {
        return false;
    }
    let named_a = w.at.root.is(ValueKind::Slot) || w.at.root.is(ValueKind::Symbol);
    let named_b = at.root.is(ValueKind::Slot) || at.root.is(ValueKind::Symbol);
    if w.at.root == at.root {
        return !w.at.known
            || !at.known
            || (w.at.offset < at.offset.wrapping_add(bytes as i64)
                && at.offset < w.at.offset.wrapping_add(w.bytes as i64));
    }
    if named_a && named_b {
        return false;
    }
    let incoming = |root: Value| root.is(ValueKind::Temp) && root.index < body.parameter_count;
    if (w.at.root.is(ValueKind::Slot) && incoming(at.root))
        || (at.root.is(ValueKind::Slot) && incoming(w.at.root))
    {
        return false;
    }
    if ((w.at.root.is(ValueKind::Slot) && escaped[w.at.root.index as usize] == 0)
        || (at.root.is(ValueKind::Slot) && escaped[at.root.index as usize] == 0))
        && !step_root(body, w.at.root)
        && !step_root(body, at.root)
    {
        return false;
    }
    if (w.at.known
        && exclusive_result_apart(
            result_bytes,
            w.at.root,
            w.at.offset,
            w.bytes,
            at.root,
            body.parameter_count,
        ))
        || (at.known
            && exclusive_result_apart(
                result_bytes,
                at.root,
                at.offset,
                bytes,
                w.at.root,
                body.parameter_count,
            ))
    {
        return false;
    }
    if allocation_apart(program, body, w.at.root, at.root)
        || noalias_parameter_apart_fast(
            program,
            symbol,
            body,
            noalias_params,
            w.at.root,
            at.root,
            false,
        )
    {
        return false;
    }
    !(w.typed && typed && typed_types_apart(w.r#type, ty))
}
pub static HOIST_LOOP_LOADS: PassFunction = PassFunction {
    run: hoist_loop_loads,
};
pub static VERSION_FILL_LOOPS: PassFunction = PassFunction {
    run: version_fill_loops,
};
pub static COLLAPSE_FILL_LOOPS: PassFunction = PassFunction {
    run: collapse_fill_loops,
};
pub static UNROLL_VECTOR_LOOPS: PassFunction = PassFunction {
    run: unroll_vector_loops,
};
pub static UNROLL_LOOPS: PassFunction = PassFunction { run: unroll_loops };
pub static REMOVE_LOOPS: PassFunction = PassFunction { run: remove_loops };
pub fn hoist_loop_loads(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopPass::new(context);
    pass.hoist_loads()
}
pub fn version_fill_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopPass::new(context);
    let changed = crate::compat::cpp_try!(pass.version_fills(true));
    if changed {
        context.invalidate_cfg();
    }
    Ok(changed)
}
pub fn collapse_fill_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopPass::new(context);
    let changed = crate::compat::cpp_try!(pass.version_fills(false));
    if changed {
        context.invalidate_cfg();
    }
    Ok(changed)
}
pub(crate) use memory_loops::is_wide_fill_tail;
pub fn unroll_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopPass::new(context);
    let cold = pass.c.program().symbols[pass.c.symbol as usize]
        .metadata
        .facts
        .flags
        & ir_model::SF_COLD.0
        != 0;
    let changed = crate::compat::cpp_try!(pass.unroll(false, cold));
    if changed {
        context.invalidate_cfg();
    }
    Ok(changed)
}
pub fn unroll_vector_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopPass::new(context);
    let changed = crate::compat::cpp_try!(pass.unroll(true, false));
    if changed {
        context.invalidate_cfg();
    }
    Ok(changed)
}
const kRemovalRounds: u32 = 1024;
pub fn remove_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut any = false;
    for round in 0..kRemovalRounds {
        let mut pass = LoopPass::new(context);
        if !crate::compat::cpp_try!(pass.run(round == 0)) {
            break;
        }
        context.invalidate_cfg();
        any = true;
    }
    Ok(any)
}

#[path = "loop_passes/exit_values.rs"]
mod exit_values;
#[path = "loop_passes/memory_loops.rs"]
mod memory_loops;
