//! Values that move by the same amount in every round of a loop.
//!
//! All of them tell the number of the round: an index that counts up from
//! zero, a rest that counts down to zero, a pointer that walks over the
//! elements of an array. The test that leaves the loop looks at one of them.
//! Where it went on, the others that need as many rounds are not at their end
//! either.
use super::*;

/// A value of a loop that starts as `first` and moves by `by` in every round.
struct Walk {
    first: Value,
    by: i64,
    /// Whether every step stays inside one object.
    inside: bool,
    header: BlockId,
    last: BlockId,
}

/// How many rounds a walk takes, unsigned.
#[derive(Clone, Copy, PartialEq)]
enum Rounds {
    Of(Value),
    Exactly(u64),
}

/// The answer of a test of `a` against `n` where `a` is less than `n`,
/// unsigned.
fn truth_below(pred: ComparePredicate) -> Option<bool> {
    match pred {
        ComparePredicate::Ult | ComparePredicate::Ule | ComparePredicate::Ne => Some(true),
        ComparePredicate::Uge | ComparePredicate::Ugt | ComparePredicate::Eq => Some(false),
        _ => None,
    }
}

impl Simplifier<'_, '_> {
    /// The answer of the comparison `x pred y` where one side walks to the
    /// other. Most comparisons look at no phi of two paths and need no call.
    #[inline(always)]
    pub(super) fn truth_of_walks(
        &self,
        pred: ComparePredicate,
        x: Value,
        y: Value,
    ) -> Option<bool> {
        let two_ways = |v| {
            (self.producer_view(v)).is_some_and(|def| def.op == Opcode::Phi && def.extra_count == 4)
        };
        let truth = two_ways(x)
            .then(|| self.truth_in_round(pred, x, y))
            .flatten();
        if truth.is_none() && two_ways(y) {
            return self.truth_in_round(swapped(pred), y, x);
        }
        truth
    }
    /// The answer of the comparison `a pred n` where `a` walks to `n` in as
    /// many rounds as the loop runs, and the loop's test went on.
    #[inline(never)]
    fn truth_in_round(&self, pred: ComparePredicate, a: Value, n: Value) -> Option<bool> {
        let truth = truth_below(pred)?;
        let walk = self.walk(a)?;
        let equality = matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne);
        let (rounds, fits) = self.rounds(&walk, n)?;
        if !fits || (!equality && !(walk.by == 1 && !self.is_pointer(a))) {
            return None;
        }
        let (runs, goes_on) = self.test_of_loop(&walk)?;
        let cfg = &self.c.cfg;
        (runs == rounds
            && cfg.dominates(goes_on, walk.last)
            && cfg.dominates(goes_on, self.current_block))
        .then_some(truth)
    }
    fn is_pointer(&self, v: Value) -> bool {
        self.body().temps[v.index as usize].r#type.is_pointer()
    }
    fn integer(&self, v: Value) -> Option<u64> {
        v.is(ValueKind::Integer)
            .then(|| self.body().literals[v.index as usize].low)
    }
    /// `v` without the copies that only state a fact.
    fn uncopied(&self, mut v: Value) -> Value {
        for _ in 0..Self::kObjectSteps {
            match self.producer_view(v) {
                Some(copy) if copy.op == Opcode::Copy && copy.ops[0].is(ValueKind::Temp) => {
                    v = copy.ops[0];
                }
                _ => break,
            }
        }
        v
    }
    fn walk(&self, v: Value) -> Option<Walk> {
        let phi = self.producer_view(v)?;
        if phi.op != Opcode::Phi
            || phi.extra_count != 4
            || !(phi.r#type.is_pointer() || phi.r#type.kind() == TypeKind::I64)
        {
            return None;
        }
        let body = self.body();
        let at = phi.extra_first as usize;
        let row = &body.operands[at..at + 4];
        let rows = [(row[0].index, row[1]), (row[2].index, row[3])];
        let def = body.temps[v.index as usize].def as usize;
        let header = *self.c.block_of.get(def)?;
        [0, 1].into_iter().find_map(|k| {
            let (by, inside) = self.step(rows[k].1, v)?;
            Some(Walk {
                first: self.uncopied(rows[1 - k].1),
                by,
                inside,
                header,
                last: rows[k].0,
            })
        })
    }
    /// What `next` adds to `v`, and whether it stays inside the object.
    fn step(&self, next: Value, v: Value) -> Option<(i64, bool)> {
        let step = self.producer_view(next)?;
        let by = self.integer(step.ops[1])? as i64;
        if self.uncopied(step.ops[0]) != v || by == 0 {
            return None;
        }
        match step.op {
            Opcode::Index => Some((
                by.checked_mul(storage_bytes(step.r#type) as i64)?,
                step.index_bounds() == IndexBounds::InBounds,
            )),
            Opcode::Binary => match BinaryOp(step.sub) {
                BinaryOp::Add => Some((by, true)),
                BinaryOp::Sub => Some((by.wrapping_neg(), true)),
                _ => None,
            },
            _ => None,
        }
    }
    /// The rounds after which `walk` is at `end`, and whether it is there
    /// after no other number of rounds up to that.
    ///
    /// The steps of a pointer inside one object do not wrap, and neither does
    /// the way to its end, so they meet in one round only.
    fn rounds(&self, walk: &Walk, end: Value) -> Option<(Rounds, bool)> {
        let of = |v: Value| self.integer(v).map_or(Rounds::Of(v), Rounds::Exactly);
        let way = self
            .producer_view(end)
            .filter(|way| way.op == Opcode::Index && self.uncopied(way.ops[0]) == walk.first);
        let Some(way) = way else {
            return match walk.by {
                1 if self.integer(walk.first) == Some(0) => Some((of(end), true)),
                -1 if self.integer(end) == Some(0) => Some((of(walk.first), true)),
                _ => None,
            };
        };
        let inside = walk.inside && way.index_bounds() == IndexBounds::InBounds;
        let size = storage_bytes(way.r#type) as i64;
        if let Some(offset) = self.integer(way.ops[1]) {
            let bytes = (offset as i64).checked_mul(size)?;
            let rounds = bytes.checked_div(walk.by)?;
            return (bytes % walk.by == 0 && rounds >= 0)
                .then_some((Rounds::Exactly(rounds as u64), inside));
        }
        if size == walk.by {
            return Some((of(way.ops[1]), inside));
        }
        let product = self.producer_view(way.ops[1])?;
        if product.op != Opcode::Binary || product.r#type.kind() != TypeKind::I64 {
            return None;
        }
        let factor = self.integer(product.ops[1])?;
        let factor = match BinaryOp(product.sub) {
            BinaryOp::Mul => factor as i64,
            BinaryOp::Shl if factor < 63 => 1 << factor,
            _ => return None,
        };
        let count = product.ops[0];
        (factor.checked_mul(size) == Some(walk.by)).then(|| {
            let fits = product.flags & IF_NO_WRAP.0 != 0
                || self.product_fits(count, product.r#type, factor.unsigned_abs());
            (of(count), inside && fits)
        })
    }
    /// The rounds after which the test at the head of `walk`'s loop leaves
    /// it, and the block where it goes on otherwise.
    fn test_of_loop(&self, walk: &Walk) -> Option<(Rounds, BlockId)> {
        let body = self.body();
        let end = &body.instructions[body.blocks[walk.header as usize].last as usize];
        if end.op != Opcode::Branch || end.ops[1].index == end.ops[2].index {
            return None;
        }
        let tested = |v: Value| {
            self.walk(v)
                .filter(|other| other.header == walk.header && other.last == walk.last)
        };
        // A test for not zero is a branch on the value itself.
        let (runs, side) = if let Some(rest) = tested(end.ops[0]) {
            let runs = (rest.by == -1 && !self.is_pointer(end.ops[0])).then(|| {
                self.integer(rest.first)
                    .map_or(Rounds::Of(rest.first), Rounds::Exactly)
            })?;
            (runs, 1)
        } else {
            let test = self.producer_view(end.ops[0])?;
            if test.op != Opcode::Compare {
                return None;
            }
            let pred = ComparePredicate(test.sub);
            let (pred, other, limit) = match tested(test.ops[0]) {
                Some(other) => (pred, other, test.ops[1]),
                None => (swapped(pred), tested(test.ops[1])?, test.ops[0]),
            };
            // An order says that the end is not reached only for an index.
            let index = other.by == 1 && self.integer(other.first) == Some(0);
            let side = match pred {
                ComparePredicate::Ne => 1,
                ComparePredicate::Eq => 2,
                ComparePredicate::Ult | ComparePredicate::Lt if index => 1,
                ComparePredicate::Uge | ComparePredicate::Ge if index => 2,
                _ => return None,
            };
            (self.rounds(&other, limit)?.0, side)
        };
        let goes_on = end.ops[side].index;
        (self.stays(runs, walk.header) && self.c.cfg.pred_count(goes_on) == 1)
            .then_some((runs, goes_on))
    }
    /// Whether the number is the same in every round of the loop at `header`.
    /// It is known in the header, so it is unless it is computed there.
    fn stays(&self, rounds: Rounds, header: BlockId) -> bool {
        let Rounds::Of(count) = rounds else {
            return true;
        };
        let body = self.body();
        if !count.is(ValueKind::Temp) || count.index < body.parameter_count {
            return true;
        }
        let def = body.temps[count.index as usize].def as usize;
        self.c.block_of.get(def).is_some_and(|at| *at != header)
    }
}
