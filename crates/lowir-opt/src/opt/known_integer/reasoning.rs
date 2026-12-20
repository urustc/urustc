use super::lowir_instruction_h::Instruction;
use super::{
    lowir_instruction_h::{Literal, Value, convert_source_type, kNoId},
    lowir_model_h::is_floating_conversion,
    lowir_program_h::FunctionBody,
    lowir_types_h::{BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, ValueKind, integer_bits},
    scalar_fold_h::{fold_binary, integer_constant, normalize_integer},
};
use crate::compat::{BadAlloc, u32_map::UnorderedU32Map};

fn mask(width: u32) -> u64 {
    if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct KnownBits {
    zero: u64,
    one: u64,
}

impl KnownBits {
    fn new(zero: u64, one: u64) -> Self {
        Self { zero, one }
    }

    fn complete(self, width_mask: u64) -> bool {
        ((self.zero | self.one) & width_mask) == width_mask
    }

    fn narrowed(self, width_mask: u64) -> Self {
        Self::new(self.zero & width_mask, self.one & width_mask)
    }

    fn meet(self, other: Self) -> Self {
        Self::new(self.zero & other.zero, self.one & other.one)
    }
}

struct IntegerFacts<'body> {
    body_: &'body FunctionBody,
    facts_: UnorderedU32Map<KnownBits>,
    remaining_: u32,
}

impl<'body> IntegerFacts<'body> {
    fn new(body: &'body FunctionBody) -> Self {
        Self {
            body_: body,
            facts_: UnorderedU32Map::new(),
            remaining_: 256,
        }
    }

