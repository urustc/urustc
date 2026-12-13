//! Translation of dev/src/preprocess/expr/pp_arithmetic.cpp.

use super::pp_arithmetic_h::{PPOperator, PPValue};

// Signed values are handled through their bit patterns, as in the source.
const kSignBit: u64 = 1u64 << 63;

fn IsNegative(value: PPValue) -> bool {
    !value.is_unsigned && (value.bits & kSignBit) != 0
}

fn Magnitude(bits: u64) -> u64 {
    if (bits & kSignBit) != 0 {
        0u64.wrapping_sub(bits)
    } else {
        bits
    }
}

fn Boolean(value: bool) -> PPValue {
    PPValue {
        bits: if value { 1 } else { 0 },
        is_unsigned: false,
    }
}

fn IsLess(left: u64, right: u64, is_unsigned: bool) -> bool {
    if is_unsigned {
        left < right
    } else {
        (left ^ kSignBit) < (right ^ kSignBit)
    }
}

fn SignedProductFits(left: u64, right: u64) -> bool {
    let a = Magnitude(left);
    let b = Magnitude(right);
    // A negative product may reach -2^63.
    let limit = if ((left ^ right) & kSignBit) != 0 {
        kSignBit
    } else {
        kSignBit - 1
    };
    a == 0 || b <= limit / a
}

fn Divide(op: PPOperator, left: u64, right: u64, is_unsigned: bool, result: &mut u64) -> bool {
    *result = 0;
    if right == 0 {
        return false;
    }
    if is_unsigned {
        *result = if op == PPOperator::Divide {
            left / right
        } else {
            left % right
        };
        return true;
    }
    // The minimum divided by -1 has no signed quotient or remainder.
    if left == kSignBit && right == !0u64 {
        return false;
    }
    let a = Magnitude(left);
    let b = Magnitude(right);
    if op == PPOperator::Divide {
        let quotient = a / b;
        *result = if ((left ^ right) & kSignBit) != 0 {
            0u64.wrapping_sub(quotient)
        } else {
            quotient
        };
    } else {
        let remainder = a % b;
        *result = if (left & kSignBit) != 0 {
            0u64.wrapping_sub(remainder)
        } else {
            remainder
        };
    }
    true
}

fn Shift(op: PPOperator, left: PPValue, right: PPValue, result: &mut PPValue) -> bool {
    *result = PPValue {
        bits: 0,
        is_unsigned: left.is_unsigned,
    };
    if IsNegative(right) || right.bits >= 64 {
        return false;
    }
    let count = right.bits as u32;
    if op == PPOperator::ShiftLeft {
        result.bits = left.bits << count;
    } else if IsNegative(left) {
        result.bits = !(!left.bits >> count);
    } else {
        result.bits = left.bits >> count;
    }
    true
}

pub fn PPOperatorPrecedence(op: PPOperator) -> u32 {
    match op {
        PPOperator::Plus | PPOperator::Minus | PPOperator::LogicalNot | PPOperator::Complement => {
            11
        }
        PPOperator::Multiply | PPOperator::Divide | PPOperator::Modulo => 10,
        PPOperator::Add | PPOperator::Subtract => 9,
        PPOperator::ShiftLeft | PPOperator::ShiftRight => 8,
        PPOperator::Less
        | PPOperator::Greater
        | PPOperator::LessEqual
        | PPOperator::GreaterEqual => 7,
        PPOperator::Equal | PPOperator::NotEqual => 6,
        PPOperator::BitAnd => 5,
        PPOperator::BitXor => 4,
        PPOperator::BitOr => 3,
        PPOperator::LogicalAnd => 2,
        PPOperator::LogicalOr => 1,
        _ => 0,
    }
}

pub fn ApplyPPUnary(op: PPOperator, operand: PPValue, result: &mut PPValue) -> bool {
    *result = operand;
    match op {
        PPOperator::Minus => {
            result.bits = 0u64.wrapping_sub(operand.bits);
            operand.is_unsigned || operand.bits != kSignBit
        }
        PPOperator::LogicalNot => {
            *result = Boolean(operand.bits == 0);
            true
        }
        PPOperator::Complement => {
            result.bits = !operand.bits;
            true
        }
        PPOperator::Plus => true,
        _ => false,
    }
}

pub fn ApplyPPBinary(op: PPOperator, left: PPValue, right: PPValue, result: &mut PPValue) -> bool {
    let l = left.bits;
    let r = right.bits;
    let is_unsigned = left.is_unsigned || right.is_unsigned;
    *result = PPValue {
        bits: 0,
        is_unsigned,
    };
    match op {
        PPOperator::Multiply => {
            result.bits = l.wrapping_mul(r);
            is_unsigned || SignedProductFits(l, r)
        }
        PPOperator::Divide | PPOperator::Modulo => Divide(op, l, r, is_unsigned, &mut result.bits),
        PPOperator::Add => {
            result.bits = l.wrapping_add(r);
            // Both operands have the sign the sum lacks on signed overflow.
            is_unsigned || ((l ^ result.bits) & (r ^ result.bits) & kSignBit) == 0
        }
        PPOperator::Subtract => {
            result.bits = l.wrapping_sub(r);
            // Differing operand signs; the difference lacks the minuend's.
            is_unsigned || ((l ^ r) & (l ^ result.bits) & kSignBit) == 0
        }
        PPOperator::ShiftLeft | PPOperator::ShiftRight => Shift(op, left, right, result),
        PPOperator::Less => {
            *result = Boolean(IsLess(l, r, is_unsigned));
            true
        }
        PPOperator::Greater => {
            *result = Boolean(IsLess(r, l, is_unsigned));
            true
        }
        PPOperator::LessEqual => {
            *result = Boolean(!IsLess(r, l, is_unsigned));
            true
        }
        PPOperator::GreaterEqual => {
            *result = Boolean(!IsLess(l, r, is_unsigned));
            true
        }
        PPOperator::Equal => {
            *result = Boolean(l == r);
            true
        }
        PPOperator::NotEqual => {
            *result = Boolean(l != r);
            true
        }
        PPOperator::BitAnd => {
            result.bits = l & r;
            true
        }
        PPOperator::BitXor => {
            result.bits = l ^ r;
            true
        }
        PPOperator::BitOr => {
            result.bits = l | r;
            true
        }
        PPOperator::LogicalAnd => {
            *result = Boolean(l != 0 && r != 0);
            true
        }
        PPOperator::LogicalOr => {
            *result = Boolean(l != 0 || r != 0);
            true
        }
        _ => false,
    }
}
