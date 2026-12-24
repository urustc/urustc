//! What an inline wave counts, and what it knows of the callers it is done
//! with. On a thread ahead of the wave's turn, [`Ahead`] knows them.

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
        match &self.ahead_ {
            None => &self.shapes_[f as usize],
            Some(ahead) => ahead.shape(f),
        }
    }

    /// Fails if `f` comes earlier in the wave but is not done, so that this
    /// visit has to wait for its turn.
    #[inline]
    pub(super) fn reaches(&self, f: u32) -> Result<(), BadAlloc> {
        match &self.ahead_ {
            Some(ahead) if !ahead.knows(f) => {
                self.program_.waits_for_turn();
                Err(BadAlloc)
            }
            _ => Ok(()),
        }
    }

    #[inline]
    pub(super) fn calls_left(&self, callee: u32, question: Left) -> bool {
        match &self.ahead_ {
            None => question.holds(self.calls_in_[callee as usize]),
            Some(ahead) => ahead.calls_left(callee, question),
        }
    }

    /// A call of `callee` has gone inline.
    pub(super) fn remove_call(&mut self, callee: u32) {
        if self.notes_removed_ {
            self.removed_.push(callee);
        }
        if let Some(ahead) = &mut self.ahead_ {
            ahead.removed[callee as usize] += 1;
        } else {
            let calls = &mut self.calls_in_[callee as usize];
            *calls = calls.wrapping_sub(1);
        }
    }

    pub(super) fn budgets(&self) -> [u64; 4] {
        let budgets = &*self.budgets_;
        [
            budgets.force_unit,
            budgets.growth_unit,
            budgets.nest_unit,
            budgets.once_unit,
        ]
    }

    #[inline]
    pub(super) fn covers(&self, unit: Unit, size: u64) -> bool {
        match &self.ahead_ {
            None => size <= self.budgets()[unit as usize],
            Some(ahead) => ahead.covers(unit, size),
        }
    }

    pub(super) fn spend(&mut self, unit: Unit, size: u64) {
        if let Some(ahead) = &mut self.ahead_ {
            return ahead.spend(unit, size);
        }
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
        match self.program_.facts_of(symbol) {
            None => {
                let unrolled = self.unrolled_size_.get(symbol as usize);
                unrolled.copied().unwrap_or(0)
            }
            Some(facts) => facts.unrolled,
        }
    }
}
