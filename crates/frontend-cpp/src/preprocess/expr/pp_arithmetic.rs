//! Translation of dev/src/preprocess/expr/pp_arithmetic.h.

// Signed preprocessing values retain their two's complement bit patterns.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PPValue {
    pub bits: u64,
    pub is_unsigned: bool,
}

// A fixed-underlying C++ enum permits all byte values, including unnamed ones.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PPOperator(pub u8);

impl PPOperator {
    pub const Plus: Self = Self(0);
    pub const Minus: Self = Self(1);
    pub const LogicalNot: Self = Self(2);
    pub const Complement: Self = Self(3);
    pub const Multiply: Self = Self(4);
    pub const Divide: Self = Self(5);
    pub const Modulo: Self = Self(6);
    pub const Add: Self = Self(7);
    pub const Subtract: Self = Self(8);
    pub const ShiftLeft: Self = Self(9);
    pub const ShiftRight: Self = Self(10);
    pub const Less: Self = Self(11);
    pub const Greater: Self = Self(12);
    pub const LessEqual: Self = Self(13);
    pub const GreaterEqual: Self = Self(14);
    pub const Equal: Self = Self(15);
    pub const NotEqual: Self = Self(16);
    pub const BitAnd: Self = Self(17);
    pub const BitXor: Self = Self(18);
    pub const BitOr: Self = Self(19);
    pub const LogicalAnd: Self = Self(20);
    pub const LogicalOr: Self = Self(21);
}

pub fn IsPPUnaryOperator(op: PPOperator) -> bool {
    op.0 <= PPOperator::Complement.0
}

// Rust free-function declarations re-export their separately mapped bodies.
pub use super::pp_arithmetic_cpp::{ApplyPPBinary, ApplyPPUnary, PPOperatorPrecedence};
