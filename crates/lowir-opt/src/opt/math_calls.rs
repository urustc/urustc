//! Translation of dev/src/opt/math_calls.cpp.
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use super::scalar_fold_h::*;
use crate::compat::{BadAlloc, vector};

const kEntryMathEffects: InstId = kNoId - 2;
const kJoinedMathEffects: InstId = kNoId - 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct Call {
    id: InstId,
    block: BlockId,
    x: Value,
    function: MathFunction,
    last_write: InstId,
    done: bool,
}

struct SinCos<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    calls: Vec<Call>,
}

impl<'a, 'ctx> SinCos<'a, 'ctx> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        self.c.body_mut()
    }

    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(context),
            calls: Vec::new(),
        }
    }

    fn sincos_symbol(&mut self, kind: TypeKind) -> Result<SymbolId, BadAlloc> {
        let name: &[u8] = if kind == TypeKind::F64 {
            b"sincos"
        } else {
            b"sincosf"
        };
        let (symbol, edit) = crate::compat::cpp_try!(self.c.edit_c_function(name));
        let Some(mut edit) = edit else {
            return Ok(symbol);
        };
        let mut sig = Signature {
            first_parameter: edit.parameter_len() as u32,
            parameter_count: 3,
            result: Type::scalar(TypeKind::Void),
            boundary: BoundaryMetadata::default(),
        };
        sig.boundary.unwind = CUM_NO;
        let types = [
            Type::scalar(kind),
            edit.body().pointer_type(),
            edit.body().pointer_type(),
        ];
        for r#type in types {
            let mut p = Parameter {
                name: 0,
                r#type,
                metadata: ParameterMetadata::default(),
            };
            p.metadata.pass = PPM_DIRECT;
            p.metadata.object_bytes = 0;
            crate::compat::cpp_try!(edit.push_parameter(p));
        }
        Ok(crate::compat::cpp_try!(edit.publish(&sig)))
    }

    fn emit(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        mut inst: Instruction,
        r#type: Type,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        {
            let body = self.body_mut();
            inst.location = location;
            let id = crate::compat::cpp_try!(append_instruction(body, inst));
            if !r#type.is_void() {
                body.instructions[id as usize].result =
                    crate::compat::cpp_try!(append_temp(body, r#type, id));
            }
            insert_after(body, block, *at, id);
            *at = id;
            Ok(if r#type.is_void() {
                Value::none()
            } else {
                Value::temp(body.instructions[id as usize].result)
            })
        }
    }

    fn collect_calls(&mut self) -> Result<bool, BadAlloc> {
        let mut sine = false;
        let mut cosine = false;
        {
            let body = self.c.lent_body();
            let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while let Some(inst) = instructions.get(i as usize) {
                    if inst.op == Opcode::Call
                        && inst.flags & IF_SIGNATURE.0 == 0
                        && inst.ops[0].is(ValueKind::Symbol)
                        && inst.extra_count == 1
                        && inst.result != kNoId
                    {
                        let function = self.c.context().program().math_function(inst.ops[0].index);
                        if (function == MathFunction::Sin || function == MathFunction::Cos)
                            && (inst.r#type.kind() == TypeKind::F32
                                || inst.r#type.kind() == TypeKind::F64)
                        {
                            let x = body.operands[inst.extra_first as usize];
                            if x.is(ValueKind::Temp)
                                && body.temps[x.index as usize].r#type == inst.r#type
                            {
                                sine |= function == MathFunction::Sin;
                                cosine |= function == MathFunction::Cos;
                                crate::compat::cpp_try!(vector::push(
                                    &mut self.calls,
                                    Call {
                                        id: i,
                                        block: b,
                                        x,
                                        function,
                                        last_write: kNoId,
                                        done: false,
                                    },
                                ));
                            }
                        }
                    }
                    i = inst.next;
                }
                assert_eq!(i, kNoId, "invalid instruction link");
            }
        }
        Ok(sine && cosine)
    }

    fn incoming_writes(&self, cfg: &Cfg, last: &[InstId]) -> Result<Vec<InstId>, BadAlloc> {
        let mut incoming = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut incoming,
            cfg.block_count as usize,
            kNoId,
        ));
        let mut work = Vec::new();
        let meet = |incoming: &mut [InstId],
                    work: &mut Vec<BlockId>,
                    block: BlockId,
                    write: InstId|
         -> Result<(), BadAlloc> {
            let state = &mut incoming[block as usize];
            if *state == write || *state == kJoinedMathEffects {
                return Ok(());
            }
            *state = if *state == kNoId {
                write
            } else {
                kJoinedMathEffects
            };
            vector::push(work, block)
        };
        crate::compat::cpp_try!(meet(
            &mut incoming,
            &mut work,
            cfg.rpo[0],
            kEntryMathEffects
        ));
        for &block in &cfg.rpo {
            let b = block as usize;
            for i in cfg.handler.offsets()[b]..cfg.handler.offsets()[b + 1] {
                crate::compat::cpp_try!(meet(
                    &mut incoming,
                    &mut work,
                    cfg.handler.targets()[i as usize],
                    kJoinedMathEffects,
                ));
            }
        }
        let mut i = 0;
        while i < work.len() {
            let block = work[i] as usize;
            let write = if last[block] == kNoId {
                incoming[block]
            } else {
                last[block]
            };
            for p in cfg.succ.offsets()[block]..cfg.succ.offsets()[block + 1] {
                crate::compat::cpp_try!(meet(
                    &mut incoming,
                    &mut work,
                    cfg.succ.targets()[p as usize],
                    write
                ));
            }
            i += 1;
        }
        Ok(incoming)
    }

    fn find_last_writes(&mut self) -> Result<(), BadAlloc> {
        let mut last = Vec::new();
        let cfg = &self.c.context().cfg;
        crate::compat::cpp_try!(vector::assign(&mut last, cfg.block_count as usize, kNoId));
        let mut written = false;
        let mut call = 0;
        {
            let body = self.c.lent_body();
            for &block in &body.layout {
                let mut i = body.blocks[block as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    let id = i;
                    i = inst.next;
                    if call < self.calls.len() && id == self.calls[call].id {
                        self.calls[call].last_write = last[block as usize];
                        call += 1;
                        continue;
                    }
                    if inst.op == Opcode::Store
                        && inst.flags & (IF_TYPED.0 | IF_VOLATILE.0) == IF_TYPED.0
                        && typed_types_apart(inst.r#type, Type::scalar(TypeKind::I32))
                    {
                        continue;
                    }
                    if (inst.op == Opcode::Call && inst.flags & IF_SIGNATURE.0 != 0)
                        || may_write_memory(self.c.context().program(), inst)
                    {
                        last[block as usize] = id;
                        written = true;
                    }
                }
            }
        }
        if !written {
            return Ok(());
        }
        let incoming = crate::compat::cpp_try!(self.incoming_writes(cfg, &last));
        for call_site in &mut self.calls {
            if call_site.last_write == kNoId {
                call_site.last_write = incoming[call_site.block as usize];
            }
        }
        Ok(())
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            if !crate::compat::cpp_try!(self.collect_calls()) {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(self.find_last_writes());
            let mut changed = false;
            let mut later = Vec::new();
            let mut reached = Vec::new();
            for first in 0..self.calls.len() {
                if self.calls[first].done {
                    continue;
                }
                later.clear();
                let mut other = false;
                let head = self.calls[first];
                let cfg = &self.c.context().cfg;
                if !cfg.reachable(head.block) {
                    continue;
                }
                let body = self.body();
                let r#type = body.instructions[head.id as usize].r#type;
                let mut exited = false;
                let mut i = first_handler_exit(self.c.context().program(), body, cfg, head.block);
                while i != kNoId && !exited {
                    exited = i == head.id;
                    i = body.instructions[i as usize].next;
                }
                if exited && reached.is_empty() {
                    crate::compat::cpp_try!(find_handler_reached(cfg, &mut reached));
                }
                for k in first + 1..self.calls.len() {
                    let call = &self.calls[k];
                    if call.done
                        || call.x != head.x
                        || body.instructions[call.id as usize].r#type != r#type
                        || call.last_write != head.last_write
                        || !cfg.reachable(call.block)
                        || !cfg.dominates(head.block, call.block)
                        || (call.block != head.block
                            && (head.last_write == kJoinedMathEffects
                                || (exited && reached[call.block as usize] != 0)))
                    {
                        continue;
                    }
                    crate::compat::cpp_try!(vector::push(&mut later, k));
                    other = other || call.function != head.function;
                }
                if !other {
                    continue;
                }
                let symbol = crate::compat::cpp_try!(self.sincos_symbol(r#type.kind()));
                if symbol == kNoId {
                    return Ok(changed);
                }
                let body = self.body_mut();
                let pointer = body.pointer_type();
                let slot = body.slots.len() as u32;
                crate::compat::cpp_try!(vector::push(
                    &mut body.slots,
                    Slot {
                        name: 0,
                        kind: SlotKind::Aggregate,
                        reserved: 0,
                        index: 0,
                        r#type,
                    },
                ));
                crate::compat::cpp_try!(vector::push(
                    &mut body.slots,
                    Slot {
                        name: 0,
                        kind: SlotKind::Aggregate,
                        reserved: 0,
                        index: 0,
                        r#type,
                    },
                ));
                let location = body.instructions[head.id as usize].location;
                let mut at = previous_in_block(body, head.block, head.id);
                let mut addr = make_instruction(Opcode::Addr, pointer);
                addr.ops[0] = Value::slot(slot);
                let sine_at = crate::compat::cpp_try!(
                    self.emit(head.block, &mut at, addr, pointer, location)
                );
                addr.ops[0] = Value::slot(slot.wrapping_add(1));
                let cosine_at = crate::compat::cpp_try!(
                    self.emit(head.block, &mut at, addr, pointer, location)
                );
                let mut call = make_instruction(Opcode::Call, Type::scalar(TypeKind::Void));
                call.ops[0] = Value::symbol(symbol);
                let args = [head.x, sine_at, cosine_at];
                let called = append_operands(self.body_mut(), &args, 3);
                call.extra_first = crate::compat::cpp_try!(called);
                call.extra_count = 3;
                crate::compat::cpp_try!(self.emit(
                    head.block,
                    &mut at,
                    call,
                    Type::scalar(TypeKind::Void),
                    location,
                ));
                let mut load = make_instruction(Opcode::Load, r#type);
                load.ops[0] = sine_at;
                let sine =
                    crate::compat::cpp_try!(self.emit(head.block, &mut at, load, r#type, location));
                load.ops[0] = cosine_at;
                let cosine =
                    crate::compat::cpp_try!(self.emit(head.block, &mut at, load, r#type, location));
                self.combine(first, &later, sine, cosine);
                changed = true;
            }
            if changed {
                self.c.invalidate_block_of();
                self.c.invalidate_cfg();
            }
            Ok(changed)
        }
    }

    fn combine(&mut self, first: usize, later: &[usize], sine: Value, cosine: Value) {
        {
            let mut drop_call = |k: usize| {
                let call = &mut self.calls[k];
                let body = self.c.lent_body_mut();
                let result = body.instructions[call.id as usize].result;
                replace_all_uses(
                    body,
                    result,
                    if call.function == MathFunction::Sin {
                        sine
                    } else {
                        cosine
                    },
                );
                unlink_after(
                    body,
                    call.block,
                    previous_in_block(body, call.block, call.id),
                    call.id,
                );
                call.done = true;
                #[cfg(not(feature = "telemetry-off"))]
                {
                    let stats = self.c.stats_mut();
                    stats.math_calls_shared = stats.math_calls_shared.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.c.stats_mut().math_calls_shared.pre_increment();
                }
            };
            drop_call(first);
            for &k in later {
                drop_call(k);
            }
        }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum GuardedMath {
    None,
    Sqrt,
    Square,
    Reciprocal,
}

fn power_exponent(body: &FunctionBody, call: &Instruction, exponent: &mut f64) -> bool {
    let mut value = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    let kind = call.r#type.kind();
    if !literal_constant(
        body,
        body.operands[call.extra_first.wrapping_add(1) as usize],
        &mut value,
    ) || value.kind != ValueKind::Float
        || value.float_kind != kind
    {
        return false;
    }
    *exponent = if kind == TypeKind::F64 {
        f64::from_bits(value.bits.low)
    } else {
        f64::from(f32::from_bits(value.bits.low as u32))
    };
    true
}

fn power_operation(exponent: f64) -> GuardedMath {
    if exponent == 2.0 {
        return GuardedMath::Square;
    }
    if exponent == -1.0 {
        GuardedMath::Reciprocal
    } else {
        GuardedMath::None
    }
}

struct PowerRange {
    mask: u64,
    low: u64,
    high: u64,
}

fn power_range(kind: TypeKind, operation: GuardedMath) -> PowerRange {
    let narrow = kind == TypeKind::F32;
    let fraction = if narrow { 23 } else { 52 };
    let bias = if narrow { 127u64 } else { 1023 };
    let mask = if narrow {
        0x7fffffff
    } else {
        0x7fffffffffffffff
    };
    // These input intervals have finite, normal results even at the ends.
    if operation == GuardedMath::Square {
        return PowerRange {
            mask,
            low: bias.div_ceil(2) << fraction,
            high: (bias + bias.div_ceil(2)) << fraction,
        };
    }
    PowerRange {
        mask,
        low: 1u64 << (fraction - 1),
        high: (2 * bias - 1) << fraction,
    }
}

fn power_literal_is_safe(
    body: &FunctionBody,
    x: Value,
    kind: TypeKind,
    operation: GuardedMath,
) -> bool {
    let mut value = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    if !literal_constant(body, x, &mut value)
        || value.kind != ValueKind::Float
        || value.float_kind != kind
    {
        return false;
    }
    let range = power_range(kind, operation);
    let magnitude = value.bits.low & range.mask;
    let infinity = if kind == TypeKind::F32 {
        0x7f800000
    } else {
        0x7ff0000000000000
    };
    (magnitude >= range.low && magnitude < range.high)
        || (magnitude == 0 && operation == GuardedMath::Square)
        || magnitude == infinity
}

fn math_arithmetic(
    body: &mut FunctionBody,
    call: &Instruction,
    operation: GuardedMath,
) -> Result<Instruction, BadAlloc> {
    let x = body.operands[call.extra_first as usize];
    if operation == GuardedMath::Sqrt {
        let mut root = make_instruction(Opcode::Unary, call.r#type);
        root.sub = UnaryOp::Sqrt.0;
        root.ops[0] = x;
        return Ok(root);
    }
    let mut power = make_instruction(Opcode::Binary, call.r#type);
    power.ops[1] = x;
    let divide = operation == GuardedMath::Reciprocal;
    power.sub = if divide {
        BinaryOp::Div.0
    } else {
        BinaryOp::Mul.0
    };
    power.ops[0] = if divide {
        let one = crate::compat::cpp_try!(integer_value(body, integer_literal(1)));
        crate::compat::cpp_try!(phi_input(body, call.r#type, one))
    } else {
        x
    };
    Ok(power)
}

const kSignDepth: u32 = 6;
const kSignDominators: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy)]
struct Site {
    block: BlockId,
    id: InstId,
    op: GuardedMath,
}

struct MathGuards<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    // The source cfg_ reference observes c.cfg, including subsequent rebuilds.
    // Project it through c at each use to avoid an overlapping Rust reference.
}

impl<'a, 'ctx> MathGuards<'a, 'ctx> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        self.c.body_mut()
    }

    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(context),
        }
    }

    fn not_negative_literal(&self, v: Value, r#type: Type) -> Result<bool, BadAlloc> {
        {
            let mut k = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut ge = k;
            Ok(literal_constant(self.body(), v, &mut k)
                && crate::compat::cpp_try!(fold_compare(
                    ComparePredicate::Ge,
                    r#type,
                    &k,
                    &integer_constant(Type::scalar(TypeKind::I64), integer_literal(0)),
                    &mut ge,
                ))
                && is_integer(Type::scalar(TypeKind::I64), &ge, 1))
        }
    }

    fn never_negative(&self, x: Value, r#type: Type, depth: u32) -> Result<bool, BadAlloc> {
        {
            let body = self.body();
            if x.is_literal() {
                return self.not_negative_literal(x, r#type);
            }
            if !x.is(ValueKind::Temp)
                || x.index < body.parameter_count
                || body.temps[x.index as usize].def == kNoId
                || depth == kSignDepth
            {
                return Ok(false);
            }
            let d = &body.instructions[body.temps[x.index as usize].def as usize];
            if !d.r#type.is_float() {
                return Ok(d.op == Opcode::Convert && d.sub == ConvertOp::UIToFP.0);
            }
            Ok(match d.op {
                Opcode::Unary => d.sub == UnaryOp::Sqrt.0,
                Opcode::Binary => match BinaryOp(d.sub) {
                    BinaryOp::Mul => {
                        d.ops[0] == d.ops[1]
                            || (crate::compat::cpp_try!(self.never_negative(
                                d.ops[0],
                                d.r#type,
                                depth + 1
                            )) && crate::compat::cpp_try!(self.never_negative(
                                d.ops[1],
                                d.r#type,
                                depth + 1
                            )))
                    }
                    BinaryOp::Add | BinaryOp::Div => {
                        crate::compat::cpp_try!(self.never_negative(d.ops[0], d.r#type, depth + 1))
                            && crate::compat::cpp_try!(self.never_negative(
                                d.ops[1],
                                d.r#type,
                                depth + 1
                            ))
                    }
                    _ => false,
                },
                Opcode::Convert => {
                    d.sub == ConvertOp::UIToFP.0
                        || ((d.sub == ConvertOp::FPExt.0 || d.sub == ConvertOp::FPTrunc.0)
                            && crate::compat::cpp_try!(self.never_negative(
                                d.ops[0],
                                convert_source_type(d),
                                depth + 1
                            )))
                }
                Opcode::Select => {
                    crate::compat::cpp_try!(self.never_negative(d.ops[1], d.r#type, depth + 1))
                        && crate::compat::cpp_try!(self.never_negative(
                            d.ops[2],
                            d.r#type,
                            depth + 1
                        ))
                }
                Opcode::Copy => {
                    crate::compat::cpp_try!(self.never_negative(d.ops[0], d.r#type, depth + 1))
                }
                Opcode::Phi => {
                    let mut k = 1u32;
                    while k < d.extra_count {
                        let input = body.operands[d.extra_first.wrapping_add(k) as usize];
                        if input != x
                            && !crate::compat::cpp_try!(self.never_negative(
                                input,
                                d.r#type,
                                depth + 1
                            ))
                        {
                            return Ok(false);
                        }
                        k = k.wrapping_add(2);
                    }
                    true
                }
                _ => false,
            })
        }
    }

    fn tested_not_negative(&self, block: BlockId, x: Value) -> Result<bool, BadAlloc> {
        {
            let body = self.body();
            let cfg = &self.c.context().cfg;
            let mut d = block;
            let mut up = 0;
            while up < kSignDominators && d != kNoId {
                if cfg.pred_count(d) == 1 {
                    let p = cfg.pred.targets()[cfg.pred.offsets()[d as usize] as usize];
                    let br = &body.instructions[body.blocks[p as usize].last as usize];
                    if br.op == Opcode::Branch
                        && br.ops[0].is(ValueKind::Temp)
                        && br.ops[1] != br.ops[2]
                        && body.temps[br.ops[0].index as usize].def != kNoId
                    {
                        let cmp =
                            &body.instructions[body.temps[br.ops[0].index as usize].def as usize];
                        if cmp.op == Opcode::Compare && cmp.r#type.is_float() {
                            let taken = br.ops[1].index == d;
                            let mut pred = ComparePredicate(cmp.sub);
                            let k = if cmp.ops[0] == x {
                                Some(cmp.ops[1])
                            } else if cmp.ops[1] == x {
                                pred = swapped(pred);
                                Some(cmp.ops[0])
                            } else {
                                None
                            };
                            if let Some(k) = k {
                                let holds = if taken {
                                    pred == ComparePredicate::Ge || pred == ComparePredicate::Gt
                                } else {
                                    pred == ComparePredicate::Lt || pred == ComparePredicate::Le
                                };
                                if holds
                                    && crate::compat::cpp_try!(
                                        self.not_negative_literal(k, cmp.r#type)
                                    )
                                {
                                    return Ok(true);
                                }
                            }
                        }
                    }
                }
                up += 1;
                d = cfg.idom[d as usize];
            }
            Ok(false)
        }
    }

    fn operation(&self, call: &Instruction) -> GuardedMath {
        {
            let body = self.body();
            if call.op != Opcode::Call
                || call.flags & IF_SIGNATURE.0 != 0
                || !call.ops[0].is(ValueKind::Symbol)
                || call.result == kNoId
                || call.extra_count == 0
                || call.extra_count > 2
            {
                return GuardedMath::None;
            }
            let function = self.c.context().program().math_function(call.ops[0].index);
            if function != MathFunction::Sqrt && function != MathFunction::Pow {
                return GuardedMath::None;
            }
            let kind = call.r#type.kind();
            let x = body.operands[call.extra_first as usize];
            if (kind != TypeKind::F32 && kind != TypeKind::F64)
                || !x.is(ValueKind::Temp)
                || body.temps[x.index as usize].r#type != call.r#type
            {
                return GuardedMath::None;
            }
            if function == MathFunction::Sqrt {
                return if call.extra_count == 1 {
                    GuardedMath::Sqrt
                } else {
                    GuardedMath::None
                };
            }
            let mut exponent = 0.0;
            if call.extra_count == 2 && power_exponent(body, call, &mut exponent) {
                power_operation(exponent)
            } else {
                GuardedMath::None
            }
        }
    }

    fn emit(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        mut inst: Instruction,
        result: Type,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        inst.location = location;
        {
            let body = self.body_mut();
            let id = crate::compat::cpp_try!(append_instruction(body, inst));
            let temp = if result.is_void() {
                kNoId
            } else {
                crate::compat::cpp_try!(append_temp(body, result, id))
            };
            body.instructions[id as usize].result = temp;
            insert_after(body, block, *at, id);
            *at = id;
            Ok(Value::temp(temp))
        }
    }

    fn power_needs_libm(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        call: &Instruction,
        operation: GuardedMath,
    ) -> Result<Value, BadAlloc> {
        let kind = call.r#type.kind();
        let range = power_range(kind, operation);
        let word = Type::scalar(if kind == TypeKind::F32 {
            TypeKind::U32
        } else {
            TypeKind::I64
        });
        let mut cast = make_instruction(Opcode::Copy, word);
        {
            cast.ops[0] = (&self.body().operands)[call.extra_first as usize];
            let bits = crate::compat::cpp_try!(self.emit(block, at, cast, word, call.location));
            let mut mask = make_instruction(Opcode::Binary, word);
            mask.sub = BinaryOp::And.0;
            mask.ops[0] = bits;
            mask.ops[1] = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                integer_literal(range.mask as i64)
            ));
            let magnitude =
                crate::compat::cpp_try!(self.emit(block, at, mask, word, call.location));
            // An unsigned subtraction also excludes inputs below the lower bound.
            let mut offset = make_instruction(Opcode::Binary, word);
            offset.sub = BinaryOp::Sub.0;
            offset.ops[0] = magnitude;
            offset.ops[1] = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                integer_literal(range.low as i64)
            ));
            let distance =
                crate::compat::cpp_try!(self.emit(block, at, offset, word, call.location));
            let mut bad = make_instruction(Opcode::Compare, word);
            bad.sub = ComparePredicate::Uge.0;
            bad.ops[0] = distance;
            bad.ops[1] = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                integer_literal((range.high - range.low) as i64),
            ));
            self.emit(block, at, bad, Type::scalar(TypeKind::I64), call.location)
        }
    }

    // Keep the original result name on the join of the arithmetic and libm paths.
    fn guard(
        &mut self,
        block: BlockId,
        before: InstId,
        id: InstId,
        operation: GuardedMath,
        layout: &mut Vec<BlockId>,
        slow_blocks: &mut Vec<BlockId>,
    ) -> Result<BlockId, BadAlloc> {
        {
            let call = (&self.body().instructions)[id as usize];
            let r#type = call.r#type;
            let void_type = Type::scalar(TypeKind::Void);
            let rest = crate::compat::cpp_try!(append_block(self.body_mut(), BlockKind::Split));
            let slow = crate::compat::cpp_try!(append_block(self.body_mut(), BlockKind::Split));
            let square_root = operation == GuardedMath::Sqrt;
            let fast_block = if square_root {
                block
            } else {
                crate::compat::cpp_try!(append_block(self.body_mut(), BlockKind::Split))
            };

            let blocks = &mut self.c.lent_body_mut().blocks;
            blocks[rest as usize].first = call.next;
            blocks[rest as usize].last = blocks[block as usize].last;
            blocks[block as usize].last = before;
            if before == kNoId {
                blocks[block as usize].first = kNoId;
            } else {
                (&mut self.body_mut().instructions)[before as usize].next = kNoId;
            }

            let mut at = before;
            let mut fast_at = kNoId;
            let arithmetic =
                crate::compat::cpp_try!(math_arithmetic(self.body_mut(), &call, operation));
            let fast = crate::compat::cpp_try!(self.emit(
                fast_block,
                if square_root { &mut at } else { &mut fast_at },
                arithmetic,
                r#type,
                call.location,
            ));
            let bad = if square_root {
                let mut below = make_instruction(Opcode::Compare, r#type);
                below.sub = ComparePredicate::Lt.0;
                below.ops[0] = (&self.body().operands)[call.extra_first as usize];
                let zero =
                    crate::compat::cpp_try!(integer_value(self.body_mut(), integer_literal(0)));
                below.ops[1] = crate::compat::cpp_try!(phi_input(self.body_mut(), r#type, zero));
                crate::compat::cpp_try!(self.emit(
                    block,
                    &mut at,
                    below,
                    Type::scalar(TypeKind::I64),
                    call.location
                ))
            } else {
                crate::compat::cpp_try!(self.power_needs_libm(block, &mut at, &call, operation))
            };

            let mut branch = make_instruction(Opcode::Branch, void_type);
            if super::target_model_h::is_aarch64(self.c.context().program().target) {
                branch.sub = BranchPrediction::Unlikely.0;
            }
            branch.ops[0] = bad;
            branch.ops[1] = Value::block(slow);
            branch.ops[2] = Value::block(if square_root { rest } else { fast_block });
            crate::compat::cpp_try!(self.emit(block, &mut at, branch, void_type, call.location));

            let mut back = make_instruction(Opcode::Jump, void_type);
            back.ops[0] = Value::block(rest);
            let result = call.result;
            let slow_result = crate::compat::cpp_try!(append_temp(self.body_mut(), r#type, id));
            (&mut self.body_mut().instructions)[id as usize].next = kNoId;
            (&mut self.body_mut().instructions)[id as usize].result = slow_result;
            insert_after(self.body_mut(), slow, kNoId, id);
            let mut tail = id;
            crate::compat::cpp_try!(self.emit(slow, &mut tail, back, void_type, call.location));
            if !square_root {
                crate::compat::cpp_try!(self.emit(
                    fast_block,
                    &mut fast_at,
                    back,
                    void_type,
                    call.location
                ));
                crate::compat::cpp_try!(vector::push(layout, fast_block));
            }
            crate::compat::cpp_try!(vector::push(layout, rest));
            crate::compat::cpp_try!(vector::push(slow_blocks, slow));

            let pairs = [
                Value::block(fast_block),
                fast,
                Value::block(slow),
                Value::temp(slow_result),
            ];
            let mut phi = make_instruction(Opcode::Phi, r#type);
            let called = append_operands(self.body_mut(), &pairs, 4);
            phi.extra_first = crate::compat::cpp_try!(called);
            phi.extra_count = 4;
            phi.result = result;
            phi.location = call.location;

            let called = append_instruction(self.body_mut(), phi);
            let merge = crate::compat::cpp_try!(called);
            (&mut self.body_mut().temps)[result as usize].def = merge;
            insert_after(self.body_mut(), rest, kNoId, merge);
            Ok(rest)
        }
    }

    // Split each original block in one walk and transfer its outgoing phi
    // edges once, even when it contains several library calls.
    fn insert_guards(&mut self, sites: &[Site]) -> Result<(), BadAlloc> {
        let mut layout = Vec::new();
        let mut slow_blocks = Vec::new();
        crate::compat::cpp_try!(vector::reserve(
            &mut layout,
            self.body().layout.len() + 2 * sites.len()
        ));
        crate::compat::cpp_try!(vector::reserve(&mut slow_blocks, sites.len()));
        let mut next = 0;
        for k in 0..self.body().layout.len() {
            let original = self.body().layout[k];
            crate::compat::cpp_try!(vector::push(&mut layout, original));
            let mut block = original;
            let mut before = kNoId;
            let mut i = self.body().blocks[block as usize].first;
            while next < sites.len() && sites[next].block == original && i != kNoId {
                if i == sites[next].id {
                    let op = sites[next].op;
                    next += 1;
                    block = crate::compat::cpp_try!(self.guard(
                        block,
                        before,
                        i,
                        op,
                        &mut layout,
                        &mut slow_blocks
                    ));
                    before = kNoId;
                    i = self.body().blocks[block as usize].first;
                } else {
                    before = i;
                    i = self.body().instructions[i as usize].next;
                }
            }
            if block != original {
                let body = self.body_mut();
                let last = body.blocks[block as usize].last;
                rename_phi_successors(body, last, original, block);
            }
        }
        crate::compat::cpp_try!(vector::insert_copy(&mut layout, &slow_blocks));
        vector::swap(&mut self.body_mut().layout, &mut layout);
        Ok(())
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let mut sites = Vec::new();
        for k in 0..self.body().layout.len() {
            let block = self.body().layout[k];
            let mut i = self.body().blocks[block as usize].first;
            loop {
                let instructions = &self.body().instructions;
                let instructions = &instructions[..instructions.len().min(kNoId as usize)];
                let Some(call) = instructions.get(i as usize) else {
                    assert_eq!(i, kNoId, "invalid instruction link");
                    break;
                };
                let op = self.operation(call);
                if op == GuardedMath::None {
                    i = call.next;
                    continue;
                }
                {
                    if op == GuardedMath::Sqrt {
                        crate::compat::cpp_try!(self.c.ensure_cfg());
                        let call = self.body().instructions[i as usize];
                        let x = self.body().operands[call.extra_first as usize];
                        if crate::compat::cpp_try!(self.never_negative(x, call.r#type, 0))
                            || crate::compat::cpp_try!(self.tested_not_negative(block, x))
                        {
                            let body = self.body_mut();
                            let root = crate::compat::cpp_try!(math_arithmetic(body, &call, op));
                            let call = &mut body.instructions[i as usize];
                            call.op = root.op;
                            call.sub = root.sub;
                            call.ops[0] = x;
                            call.ops[1] = Value::none();
                            call.ops[2] = Value::none();
                            call.extra_first = 0;
                            call.extra_count = 0;
                            call.flags = 0;
                            changed = true;
                            i = call.next;
                            continue;
                        }
                    }
                    crate::compat::cpp_try!(vector::push(&mut sites, Site { block, id: i, op }));
                }
                i = self.body().instructions[i as usize].next;
            }
        }
        if !sites.is_empty() {
            crate::compat::cpp_try!(self.insert_guards(&sites));
            self.c.invalidate_cfg();
            self.c.invalidate_block_of();
            changed = true;
        }
        Ok(changed)
    }
}

pub static GUARD_LIBRARY_MATH_CALLS: PassFunction = PassFunction {
    run: guard_library_math_calls,
};
pub static COMBINE_SIN_COS: PassFunction = PassFunction {
    run: combine_sin_cos,
};

pub fn guard_library_math_calls(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = MathGuards::new(context);
    pass.run()
}

pub fn combine_sin_cos(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = SinCos::new(context);
    pass.run()
}

fn nonnegative(body: &FunctionBody, v: Value, depth: u32) -> bool {
    let mut c = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    if literal_constant(body, v, &mut c) {
        return c.kind == ValueKind::Float
            && (if c.float_kind == TypeKind::F32 {
                (c.bits.low >> 31) & 1
            } else {
                c.bits.low >> 63
            }) == 0;
    }
    let def = if depth != 0
        && v.is(ValueKind::Temp)
        && v.index >= body.parameter_count
        && body.temps[v.index as usize].def != kNoId
    {
        Some(&body.instructions[body.temps[v.index as usize].def as usize])
    } else {
        None
    };
    let Some(def) = def else {
        return false;
    };
    match def.op {
        Opcode::Binary => {
            let op = BinaryOp(def.sub);
            if op == BinaryOp::Mul && def.ops[0] == def.ops[1] {
                return true;
            }
            (op == BinaryOp::Add || op == BinaryOp::Mul || op == BinaryOp::Div)
                && nonnegative(body, def.ops[0], depth - 1)
                && nonnegative(body, def.ops[1], depth - 1)
        }
        Opcode::Unary => UnaryOp(def.sub) == UnaryOp::Sqrt,
        _ => false,
    }
}

// The owning instruction walk copies the call immediately before this demand.
pub fn simplify_math_call(
    context: &mut FunctionContext,
    block: BlockId,
    prev: &mut InstId,
    id: InstId,
    call: Instruction,
) -> Result<bool, BadAlloc> {
    {
        if context.level < 2
            || call.flags & IF_SIGNATURE.0 != 0
            || !call.ops[0].is(ValueKind::Symbol)
            || call.result == kNoId
            || call.extra_count == 0
            || call.extra_count > 2
        {
            return Ok(false);
        }
        let function = context.program().math_function(call.ops[0].index);
        if matches!(
            function,
            MathFunction::None | MathFunction::Sin | MathFunction::Cos
        ) {
            return Ok(false);
        }
        let body = &mut *context.body;
        let x = body.operands[call.extra_first as usize];
        let t = call.r#type;
        let kind = t.kind();
        let typed = if x.is(ValueKind::Temp) {
            body.temps[x.index as usize].r#type == t
        } else {
            function == MathFunction::Pow && x.is(ValueKind::Float)
        };
        if !typed || call.extra_count != if function == MathFunction::Pow { 2 } else { 1 } {
            return Ok(false);
        }
        let floating = kind == TypeKind::F32 || kind == TypeKind::F64;
        if if function == MathFunction::Abs {
            kind != TypeKind::I32 && kind != TypeKind::I64
        } else {
            !floating
        } {
            return Ok(false);
        }
        // The source lambda captures the body by reference; it takes the same
        // body explicitly so that the code between emissions can borrow it.
        let mut emit = {
            #[inline(always)]
            |body: &mut FunctionBody,
             mut inst: Instruction,
             result_type: Type|
             -> Result<Value, BadAlloc> {
                inst.location = call.location;
                let at = crate::compat::cpp_try!(append_instruction(body, inst));
                let result = crate::compat::cpp_try!(append_temp(body, result_type, at));
                body.instructions[at as usize].result = result;
                insert_after(body, block, *prev, at);
                *prev = at;
                Ok(Value::temp(body.instructions[at as usize].result))
            }
        };
        let mut last = make_instruction(Opcode::Copy, t);
        last.ops[0] = x;
        match function {
            MathFunction::Fabs => {
                let bits = Type::scalar(if kind == TypeKind::F64 {
                    TypeKind::I64
                } else {
                    TypeKind::I32
                });
                let mut copy = make_instruction(Opcode::Copy, bits);
                copy.ops[0] = x;
                let mut mask = make_instruction(Opcode::Binary, bits);
                mask.sub = BinaryOp::And.0;
                mask.ops[0] = crate::compat::cpp_try!(emit(body, copy, bits));
                mask.ops[1] = crate::compat::cpp_try!(integer_value(
                    body,
                    integer_literal(if kind == TypeKind::F64 {
                        0x7fffffffffffffff
                    } else {
                        0x7fffffff
                    }),
                ));
                last.ops[0] = crate::compat::cpp_try!(emit(body, mask, bits));
            }
            MathFunction::Abs => {
                let mut negate = make_instruction(Opcode::Unary, t);
                negate.sub = UnaryOp::Neg.0;
                negate.ops[0] = x;
                let negated = crate::compat::cpp_try!(emit(body, negate, t));
                let mut below = make_instruction(Opcode::Compare, t);
                below.sub = ComparePredicate::Lt.0;
                below.ops[0] = x;
                below.ops[1] = crate::compat::cpp_try!(integer_value(body, integer_literal(0),));
                last = make_instruction(Opcode::Select, t);
                last.ops[0] =
                    crate::compat::cpp_try!(emit(body, below, Type::scalar(TypeKind::I64)));
                last.ops[1] = negated;
                last.ops[2] = x;
            }
            MathFunction::Pow => {
                let mut exponent = 0.0;
                if !power_exponent(body, &call, &mut exponent) {
                    return Ok(false);
                }
                let operation = power_operation(exponent);
                if operation != GuardedMath::None {
                    if !power_literal_is_safe(body, x, kind, operation) {
                        return Ok(false);
                    }
                    last = crate::compat::cpp_try!(math_arithmetic(body, &call, operation));
                } else if exponent == 0.0 {
                    let one = crate::compat::cpp_try!(integer_value(body, integer_literal(1),));
                    last.ops[0] = crate::compat::cpp_try!(phi_input(body, t, one));
                } else if exponent != 1.0 {
                    return Ok(false);
                }
            }
            MathFunction::Sqrt => {
                if !nonnegative(body, x, 6) {
                    return Ok(false);
                }
                last = make_instruction(Opcode::Unary, t);
                last.sub = UnaryOp::Sqrt.0;
                last.ops[0] = x;
            }
            _ => return Ok(false),
        }
        let replaced = &mut body.instructions[id as usize];
        replaced.op = last.op;
        replaced.sub = last.sub;
        replaced.r#type = t;
        replaced.ops[0] = last.ops[0];
        replaced.ops[1] = last.ops[1];
        replaced.ops[2] = last.ops[2];
        replaced.extra_count = 0;
        replaced.extra_first = 0;
        replaced.flags = 0;
        Ok(true)
    }
}
