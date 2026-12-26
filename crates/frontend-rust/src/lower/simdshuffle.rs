//! Lane moves and conversions of whole pieces ([`super::simdvector`]).
//!
//! A shuffle of known indices makes each piece of its result by itself, in
//! the operations that [`super::simdplan`] finds for its bytes. A piece that
//! has no such plan is moved lane by lane.
//!
//! A conversion takes a piece's low and high lanes apart when the
//! result's lanes are longer, and joins two pieces when they are shorter.
//! Integers of fewer bits are the low bytes of the longer ones, a shuffle.

use super::Lower;
use super::simdintrinsic::Lanes;
use super::simdkernel::Lowered;
use super::simdplan::{self, Bytes, Input, Plan};
use super::simdvector::{Lane, PIECE, Pieces};
use crate::lowered::{Operand, VecOp};
use crate::names::NONE;
use urc_lowir::lowir_types_h::VectorOp;

impl Lower<'_> {
    /// The shuffle of known lane indices `picks` of vectors `x` and `y`,
    /// of `from`, into `to`; `None` when a piece of the result has no
    /// plan.
    pub(super) fn vector_shuffle(
        &mut self,
        (from, to): (Pieces, Pieces),
        (x, y): (u32, u32),
        picks: &[u64],
    ) -> Option<Lowered> {
        if [x, y].iter().any(|&v| self.f.val_slots[v as usize] == NONE) {
            return None;
        }
        let size = 1 << from.lane.size();
        let lanes = PIECE as usize / size;
        let mut plans = Vec::with_capacity(to.count as usize);
        for picks in picks.chunks(lanes) {
            plans.push(self.lane_plan(from, |lane| {
                // The second vector's lanes follow the first's pieces.
                let &pick = picks.get(lane)?;
                let (first, lane) = match pick.checked_sub(from.lanes()) {
                    Some(lane) => (from.count, lane as usize),
                    None => (0, pick as usize),
                };
                Some((first + (lane / lanes) as u64, lane % lanes))
            })?);
        }
        Some(self.vector_map(to, |this, k| {
            this.planned(&plans[k as usize], |this, piece| match piece < from.count {
                true => this.piece(from, x, piece),
                false => this.piece(from, y, piece - from.count),
            })
        }))
    }

    /// The plan for a piece whose lane `k`, of the size of `of`'s, is the
    /// lane `f(k)` of a piece.
    fn lane_plan(&self, of: Pieces, f: impl Fn(usize) -> Option<(u64, usize)>) -> Option<Plan> {
        let size = 1 << of.lane.size();
        let bytes: Bytes = std::array::from_fn(|at| {
            let (piece, lane) = f(at / size)?;
            Some((piece, lane * size + at % size))
        });
        simdplan::plan(&bytes, of.lane.is_float(), |op| self.has(op))
    }

    /// The value of `plan`, whose pieces are `input`'s.
    fn planned(
        &mut self,
        plan: &Plan,
        mut input: impl FnMut(&mut Self, u64) -> Operand,
    ) -> Operand {
        let mut steps = Vec::with_capacity(plan.steps.len());
        let mut value = |this: &mut Self, steps: &[Operand], from| match from {
            Input::Piece(piece) => input(this, piece),
            Input::Step(at) => steps[at],
            Input::Bits(bits) => this.vector_bits(bits),
            Input::Nothing => Operand::Null,
        };
        for step in &plan.steps {
            let (a, b) = (value(self, &steps, step.a), value(self, &steps, step.b));
            let step = self.vector(step.op, a, b);
            steps.push(step);
        }
        value(self, &steps, plan.value)
    }

    /// Vector `v` of `from` converted to `to` lane by lane, a float for an
    /// integer only when no lane is out of the integer's range (`simd_as`,
    /// `saturating`, allows one that is).
    pub(super) fn vector_cast(
        &mut self,
        saturating: bool,
        (from, to): (Pieces, Pieces),
        v: u32,
    ) -> Option<Lowered> {
        use Lane::{Double, Int, Single};
        let (short, long) = (from.lane.size(), to.lane.size());
        if from.lanes() != to.lanes() {
            return None;
        }
        let word = Int {
            size: 2,
            signed: true,
        };
        let one = |op| Some((VecOp::new(op), false));
        // The conversion, and whether it takes a piece's low half.
        let (op, halves) = match (from.lane, to.lane) {
            (a, b) if a.is_float() == b.is_float() && short == long => {
                return Some(self.vector_map(to, |this, k| this.piece(from, v, k)));
            }
            (a, Single) if a == word => one(VectorOp::Cvtdq2ps),
            (a, Double) if a == word => Some((VecOp::new(VectorOp::Cvtdq2pd), true)),
            (Single, Double) => Some((VecOp::new(VectorOp::Cvtps2pd), true)),
            (Double, Single) => one(VectorOp::Cvtpd2ps),
            (Single, b) if b == word && !saturating => one(VectorOp::Cvttps2dq),
            (Double, b) if b == word && !saturating => one(VectorOp::Cvttpd2dq),
            (Int { signed, .. }, Int { .. }) if short < long => {
                return Some(self.vector_map(to, |this, k| {
                    let part = k % (1 << (long - short));
                    let x = this.piece(from, v, k >> (long - short));
                    this.lengthened((short, long), signed, part, x)
                }));
            }
            (Int { .. }, Int { .. }) => return Some(self.shortened((from, to), v)),
            _ => None,
        }
        .filter(|&(op, _)| self.has(op.op))?;
        Some(self.vector_map(to, |this, k| {
            if halves {
                let x = this.piece(from, v, k / 2);
                let x = match k % 2 {
                    0 => x,
                    _ => this.vector_of(VecOp::with(VectorOp::Pshufd, 0b11_10), x),
                };
                return this.vector_of(op, x);
            }
            let first = if short == long { k } else { 2 * k };
            let x = this.piece(from, v, first);
            let x = this.vector_of(op, x);
            if short == long || first + 1 == from.count {
                return x;
            }
            let y = this.piece(from, v, first + 1);
            let y = this.vector_of(op, y);
            this.vector(VecOp::new(VectorOp::Punpcklqdq), x, y)
        }))
    }

    /// The integer lanes of `1 << short` bytes in part `part` of `x`, as
    /// many as make a piece, at `1 << long` bytes each.
    fn lengthened(
        &mut self,
        (short, long): (u8, u8),
        signed: bool,
        part: u64,
        x: Operand,
    ) -> Operand {
        let first = match signed {
            true => VectorOp::Pmovsxbw,
            false => VectorOp::Pmovzxbw,
        };
        // Those of bytes, of two-byte lanes, and of words.
        let behind = [0, 3, 5][usize::from(short)] + (long - short - 1);
        let at_once = VectorOp(first.0 + behind);
        if self.has(at_once) {
            let within = (part * PIECE) >> (long - short);
            let x = match within {
                0 => x,
                _ => self.vector_of(VecOp::with(VectorOp::Psrldq, within as u8), x),
            };
            return self.vector_of(VecOp::new(at_once), x);
        }
        // Twice the size at each step, of one half.
        (short..long).fold(x, |x, size| {
            let high = part >> (long - 1 - size) & 1 != 0;
            self.doubled((size, signed), high, x)
        })
    }

    /// The integer lanes of `1 << size` bytes in the low or `high` half of
    /// `x` at twice their size.
    fn doubled(&mut self, (size, signed): (u8, bool), high: bool, x: Operand) -> Operand {
        let first = match high {
            false => VectorOp::Punpcklbw,
            true => VectorOp::Punpckhbw,
        };
        let interleave = VecOp::new(VectorOp(first.0 + size));
        // The upper halves: zeros, or the lanes' signs.
        let zero = self.vector_of(VecOp::new(VectorOp::Pzero), Operand::Null);
        let upper = match signed {
            false => zero,
            true => {
                let greater = VecOp::new(VectorOp(VectorOp::Pcmpgtb.0 + size));
                self.vector(greater, zero, x)
            }
        };
        self.vector(interleave, x, upper)
    }

    /// The low bytes of the integer lanes of vector `v`: of one piece at
    /// once where that has a plan, else each step halves the lanes and joins
    /// two pieces.
    fn shortened(&mut self, (from, to): (Pieces, Pieces), v: u32) -> Lowered {
        let (long, short) = (from.lane.size(), to.lane.size());
        let of = |size| Pieces {
            lane: Lane::Int {
                size,
                signed: false,
            },
            ..to
        };
        if from.count == 1 {
            let every = 1 << (long - short);
            let kept = |k: usize| (k < to.lanes() as usize).then_some((0, k * every));
            if let Some(plan) = self.lane_plan(of(short), kept) {
                return self.vector_map(to, |this, _| {
                    this.planned(&plan, |this, piece| this.piece(from, v, piece))
                });
            }
        }
        let mut pieces: Vec<Operand> = (0..from.count).map(|k| self.piece(from, v, k)).collect();
        for size in (short..long).rev() {
            let half = PIECE as usize >> (size + 1);
            pieces = (pieces.chunks(2))
                .map(|pair| {
                    let kept = |k: usize| {
                        (k / half < pair.len()).then_some(((k / half) as u64, k % half * 2))
                    };
                    let plan = self.lane_plan(of(size), kept);
                    let plan = plan.expect("every second lane has a pack");
                    self.planned(&plan, |_, piece| pair[piece as usize])
                })
                .collect();
        }
        self.vector_map(to, |_, k| pieces[k as usize])
    }

    /// Lanes `lanes` as pieces of a shuffle's input or result of type `t`.
    pub(super) fn shuffled_pieces(
        &self,
        t: crate::types::ty::TyId,
        lanes: Lanes,
    ) -> Option<Pieces> {
        self.parts(t)
            .filter(|of| of.bytes == lanes.size * lanes.count)
    }
}
