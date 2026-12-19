use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use crate::compat::{BadAlloc, sequence, vector};
use std::mem;

#[repr(C)]
#[derive(Clone, Copy)]
struct Pair {
    lo: Value,
    hi: Value,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct PhiHalves {
    phi: InstId,
    lo: InstId,
    hi: InstId,
}
struct WideIntegers<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    bits: u64,
    half: Type,
    whole: Type,
    halves: Vec<Pair>,
    kept: Vec<u8>,
    slot_lo: Vec<SlotId>,
    block: BlockId,
    prev: InstId,
    location: u32,
    sign_pairs: bool,
}
macro_rules! r {
    ($b:expr, $f:ident, $i:expr) => {
        (&(*$b).$f)[$i as usize]
    };
}
macro_rules! w {
    ($b:expr, $f:ident, $i:expr) => {
        (&mut (*$b).$f)[$i as usize]
    };
}
impl<'a, 'ctx> WideIntegers<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>, bits: u64) -> Self {
        Self {
            c: HeldFunction::new(context),
            bits,
            half: Type::scalar(if bits == 32 {
                TypeKind::I32
            } else {
                TypeKind::I64
            }),
            whole: Type::scalar(if bits == 32 {
                TypeKind::I64
            } else {
                TypeKind::I128
            }),
            halves: Vec::new(),
            kept: Vec::new(),
            slot_lo: Vec::new(),
            block: kNoId,
            prev: kNoId,
            location: 0,
            sign_pairs: false,
        }
    }
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        self.c.body_mut()
    }

    fn wide(&self, v: Value) -> bool {
        let body = self.body();
        if !v.is(ValueKind::Temp) || r!(body, temps, v.index).r#type != self.whole {
            return false;
        }
        let def = r!(body, temps, v.index).def;
        if self.bits == 64 || def == kNoId {
            return true;
        }
        let op = r!(body, instructions, def).op;
        !is_compare(op) && op != Opcode::AtomicCompareExchange
    }
    fn limb_mask(&self) -> u64 {
        if self.bits == 32 {
            u64::from(u32::MAX)
        } else {
            u64::MAX
        }
    }
    fn literal(&mut self, bits: u64) -> Result<Value, BadAlloc> {
        integer_value(
            self.c.lent_body_mut(),
            integer_literal(if self.bits == 32 {
                i64::from(bits as i32)
            } else {
                bits as i64
            }),
        )
    }
    fn touches(&self, inst: &Instruction) -> bool {
        if inst.r#type.kind() == self.whole.kind()
            || (inst.result != kNoId && self.wide(Value::temp(inst.result)))
        {
            return true;
        }
        let mut any = false;
        for_each_operand_const(self.body(), inst, |v| {
            any = any || self.wide(*v);
            Ok::<(), BadAlloc>(())
        })
        .unwrap();
        any
    }
    fn expandable(&self, inst: &Instruction) -> bool {
        let i128 = inst.r#type.kind() == self.whole.kind();
        match inst.op {
            Opcode::Phi | Opcode::Copy => i128,
            Opcode::Const => self.bits == 32 && i128,
            Opcode::Binary => match BinaryOp(inst.sub) {
                BinaryOp::And
                | BinaryOp::Or
                | BinaryOp::Xor
                | BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Shl
                | BinaryOp::Shr
                | BinaryOp::UShr => i128,
                BinaryOp::Mul => self.bits == 32 && i128,
                _ => false,
            },
            Opcode::Unary => {
                i128 && (UnaryOp(inst.sub) == UnaryOp::BitNot || UnaryOp(inst.sub) == UnaryOp::Neg)
            }
            Opcode::Convert => {
                let op = ConvertOp(inst.sub);
                let from = convert_source_type(inst);
                if i128 {
                    return (op == ConvertOp::ZExt || op == ConvertOp::SExt)
                        && from.is_integer()
                        && from.kind() != self.whole.kind();
                }
                op == ConvertOp::Trunc
                    && from.kind() == self.whole.kind()
                    && inst.r#type.is_integer()
            }
            Opcode::Compare => i128,
            Opcode::Select => i128 && !self.wide(inst.ops[0]),
            Opcode::Load | Opcode::Store => {
                i128 && (inst.flags & IF_VOLATILE.0 == 0 || self.bits == 32)
            }
            _ => false,
        }
    }
    fn literal_bits(&self, v: Value, bits: &mut u64) -> bool {
        if !v.is(ValueKind::Integer) {
            return false;
        }
        *bits = r!(self.body(), literals, v.index).low & self.limb_mask();
        true
    }
    fn pair(&mut self, v: Value) -> Result<Pair, BadAlloc> {
        if v.is(ValueKind::Integer) {
            let bits = r!(self.body(), literals, v.index);
            let lo = crate::compat::cpp_try!(self.literal(bits.low));
            let hi = crate::compat::cpp_try!(self.literal(if self.bits == 32 {
                bits.low >> 32
            } else {
                bits.high
            }));
            return Ok(Pair { lo, hi });
        }
        if self.bits == 32 && !self.wide(v) {
            return Ok(Pair {
                lo: v,
                hi: crate::compat::cpp_try!(self.literal(0)),
            });
        }
        Ok(self.halves[v.index as usize])
    }
    fn emit(&mut self, mut inst: Instruction, result: Type) -> Result<Value, BadAlloc> {
        inst.location = self.location;
        let b = self.c.lent_body_mut();
        let id = crate::compat::cpp_try!(append_instruction(b, inst));
        if !result.is_void() {
            let temp = crate::compat::cpp_try!(append_temp(b, result, id));
            w!(b, instructions, id).result = temp;
        }
        insert_after(b, self.block, self.prev, id);
        self.prev = id;
        Ok(if result.is_void() {
            Value::none()
        } else {
            Value::temp(r!(b, instructions, id).result)
        })
    }
    fn binary(&mut self, op: BinaryOp, a: Value, b: Value) -> Result<Value, BadAlloc> {
        let (mut x, mut y) = (0, 0);
        let ka = self.literal_bits(a, &mut x);
        let kb = self.literal_bits(b, &mut y);
        if ka && kb {
            match op {
                BinaryOp::And => return self.literal(x & y),
                BinaryOp::Or => return self.literal(x | y),
                BinaryOp::Xor => return self.literal(x ^ y),
                BinaryOp::Add => return self.literal(x.wrapping_add(y)),
                BinaryOp::Sub => return self.literal(x.wrapping_sub(y)),
                BinaryOp::Mul => return self.literal(x.wrapping_mul(y)),
                BinaryOp::Shl => return self.literal(if y < self.bits { x << y } else { 0 }),
                BinaryOp::UShr => return self.literal(if y < self.bits { x >> y } else { 0 }),
                BinaryOp::Shr => {
                    let signed = if self.bits == 32 {
                        i64::from(x as i32)
                    } else {
                        x as i64
                    };
                    return self
                        .literal((signed >> if y < self.bits { y } else { self.bits - 1 }) as u64);
                }
                _ => (),
            }
        }
        if op == BinaryOp::And && ((ka && x == 0) || (kb && y == 0)) {
            return self.literal(0);
        }
        if op == BinaryOp::And && kb && y == self.limb_mask() {
            return Ok(a);
        }
        if op == BinaryOp::And && ka && x == self.limb_mask() {
            return Ok(b);
        }
        if (op == BinaryOp::Or || op == BinaryOp::Xor || op == BinaryOp::Add) && ka && x == 0 {
            return Ok(b);
        }
        if (op == BinaryOp::Or
            || op == BinaryOp::Xor
            || op == BinaryOp::Add
            || op == BinaryOp::Sub
            || op == BinaryOp::Shl
            || op == BinaryOp::Shr
            || op == BinaryOp::UShr)
            && kb
            && y == 0
        {
            return Ok(a);
        }
        if op == BinaryOp::Mul && ((ka && x == 0) || (kb && y == 0)) {
            return self.literal(0);
        }
        if (op == BinaryOp::Shl || op == BinaryOp::UShr || op == BinaryOp::Shr) && ka && x == 0 {
            return self.literal(0);
        }
        let mut inst = make_instruction(Opcode::Binary, self.half);
        inst.sub = op.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        self.emit(inst, self.half)
    }
    fn compare(&mut self, pred: ComparePredicate, a: Value, b: Value) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Compare, self.half);
        inst.sub = pred.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        self.emit(inst, Type::scalar(TypeKind::I64))
    }
    fn select(&mut self, cond: Value, a: Value, b: Value) -> Result<Value, BadAlloc> {
        if a == b {
            return Ok(a);
        }
        let mut inst = make_instruction(Opcode::Select, self.half);
        inst.ops[0] = cond;
        inst.ops[1] = a;
        inst.ops[2] = b;
        self.emit(inst, self.half)
    }
    fn convert(
        &mut self,
        op: ConvertOp,
        to: Type,
        from: Type,
        v: Value,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Convert, to);
        inst.sub = op.0;
        inst.ops[0] = v;
        set_convert_source_type(&mut inst, from);
        self.emit(inst, to)
    }
    fn address_plus(&mut self, mut base: Value, offset: i64) -> Result<Value, BadAlloc> {
        if base.is(ValueKind::Slot) {
            let mut addr = make_instruction(Opcode::Addr, self.body().pointer_type());
            addr.ops[0] = base;
            base = crate::compat::cpp_try!(self.emit(addr, self.body().pointer_type()));
        }
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        index.sub = super::ir_symbol_model_h::IPK_FIELD.0;
        index.ops[0] = base;
        index.ops[1] = crate::compat::cpp_try!(self.literal(offset as u64));
        self.emit(index, self.body().pointer_type())
    }
    fn multiply_high(&mut self, a: Value, b: Value) -> Result<Value, BadAlloc> {
        let mut constant = 0;
        if (self.literal_bits(a, &mut constant) || self.literal_bits(b, &mut constant))
            && constant < 2
        {
            return self.literal(0);
        }
        let mask = crate::compat::cpp_try!(self.literal(0xffff));
        let shift = crate::compat::cpp_try!(self.literal(16));
        let al = crate::compat::cpp_try!(self.binary(BinaryOp::And, a, mask));
        let ah = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, a, shift));
        let bl = crate::compat::cpp_try!(self.binary(BinaryOp::And, b, mask));
        let bh = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, b, shift));
        let low = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, al, bl));
        let low_carry = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, low, shift));
        let left = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, ah, bl));
        let left_sum = crate::compat::cpp_try!(self.binary(BinaryOp::Add, left, low_carry));
        let left_carry = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, left_sum, shift));
        let left_low = crate::compat::cpp_try!(self.binary(BinaryOp::And, left_sum, mask));
        let right = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, al, bh));
        let right_sum = crate::compat::cpp_try!(self.binary(BinaryOp::Add, right, left_low));
        let right_carry = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, right_sum, shift));
        let carry = crate::compat::cpp_try!(self.binary(BinaryOp::Add, left_carry, right_carry));
        let high = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, ah, bh));
        self.binary(BinaryOp::Add, high, carry)
    }
    fn shift(&mut self, op: BinaryOp, a: Pair, count: Value) -> Result<Pair, BadAlloc> {
        let mut k = 0;
        if self.literal_bits(count, &mut k) {
            k &= 2 * self.bits - 1;
            if k == 0 {
                return Ok(a);
            }
            let zero = crate::compat::cpp_try!(self.literal(0));
            let by = crate::compat::cpp_try!(self.literal(k));
            let back = crate::compat::cpp_try!(self.literal(self.bits.wrapping_sub(k)));
            let over = crate::compat::cpp_try!(self.literal(k.saturating_sub(self.bits)));
            if op == BinaryOp::Shl {
                if k >= self.bits {
                    return Ok(Pair {
                        lo: zero,
                        hi: crate::compat::cpp_try!(self.binary(BinaryOp::Shl, a.lo, over,)),
                    });
                }
                let lo = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, a.lo, by));
                let up = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, a.hi, by));
                let crossed = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, a.lo, back));
                return Ok(Pair {
                    lo,
                    hi: crate::compat::cpp_try!(self.binary(BinaryOp::Or, up, crossed)),
                });
            }
            let fill = if op == BinaryOp::Shr {
                let six = crate::compat::cpp_try!(self.literal(self.bits - 1));
                crate::compat::cpp_try!(self.binary(BinaryOp::Shr, a.hi, six))
            } else {
                zero
            };
            if k >= self.bits {
                return Ok(Pair {
                    lo: crate::compat::cpp_try!(self.binary(op, a.hi, over)),
                    hi: fill,
                });
            }
            let down = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, a.lo, by));
            let crossed = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, a.hi, back));
            let lo = crate::compat::cpp_try!(self.binary(BinaryOp::Or, down, crossed));
            return Ok(Pair {
                lo,
                hi: crate::compat::cpp_try!(self.binary(op, a.hi, by)),
            });
        }
        let six = crate::compat::cpp_try!(self.literal(self.bits - 1));
        let sixty_four = crate::compat::cpp_try!(self.literal(self.bits));
        let zero = crate::compat::cpp_try!(self.literal(0));
        let one = crate::compat::cpp_try!(self.literal(1));
        let low = crate::compat::cpp_try!(self.binary(BinaryOp::And, count, six));
        let rest = crate::compat::cpp_try!(self.binary(BinaryOp::Xor, low, six));
        let half = crate::compat::cpp_try!(self.binary(BinaryOp::And, count, sixty_four));
        let big = crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, half, zero));
        if op == BinaryOp::Shl {
            let lo = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, a.lo, low));
            let halved = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, a.lo, one));
            let carried = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, halved, rest));
            let up = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, a.hi, low));
            let hi = crate::compat::cpp_try!(self.binary(BinaryOp::Or, up, carried));
            let new_lo = crate::compat::cpp_try!(self.select(big, zero, lo));
            return Ok(Pair {
                lo: new_lo,
                hi: crate::compat::cpp_try!(self.select(big, lo, hi)),
            });
        }
        let hi = crate::compat::cpp_try!(self.binary(op, a.hi, low));
        let doubled = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, a.hi, one));
        let carried = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, doubled, rest));
        let down = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, a.lo, low));
        let lo = crate::compat::cpp_try!(self.binary(BinaryOp::Or, down, carried));
        let fill = if op == BinaryOp::Shr {
            crate::compat::cpp_try!(self.binary(BinaryOp::Shr, a.hi, six))
        } else {
            zero
        };
        let new_lo = crate::compat::cpp_try!(self.select(big, hi, lo));
        Ok(Pair {
            lo: new_lo,
            hi: crate::compat::cpp_try!(self.select(big, fill, hi)),
        })
    }
    fn expand(
        &mut self,
        id: InstId,
        inst: &Instruction,
        phis: &mut Vec<PhiHalves>,
    ) -> Result<(), BadAlloc> {
        {
            let mut r = Pair {
                lo: Value::none(),
                hi: Value::none(),
            };
            match inst.op {
                Opcode::Phi => {
                    let phi = make_instruction(Opcode::Phi, self.half);
                    r.lo = crate::compat::cpp_try!(self.emit(phi, self.half));
                    let lo_id = self.prev;
                    r.hi = crate::compat::cpp_try!(self.emit(phi, self.half));
                    crate::compat::cpp_try!(vector::push(
                        phis,
                        PhiHalves {
                            phi: id,
                            lo: lo_id,
                            hi: self.prev,
                        },
                    ));
                }
                Opcode::Const | Opcode::Copy => r = crate::compat::cpp_try!(self.pair(inst.ops[0])),
                Opcode::Binary => {
                    let op = BinaryOp(inst.sub);
                    let a = crate::compat::cpp_try!(self.pair(inst.ops[0]));
                    if op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr {
                        let count = crate::compat::cpp_try!(self.pair(inst.ops[1])).lo;
                        r = crate::compat::cpp_try!(self.shift(op, a, count));
                    } else {
                        let other = crate::compat::cpp_try!(self.pair(inst.ops[1]));
                        if op == BinaryOp::Mul {
                            r.lo = crate::compat::cpp_try!(self.binary(op, a.lo, other.lo));
                            let left = crate::compat::cpp_try!(self.binary(op, a.lo, other.hi));
                            let right = crate::compat::cpp_try!(self.binary(op, a.hi, other.lo));
                            let cross =
                                crate::compat::cpp_try!(self.binary(BinaryOp::Add, left, right));
                            let high = crate::compat::cpp_try!(self.multiply_high(a.lo, other.lo));
                            r.hi = crate::compat::cpp_try!(self.binary(BinaryOp::Add, cross, high));
                        } else if op == BinaryOp::Add || op == BinaryOp::Sub {
                            r.lo = crate::compat::cpp_try!(self.binary(op, a.lo, other.lo));
                            let mut k = 0;
                            let carry = if self.literal_bits(other.lo, &mut k) && k == 0 {
                                crate::compat::cpp_try!(self.literal(0))
                            } else if op == BinaryOp::Add {
                                crate::compat::cpp_try!(self.compare(
                                    ComparePredicate::Ult,
                                    r.lo,
                                    a.lo,
                                ))
                            } else {
                                crate::compat::cpp_try!(self.compare(
                                    ComparePredicate::Ult,
                                    a.lo,
                                    other.lo,
                                ))
                            };
                            let high = crate::compat::cpp_try!(self.binary(op, a.hi, other.hi));
                            r.hi = crate::compat::cpp_try!(self.binary(op, high, carry));
                        } else {
                            r.lo = crate::compat::cpp_try!(self.binary(op, a.lo, other.lo));
                            r.hi = crate::compat::cpp_try!(self.binary(op, a.hi, other.hi));
                        }
                    }
                }
                Opcode::Unary => {
                    let a = crate::compat::cpp_try!(self.pair(inst.ops[0]));
                    if UnaryOp(inst.sub) == UnaryOp::BitNot {
                        let ones = crate::compat::cpp_try!(self.literal(u64::MAX));
                        r.lo = crate::compat::cpp_try!(self.binary(BinaryOp::Xor, a.lo, ones,));
                        r.hi = crate::compat::cpp_try!(self.binary(BinaryOp::Xor, a.hi, ones,));
                    } else {
                        let zero = crate::compat::cpp_try!(self.literal(0));
                        r.lo = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, zero, a.lo,));
                        let negated =
                            crate::compat::cpp_try!(self.binary(BinaryOp::Sub, zero, a.hi,));
                        let borrow =
                            crate::compat::cpp_try!(
                                self.compare(ComparePredicate::Ne, a.lo, zero,)
                            );
                        r.hi =
                            crate::compat::cpp_try!(self.binary(BinaryOp::Sub, negated, borrow,));
                    }
                }
                Opcode::Convert => {
                    let op = ConvertOp(inst.sub);
                    let from = convert_source_type(inst);
                    if op == ConvertOp::Trunc {
                        let lo = crate::compat::cpp_try!(self.pair(inst.ops[0])).lo;
                        let mut keep = make_instruction(
                            if inst.r#type.kind() == self.half.kind() {
                                Opcode::Copy
                            } else {
                                Opcode::Convert
                            },
                            inst.r#type,
                        );
                        keep.ops[0] = lo;
                        if keep.op == Opcode::Convert {
                            keep.sub = ConvertOp::Trunc.0;
                            set_convert_source_type(&mut keep, self.half);
                        }
                        keep.result = inst.result;
                        keep.next = inst.next;
                        keep.location = inst.location;
                        w!(self.body_mut(), instructions, id) = keep;
                        return Ok(());
                    }
                    let v = inst.ops[0];
                    if v.is(ValueKind::Integer) {
                        let mut bits = 0;
                        self.literal_bits(v, &mut bits);
                        let width = if from.kind() == TypeKind::I1 {
                            1
                        } else {
                            (8 * storage_bytes(from)) as u32
                        };
                        if width < 64 {
                            bits &= (1u64 << width) - 1;
                            if op == ConvertOp::SExt && ((bits >> (width - 1)) & 1) != 0 {
                                bits |= !((1u64 << width) - 1);
                            }
                        }
                        r.lo = crate::compat::cpp_try!(self.literal(bits));
                        r.hi = crate::compat::cpp_try!(self.literal(
                            if op == ConvertOp::SExt && (bits as i64) < 0 {
                                u64::MAX
                            } else {
                                0
                            },
                        ));
                    } else {
                        r.lo = if u64::from(integer_bits(from.kind())) == self.bits {
                            v
                        } else {
                            crate::compat::cpp_try!(self.convert(op, self.half, from, v))
                        };
                        r.hi = if op == ConvertOp::SExt {
                            let six = crate::compat::cpp_try!(self.literal(self.bits - 1));
                            crate::compat::cpp_try!(self.binary(BinaryOp::Shr, r.lo, six))
                        } else {
                            crate::compat::cpp_try!(self.literal(0))
                        };
                    }
                }
                Opcode::Compare => {
                    let pred = ComparePredicate(inst.sub);
                    let a = crate::compat::cpp_try!(self.pair(inst.ops[0]));
                    let other = crate::compat::cpp_try!(self.pair(inst.ops[1]));

                    let result = if pred == ComparePredicate::Eq || pred == ComparePredicate::Ne {
                        let low =
                            crate::compat::cpp_try!(self.binary(BinaryOp::Xor, a.lo, other.lo,));
                        let high =
                            crate::compat::cpp_try!(self.binary(BinaryOp::Xor, a.hi, other.hi,));
                        let diff = crate::compat::cpp_try!(self.binary(BinaryOp::Or, low, high));
                        let zero = crate::compat::cpp_try!(self.literal(0));
                        crate::compat::cpp_try!(self.compare(pred, diff, zero))
                    } else {
                        let (mut strict, mut low) = (pred, pred);
                        match pred {
                            ComparePredicate::Le => {
                                strict = ComparePredicate::Lt;
                                low = ComparePredicate::Ule;
                            }
                            ComparePredicate::Lt => low = ComparePredicate::Ult,
                            ComparePredicate::Ge => {
                                strict = ComparePredicate::Gt;
                                low = ComparePredicate::Uge;
                            }
                            ComparePredicate::Gt => low = ComparePredicate::Ugt,
                            ComparePredicate::Ule => strict = ComparePredicate::Ult,
                            ComparePredicate::Uge => strict = ComparePredicate::Ugt,
                            _ => (),
                        }
                        let same = crate::compat::cpp_try!(self.compare(
                            ComparePredicate::Eq,
                            a.hi,
                            other.hi,
                        ));
                        let high = crate::compat::cpp_try!(self.compare(strict, a.hi, other.hi));
                        let lower = crate::compat::cpp_try!(self.compare(low, a.lo, other.lo));
                        crate::compat::cpp_try!(self.select(same, lower, high))
                    };
                    let result_type = if self.bits == 32 {
                        self.half
                    } else {
                        r!(self.body(), temps, inst.result).r#type
                    };
                    let mut copy = make_instruction(Opcode::Copy, result_type);
                    w!(self.body_mut(), temps, inst.result).r#type = result_type;
                    copy.ops[0] = result;
                    copy.result = inst.result;
                    copy.next = inst.next;
                    copy.location = inst.location;
                    w!(self.body_mut(), instructions, id) = copy;
                    return Ok(());
                }
                Opcode::Select => {
                    let a = crate::compat::cpp_try!(self.pair(inst.ops[1]));
                    let other = crate::compat::cpp_try!(self.pair(inst.ops[2]));
                    r.lo = crate::compat::cpp_try!(self.select(inst.ops[0], a.lo, other.lo));
                    r.hi = crate::compat::cpp_try!(self.select(inst.ops[0], a.hi, other.hi));
                }
                Opcode::Load => {
                    let at = inst.ops[0];
                    let mut load = make_instruction(Opcode::Load, self.half);
                    if self.bits == 32 {
                        load.flags = inst.flags;
                    }
                    if at.is(ValueKind::Slot) && self.slot_lo[at.index as usize] != kNoId {
                        load.ops[0] = Value::slot(self.slot_lo[at.index as usize]);
                        r.lo = crate::compat::cpp_try!(self.emit(load, self.half));
                        load.ops[0] = Value::slot(self.slot_lo[at.index as usize].wrapping_add(1));
                        r.hi = crate::compat::cpp_try!(self.emit(load, self.half));
                    } else {
                        load.ops[0] = at;
                        r.lo = crate::compat::cpp_try!(self.emit(load, self.half));
                        load.ops[0] =
                            crate::compat::cpp_try!(self.address_plus(at, (self.bits / 8) as i64));
                        r.hi = crate::compat::cpp_try!(self.emit(load, self.half));
                    }
                }
                Opcode::Store => {
                    let v = crate::compat::cpp_try!(self.pair(inst.ops[0]));
                    let at = inst.ops[1];
                    let mut store = make_instruction(Opcode::Store, self.half);
                    store.flags = inst.flags;
                    if at.is(ValueKind::Slot) && self.slot_lo[at.index as usize] != kNoId {
                        store.ops[0] = v.lo;
                        store.ops[1] = Value::slot(self.slot_lo[at.index as usize]);
                        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
                        store.ops[0] = v.hi;
                        store.ops[1] = Value::slot(self.slot_lo[at.index as usize].wrapping_add(1));
                        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
                    } else {
                        store.ops[0] = v.lo;
                        store.ops[1] = at;
                        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
                        store.ops[0] = v.hi;
                        store.ops[1] =
                            crate::compat::cpp_try!(self.address_plus(at, (self.bits / 8) as i64));
                        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
                    }
                }
                _ => (),
            }
            if inst.result != kNoId {
                self.halves[inst.result as usize] = r;
            }
            Ok(())
        }
    }
    fn pair_slot(&mut self) -> Result<Value, BadAlloc> {
        {
            let slots = &mut self.body_mut().slots;
            let slot = slots.len() as SlotId;
            crate::compat::cpp_try!(vector::push(
                slots,
                Slot {
                    name: 0,
                    kind: SlotKind::Wide,
                    index: 0,
                    reserved: 0,
                    r#type: Type::object(8, 2),
                }
            ));
            Ok(Value::slot(slot))
        }
    }
    fn compose_words(&mut self, pair: Pair) -> Result<Value, BadAlloc> {
        let at = crate::compat::cpp_try!(self.pair_slot());
        let mut store = make_instruction(Opcode::Store, self.half);
        store.ops[0] = pair.lo;
        store.ops[1] = crate::compat::cpp_try!(self.address_plus(at, 0));
        let base = store.ops[1];
        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
        store.ops[0] = pair.hi;
        store.ops[1] = crate::compat::cpp_try!(self.address_plus(base, 4));
        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
        let mut load = make_instruction(Opcode::Load, self.whole);
        load.ops[0] = base;
        self.emit(load, self.whole)
    }
    fn split_words(&mut self, wide: Value) -> Result<Pair, BadAlloc> {
        let at = crate::compat::cpp_try!(self.pair_slot());
        let base = crate::compat::cpp_try!(self.address_plus(at, 0));
        let mut store = make_instruction(Opcode::Store, self.whole);
        store.ops[0] = wide;
        store.ops[1] = base;
        crate::compat::cpp_try!(self.emit(store, Type::scalar(TypeKind::Void)));
        let mut load = make_instruction(Opcode::Load, self.half);
        load.ops[0] = base;
        let lo = crate::compat::cpp_try!(self.emit(load, self.half));
        load.ops[0] = crate::compat::cpp_try!(self.address_plus(base, 4));
        Ok(Pair {
            lo,
            hi: crate::compat::cpp_try!(self.emit(load, self.half)),
        })
    }
    fn bridge(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        {
            let compose = |this: &mut Self, v: Value| -> Result<Value, BadAlloc> {
                if !this.wide(v) || this.kept[v.index as usize] != 0 {
                    return Ok(v);
                }
                let p = this.halves[v.index as usize];
                if this.bits == 32 {
                    return this.compose_words(p);
                }
                if p.hi.is(ValueKind::Integer)
                    && r!(this.body(), literals, p.hi.index).low == 0
                    && r!(this.body(), literals, p.hi.index).high == 0
                {
                    return this.convert(ConvertOp::ZExt, this.whole, this.half, p.lo);
                }
                if p.hi.is(ValueKind::Temp) && r!(this.body(), temps, p.hi.index).def != kNoId {
                    // Snapshot the defining instruction before convert can grow
                    // instruction storage; no interior reference spans emission.
                    let sign = r!(
                        this.c.lent_body(),
                        instructions,
                        r!(this.body(), temps, p.hi.index).def
                    );
                    // A sign-extended whole is built in memory by the x86-64
                    // selector; as two halves it stays in a register pair.
                    if !this.sign_pairs
                        && sign.op == Opcode::Binary
                        && BinaryOp(sign.sub) == BinaryOp::Shr
                        && sign.ops[0] == p.lo
                        && sign.ops[1].is(ValueKind::Integer)
                        && r!(this.body(), literals, sign.ops[1].index).low == this.bits - 1
                    {
                        return this.convert(ConvertOp::SExt, this.whole, this.half, p.lo);
                    }
                }
                let lo = crate::compat::cpp_try!(this.convert(
                    ConvertOp::ZExt,
                    this.whole,
                    this.half,
                    p.lo,
                ));
                let hi = crate::compat::cpp_try!(this.convert(
                    ConvertOp::ZExt,
                    this.whole,
                    this.half,
                    p.hi,
                ));
                let mut up = make_instruction(Opcode::Binary, this.whole);
                up.sub = BinaryOp::Shl.0;
                up.ops[0] = hi;
                up.ops[1] = crate::compat::cpp_try!(this.literal(this.bits));
                let mut join = make_instruction(Opcode::Binary, this.whole);
                join.sub = BinaryOp::Or.0;
                join.ops[0] = crate::compat::cpp_try!(this.emit(up, this.whole));
                join.ops[1] = lo;
                this.emit(join, this.whole)
            };
            let mut rewritten = r!(self.body(), instructions, id);
            if self.bits == 32 {
                if rewritten.op == Opcode::Index && self.wide(rewritten.ops[1]) {
                    rewritten.ops[1] = crate::compat::cpp_try!(self.pair(rewritten.ops[1])).lo;
                }
                if (rewritten.op == Opcode::Branch || rewritten.op == Opcode::Select)
                    && self.wide(rewritten.ops[0])
                {
                    let value = crate::compat::cpp_try!(self.pair(rewritten.ops[0]));
                    let combined =
                        crate::compat::cpp_try!(self.binary(BinaryOp::Or, value.lo, value.hi));
                    let zero = crate::compat::cpp_try!(self.literal(0));
                    rewritten.ops[0] =
                        crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, combined, zero));
                }
            }
            for k in 0..3 {
                rewritten.ops[k] = crate::compat::cpp_try!(compose(self, rewritten.ops[k]));
            }
            let mut k = 0u32;
            while k < rewritten.extra_count {
                let at = rewritten.extra_first.wrapping_add(k);
                let value = r!(self.body(), operands, at);
                let value = crate::compat::cpp_try!(compose(self, value));
                w!(self.body_mut(), operands, at) = value;
                k = k.wrapping_add(1);
            }
            w!(self.body_mut(), instructions, id) = rewritten;
            let inst = r!(self.body(), instructions, id);
            if inst.result == kNoId || !self.wide(Value::temp(inst.result)) {
                return Ok(false);
            }
            let r = Value::temp(inst.result);
            self.kept[inst.result as usize] = 1;
            self.prev = id;
            if self.bits == 32 {
                self.halves[r.index as usize] = crate::compat::cpp_try!(self.split_words(r));
                return Ok(true);
            }
            let lo =
                crate::compat::cpp_try!(self.convert(ConvertOp::Trunc, self.half, self.whole, r));
            let mut down = make_instruction(Opcode::Binary, self.whole);
            down.sub = BinaryOp::UShr.0;
            down.ops[0] = r;
            down.ops[1] = crate::compat::cpp_try!(self.literal(self.bits));
            let value = crate::compat::cpp_try!(self.emit(down, self.whole));
            let hi = crate::compat::cpp_try!(self.convert(
                ConvertOp::Trunc,
                self.half,
                self.whole,
                value,
            ));
            self.halves[r.index as usize] = Pair { lo, hi };
            Ok(true)
        }
    }
    fn split_slots(&mut self) -> Result<(), BadAlloc> {
        {
            let b = self.c.lent_body_mut();
            let slots = b.slots.len() as u32;
            let mut whole = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut whole, slots as usize, 0u8));
            for s in 0..slots {
                whole[s as usize] = u8::from(r!(b, slots, s).r#type.kind() == self.whole.kind());
            }
            for bi in 0..b.layout.len() {
                let block = r!(b, layout, bi);
                let mut i = r!(b, blocks, block).first;
                while i != kNoId {
                    let inst = r!(b, instructions, i);
                    let mut position = 0u32;
                    crate::compat::cpp_try!(for_each_operand_const(b, &inst, |v| {
                        let at = position;
                        position = position.wrapping_add(1);
                        if !v.is(ValueKind::Slot) {
                            return Ok::<(), BadAlloc>(());
                        }
                        let access = ((inst.op == Opcode::Load && at == 0)
                            || (inst.op == Opcode::Store && at == 1))
                            && inst.r#type.kind() == self.whole.kind()
                            && inst.flags & IF_VOLATILE.0 == 0;
                        if !access {
                            whole[v.index as usize] = 0;
                        }
                        Ok(())
                    }));
                    i = r!(b, instructions, i).next;
                }
            }
            crate::compat::cpp_try!(vector::assign(&mut self.slot_lo, slots as usize, kNoId,));
            for s in 0..slots {
                if whole[s as usize] != 0 {
                    self.slot_lo[s as usize] = b.slots.len() as SlotId;
                    crate::compat::cpp_try!(vector::push(
                        &mut b.slots,
                        Slot {
                            name: 0,
                            kind: SlotKind::Wide,
                            index: 0,
                            reserved: 0,
                            r#type: self.half,
                        },
                    ));
                    crate::compat::cpp_try!(vector::push(
                        &mut b.slots,
                        Slot {
                            name: 0,
                            kind: SlotKind::Wide,
                            index: 0,
                            reserved: 0,
                            r#type: self.half,
                        },
                    ));
                }
            }
            Ok(())
        }
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            let mut any = false;
            let mut t = 0;
            while (t as usize) < self.body().temps.len() && !any {
                any = self.wide(Value::temp(t));
                t += 1;
            }
            if !any {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.ensure_cfg_light());
            crate::compat::cpp_try!(self.split_slots());
            let temps = self.body().temps.len() as u32;
            crate::compat::cpp_try!(vector::assign(
                &mut self.halves,
                temps as usize,
                Pair {
                    lo: Value::none(),
                    hi: Value::none(),
                },
            ));
            crate::compat::cpp_try!(vector::assign(&mut self.kept, temps as usize, 0u8));
            let first_new = self.body().instructions.len() as InstId;
            let entry = r!(self.body(), layout, 0);
            self.block = entry;
            self.prev = kNoId;
            for t in 0..temps {
                if self.wide(Value::temp(t))
                    && (t < self.body().parameter_count || r!(self.body(), temps, t).def == kNoId)
                {
                    let r = Value::temp(t);
                    self.kept[t as usize] = 1;
                    if self.bits == 32 {
                        self.halves[t as usize] = crate::compat::cpp_try!(self.split_words(r));
                        continue;
                    }
                    let lo = crate::compat::cpp_try!(self.convert(
                        ConvertOp::Trunc,
                        self.half,
                        self.whole,
                        r,
                    ));
                    let mut down = make_instruction(Opcode::Binary, self.whole);
                    down.sub = BinaryOp::UShr.0;
                    down.ops[0] = r;
                    down.ops[1] = crate::compat::cpp_try!(self.literal(self.bits));
                    let value = crate::compat::cpp_try!(self.emit(down, self.whole));
                    let hi = crate::compat::cpp_try!(self.convert(
                        ConvertOp::Trunc,
                        self.half,
                        self.whole,
                        value,
                    ));
                    self.halves[t as usize] = Pair { lo, hi };
                }
            }
            let mut phis = Vec::new();
            let mut order = crate::compat::cpp_try!(sequence::copy(self.c.rpo()));
            let mut listed = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut listed, self.body().blocks.len(), 0u8));
            for &block in &order {
                listed[block as usize] = 1;
            }
            for bi in 0..self.body().layout.len() {
                let block = r!(self.body(), layout, bi);
                if listed[block as usize] == 0 {
                    crate::compat::cpp_try!(vector::push(&mut order, block));
                }
            }
            for block in order.iter().copied() {
                self.block = block;
                let mut prev = kNoId;
                let mut i = r!(self.body(), blocks, block).first;
                while i != kNoId {
                    let inst = r!(self.body(), instructions, i);
                    let next = inst.next;
                    if i >= first_new || !self.touches(&inst) {
                        prev = i;
                        i = next;
                        continue;
                    }
                    self.location = inst.location;
                    self.prev = prev;
                    if self.expandable(&inst) {
                        crate::compat::cpp_try!(self.expand(i, &inst, &mut phis));
                        let in_place = (inst.op == Opcode::Convert
                            && ConvertOp(inst.sub) == ConvertOp::Trunc)
                            || inst.op == Opcode::Compare;
                        if in_place {
                            prev = i;
                        } else {
                            unlink_after(self.c.lent_body_mut(), block, self.prev, i);
                            prev = self.prev;
                        }
                    } else {
                        prev = if crate::compat::cpp_try!(self.bridge(i)) {
                            self.prev
                        } else {
                            i
                        };
                    }
                    i = next;
                }
            }
            for p in &phis {
                let phi = r!(self.body(), instructions, p.phi);
                let mut lo = Vec::new();
                let mut hi = Vec::new();
                let mut k = 0u32;
                while k < phi.extra_count {
                    let pred = r!(self.body(), operands, phi.extra_first.wrapping_add(k));
                    let value = r!(
                        self.c.lent_body(),
                        operands,
                        phi.extra_first.wrapping_add(k).wrapping_add(1)
                    );
                    let v = crate::compat::cpp_try!(self.pair(value));
                    crate::compat::cpp_try!(vector::push(&mut lo, pred));
                    crate::compat::cpp_try!(vector::push(&mut lo, v.lo));
                    crate::compat::cpp_try!(vector::push(&mut hi, pred));
                    crate::compat::cpp_try!(vector::push(&mut hi, v.hi));
                    k = k.wrapping_add(2);
                }
                let called = append_operands(self.body_mut(), &lo, lo.len() as u32);
                let first = crate::compat::cpp_try!(called);
                w!(self.body_mut(), instructions, p.lo).extra_first = first;
                w!(self.body_mut(), instructions, p.lo).extra_count = lo.len() as u32;
                let called = append_operands(self.body_mut(), &hi, hi.len() as u32);
                let first = crate::compat::cpp_try!(called);
                w!(self.body_mut(), instructions, p.hi).extra_first = first;
                w!(self.body_mut(), instructions, p.hi).extra_count = hi.len() as u32;
            }
            Ok(true)
        }
    }
}
impl Drop for WideIntegers<'_, '_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.slot_lo));
        drop(mem::take(&mut self.kept));
        drop(mem::take(&mut self.halves));
    }
}
pub static EXPAND_WIDE_INTEGERS: PassFunction = PassFunction {
    run: expand_wide_integers,
};
pub fn expand_wide_integers(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if context.level < 2 {
        return Ok(false);
    }
    let mut pass = WideIntegers::new(context, 64);
    pass.run()
}
pub static EXPAND_WIDE_INTEGERS_O3: PassFunction = PassFunction {
    run: expand_wide_integers_o3,
};
/// The -O3 pass for the x86-64 selector: a sign-extended whole keeps its two
/// halves (the low word and its sign) instead of one wide conversion.
pub fn expand_wide_integers_o3(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if context.level < 2 {
        return Ok(false);
    }
    let mut pass = WideIntegers::new(context, 64);
    pass.sign_pairs = true;
    pass.run()
}

/// Run the i386 pass while keeping its scratch live across the caller's
/// compaction demand, as in the original function.
pub(super) fn legalize_i386_in_context(context: &mut FunctionContext<'_>) -> Result<(), BadAlloc> {
    let changed = {
        let mut pass = WideIntegers::new(context, 32);
        crate::compat::cpp_try!(pass.run())
    };
    if changed {
        crate::compat::cpp_try!(context.compact_body());
    }
    Ok(())
}