    fn get(&mut self, value: Value, ty: Type) -> Result<KnownBits, BadAlloc> {
        let width = integer_bits(ty.kind());
        if width == 0 || width > 64 {
            return Ok(KnownBits::default());
        }
        let width_mask = mask(width);
        if value.kind == ValueKind::Integer {
            let bits = self.body_.literals[value.index as usize].low;
            return Ok(KnownBits::new(!bits, bits).narrowed(width_mask));
        }
        if value.kind != ValueKind::Temp || self.body_.temps[value.index as usize].def == kNoId {
            return Ok(KnownBits::default());
        }
        if let Some(existing) = self.facts_.find(&value.index) {
            return Ok(existing.narrowed(width_mask));
        }
        if self.remaining_ == 0 {
            return Ok(KnownBits::default());
        }
        self.remaining_ -= 1;
        self.facts_.emplace(value.index, KnownBits::default())?;
        let temp = &self.body_.temps[value.index as usize];
        let actual_width = integer_bits(temp.r#type.kind());
        if actual_width == 0 || actual_width > 64 {
            return Ok(KnownBits::default());
        }
        let result = self
            .infer_instruction(&self.body_.instructions[temp.def as usize], actual_width)?
            .narrowed(mask(actual_width));
        *self.facts_.find_mut(&value.index).unwrap() = result;
        Ok(result.narrowed(width_mask))
    }

    fn binary(&mut self, inst: &Instruction, width: u32) -> Result<KnownBits, BadAlloc> {
        let a = self.get(inst.ops[0], inst.r#type)?;
        let b = self.get(inst.ops[1], inst.r#type)?;
        let op = BinaryOp(inst.sub);
        let width_mask = mask(width);
        if a.complete(width_mask) && b.complete(width_mask) {
            let lhs = integer_constant(
                inst.r#type,
                Literal {
                    low: a.one,
                    high: 0,
                },
            );
            let rhs = integer_constant(
                inst.r#type,
                Literal {
                    low: b.one,
                    high: 0,
                },
            );
            let mut result = lhs;
            if fold_binary(op, inst.r#type, &lhs, &rhs, &mut result)? {
                return Ok(KnownBits::new(!result.bits.low, result.bits.low));
            }
        }
        Ok(match op {
            BinaryOp::Add => {
                let low = a.one.wrapping_add(b.one);
                let max_a = width_mask & !a.zero;
                let max_b = width_mask & !b.zero;
                if max_b > width_mask - max_a {
                    return Ok(KnownBits::default());
                }
                let differing = low ^ (max_a + max_b);
                let unknown = if differing == 0 {
                    0
                } else {
                    mask(64 - differing.leading_zeros())
                };
                KnownBits::new(!low & !unknown, low & !unknown)
            }
            BinaryOp::And => KnownBits::new(a.zero | b.zero, a.one & b.one),
            BinaryOp::Or => KnownBits::new(a.zero & b.zero, a.one | b.one),
            BinaryOp::Xor => KnownBits::new(
                (a.zero & b.zero) | (a.one & b.one),
                (a.zero & b.one) | (a.one & b.zero),
            ),
            BinaryOp::Shl => {
                if b.complete(width_mask) && b.one < u64::from(width) {
                    return Ok(KnownBits::new(
                        (a.zero << b.one) | mask(b.one as u32),
                        a.one << b.one,
                    ));
                }
                KnownBits::default()
            }
            BinaryOp::UShr => {
                if b.complete(width_mask) && b.one < u64::from(width) {
                    return Ok(KnownBits::new(
                        (a.zero >> b.one) | (width_mask ^ mask(width - b.one as u32)),
                        a.one >> b.one,
                    ));
                }
                KnownBits::default()
            }
            _ => KnownBits::default(),
        })
    }

    fn infer_instruction(&mut self, inst: &Instruction, width: u32) -> Result<KnownBits, BadAlloc> {
        Ok(match inst.op {
            Opcode::Compare => KnownBits::new(!1, 0),
            Opcode::Const | Opcode::Copy => self.get(inst.ops[0], inst.r#type)?,
            Opcode::Phi => {
                let mut result = KnownBits::new(u64::MAX, u64::MAX);
                for offset in (1..inst.extra_count).step_by(2) {
                    if self.remaining_ == 0 {
                        return Ok(KnownBits::default());
                    }
                    self.remaining_ -= 1;
                    result = result.meet(self.get(
                        self.body_.operands[(inst.extra_first + offset) as usize],
                        inst.r#type,
                    )?);
                    if (result.zero | result.one) == 0 {
                        break;
                    }
                }
                if inst.extra_count == 0 {
                    KnownBits::default()
                } else {
                    result
                }
            }
            Opcode::Select => self
                .get(inst.ops[1], inst.r#type)?
                .meet(self.get(inst.ops[2], inst.r#type)?),
            Opcode::Binary => self.binary(inst, width)?,
            Opcode::Convert => {
                let from = convert_source_type(inst);
                let from_width = integer_bits(from.kind());
                let op = ConvertOp(inst.sub);
                if from_width == 0 || from_width > 64 || is_floating_conversion(op) {
                    return Ok(KnownBits::default());
                }
                let mut bits = self.get(inst.ops[0], from)?;
                let sign = 1u64 << (from_width - 1);
                let upper = !mask(from_width);
                if op == ConvertOp::ZExt || (op == ConvertOp::SExt && (bits.zero & sign) != 0) {
                    bits.zero |= upper;
                }
                if op == ConvertOp::SExt && (bits.one & sign) != 0 {
                    bits.one |= upper;
                }
                bits
            }
            _ => KnownBits::default(),
        })
    }
}

pub fn known_integer(
    body: &FunctionBody,
    value: Value,
    ty: Type,
    result: &mut Literal,
) -> Result<bool, BadAlloc> {
    let width = integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return Ok(false);
    }
    let bits = IntegerFacts::new(body).get(value, ty)?;
    if !bits.complete(mask(width)) {
        return Ok(false);
    }
    *result = normalize_integer(
        ty,
        Literal {
            low: bits.one,
            high: 0,
        },
    );
    Ok(true)
}

pub fn known_integer_differs(
    body: &FunctionBody,
    value: Value,
    ty: Type,
    literal: Literal,
) -> Result<bool, BadAlloc> {
    let bits = IntegerFacts::new(body).get(value, ty)?;
    Ok(((bits.zero & literal.low) | (bits.one & !literal.low)) != 0)
}

pub fn known_integer_compare(
    body: &FunctionBody,
    value: Value,
    ty: Type,
    pred: ComparePredicate,
    literal: Literal,
) -> Result<Option<bool>, BadAlloc> {
    let width = integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return Ok(None);
    }
    let width_mask = mask(width);
    let val = literal.low & width_mask;
    let bits = IntegerFacts::new(body).get(value, ty)?;
    let min_u = bits.one & width_mask;
    let max_u = width_mask & !bits.zero;
    Ok(match pred {
        ComparePredicate::Eq | ComparePredicate::Ne => {
            if ((bits.zero & val) | (bits.one & !val)) != 0 {
                Some(pred == ComparePredicate::Ne)
            } else if bits.complete(width_mask) {
                Some(pred == ComparePredicate::Eq)
            } else {
                None
            }
        }
        ComparePredicate::Ult => {
            if max_u < val {
                Some(true)
            } else if min_u >= val {
                Some(false)
            } else {
                None
            }
        }
        ComparePredicate::Ule => {
            if max_u <= val {
                Some(true)
            } else if min_u > val {
                Some(false)
            } else {
                None
            }
        }
        ComparePredicate::Ugt => {
            if min_u > val {
                Some(true)
            } else if max_u <= val {
                Some(false)
            } else {
                None
            }
        }
        ComparePredicate::Uge => {
            if min_u >= val {
                Some(true)
            } else if max_u < val {
                Some(false)
            } else {
                None
            }
        }
        _ => None,
    })
}
