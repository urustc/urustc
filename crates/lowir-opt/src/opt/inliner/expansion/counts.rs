//! What an inline wave counts, and what it knows of the callers it is done
//! with.

use super::*;

/// The budgets of the whole unit.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Unit {
    Force,
    Growth,
    Nest,
    Once,
}

/// A question about the number of calls that are left of a function.
#[derive(Clone, Copy)]
pub(super) enum Left {
    None,
    One,
    AtMostTwo,
    /// Whether that many copies of `each` instructions are within `cap`.
    Within {
        each: u32,
        cap: u32,
    },
}

impl Left {
    pub(super) fn holds(self, calls: u32) -> bool {
        match self {
            Self::None => calls == 0,
            Self::One => calls == 1,
            Self::AtMostTwo => calls <= 2,
            Self::Within { each, cap } => each.wrapping_mul(calls) <= cap,
        }
    }
}

impl InlineWaveRunner<'_> {
    #[inline]
    pub(super) fn shape(&self, f: u32) -> &Shape {
        &self.shapes_[f as usize]
    }

    #[inline]
    pub(super) fn calls_left(&self, callee: u32, question: Left) -> bool {
        question.holds(self.calls_in_[callee as usize])
    }

    /// A call of `callee` has gone inline.
    pub(super) fn remove_call(&mut self, callee: u32) {
        let calls = &mut self.calls_in_[callee as usize];
        *calls = calls.wrapping_sub(1);
    }

    #[inline]
    pub(super) fn covers(&self, unit: Unit, size: u64) -> bool {
        let budgets = &*self.budgets_;
        let left = match unit {
            Unit::Force => budgets.force_unit,
            Unit::Growth => budgets.growth_unit,
            Unit::Nest => budgets.nest_unit,
            Unit::Once => budgets.once_unit,
        };
        size <= left
    }

    pub(super) fn spend(&mut self, unit: Unit, size: u64) {
        let budget = match unit {
            Unit::Force => &mut self.budgets_.force_unit,
            Unit::Growth => &mut self.budgets_.growth_unit,
            Unit::Nest => &mut self.budgets_.nest_unit,
            Unit::Once => &mut self.budgets_.once_unit,
        };
        *budget = budget.wrapping_sub(size);
    }

    /// The instructions that unrolling added to `symbol`.
    pub(super) fn unrolled(&self, symbol: SymbolId) -> u32 {
        let unrolled = self.unrolled_size_.get(symbol as usize);
        unrolled.copied().unwrap_or(0)
    }
}
