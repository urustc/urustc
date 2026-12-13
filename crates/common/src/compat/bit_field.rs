//! C++ bit-fields that share one allocation unit (`bool flag : 1;`,
//! `uint8_t value : 5;`). A record keeps the unit as one `Cell` word and each
//! member names its bits, so the record keeps its C++ size: one byte per flag
//! would make every arena request for it larger than the C++ one, and the
//! semantic arena's reserved bytes are a work counter.
use std::cell::Cell;
use std::ops::{BitAnd, BitOr, Not, Shl, Shr};

/// An unsigned word that holds bit-fields.
pub trait BitUnit:
    Copy
    + Eq
    + BitAnd<Output = Self>
    + BitOr<Output = Self>
    + Not<Output = Self>
    + Shl<u32, Output = Self>
    + Shr<u32, Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
}

macro_rules! bit_unit {
    ($($t:ty),*) => {$(
        impl BitUnit for $t {
            const ZERO: Self = 0;
            const ONE: Self = 1;
        }
    )*};
}
bit_unit!(u8, u16, u32);

/// One `bool : 1` member of a shared unit.
#[derive(Clone, Copy)]
pub struct BitFlag<'r, U: BitUnit> {
    unit: &'r Cell<U>,
    mask: U,
}

impl<'r, U: BitUnit> BitFlag<'r, U> {
    #[inline(always)]
    pub fn new(unit: &'r Cell<U>, bit: u32) -> Self {
        Self {
            unit,
            mask: U::ONE << bit,
        }
    }

    #[inline(always)]
    pub fn get(self) -> bool {
        (self.unit.get() & self.mask) != U::ZERO
    }

    #[inline(always)]
    pub fn set(self, value: bool) {
        let unit = self.unit.get();
        self.unit.set(if value {
            unit | self.mask
        } else {
            unit & !self.mask
        });
    }
}

/// One unsigned `width`-bit member of a shared unit. A store keeps the low
/// `width` bits, as a C++ store to an unsigned bit-field does.
#[derive(Clone, Copy)]
pub struct BitField<'r, U: BitUnit> {
    unit: &'r Cell<U>,
    shift: u32,
    mask: U,
}

impl<'r, U: BitUnit> BitField<'r, U> {
    #[inline(always)]
    pub fn new(unit: &'r Cell<U>, shift: u32, width: u32) -> Self {
        Self {
            unit,
            shift,
            mask: !(!U::ZERO << width),
        }
    }

    #[inline(always)]
    pub fn get(self) -> U {
        (self.unit.get() >> self.shift) & self.mask
    }

    #[inline(always)]
    pub fn set(self, value: U) {
        let unit = self.unit.get() & !(self.mask << self.shift);
        self.unit.set(unit | ((value & self.mask) << self.shift));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_fields_share_a_unit() {
        let unit = Cell::new(0u32);
        let a = BitFlag::new(&unit, 0);
        let b = BitFlag::new(&unit, 18);
        let gpr = BitField::new(&unit, 19, 5);
        b.set(true);
        gpr.set(31);
        assert!(!a.get() && b.get() && gpr.get() == 31);
        gpr.set(33);
        assert_eq!(gpr.get(), 1);
        b.set(false);
        a.set(true);
        assert_eq!(unit.get(), 1 | (1 << 19));
    }
}
