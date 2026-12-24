//! Lane moves and conversions of whole pieces ([`super::simdvector`]).
//!
//! A shuffle of known indices makes each piece of its result by itself:
//! the lanes are taken as four-byte words, whose sources lie in one piece
//! (`pshufd`), or two (`shufps`, twice when both halves mix them). Bytes
//! and words of two bytes are moved by the interleavings, or by `pshufb`
//! where the function has it. Every other piece is moved lane by lane.
//!
//! A conversion takes a piece's low and high lanes apart when the
//! result's lanes are longer, and joins two pieces when they are shorter.

use super::Lower;
use super::simdintrinsic::Lanes;
use super::simdkernel::Lowered;
use super::simdvector::{Lane, PIECE, Pieces};
use crate::lowered::{Operand, VecOp};
use crate::names::NONE;
use urc_lowir::lowir_types_h::VectorOp;

/// The four-byte words of a piece.
const WORDS: usize = 4;

/// A step that makes one piece of a shuffle's result.
#[derive(Clone, Copy)]
enum Step {
    /// The piece itself.
    Whole(u64),
    /// Words of one piece.
    One(u64, u8),
    /// Two words of the first piece, then two of the second.
    Two(u64, u64, u8),
    /// Two words of each piece in any order: [`Step::Two`], then those
    /// words by the second selection.
    Mixed(u64, u64, u8, u8),
    /// Three words of the first piece and one of the second: the second's
    /// word beside its neighbor, then the pair and the other half. The
    /// last field tells whether the pair is the low half.
    Lone(u64, u64, u8, u8, bool),
    /// The operation of two pieces.
    Pair(VectorOp, u64, u64),
    /// `pshufb` of one piece by a control of these two words.
    Bytes(u64, [u64; 2]),
}

fn selection(picks: [usize; WORDS]) -> u8 {
    (picks[0] | picks[1] << 2 | picks[2] << 4 | picks[3] << 6) as u8
}

/// The step for the result words taken from `words`, numbered through all
/// the inputs' pieces.
fn word_step(words: [usize; WORDS]) -> Option<Step> {
    let piece = words.map(|w| w / WORDS);
    let within = words.map(|w| w % WORDS);
    let a = piece[0];
    let Some(&b) = piece.iter().find(|&&p| p != a) else {
        return Some(match within {
            [0, 1, 2, 3] => Step::Whole(a as u64),
            _ => Step::One(a as u64, selection(within)),
        });
    };
    if piece.iter().any(|&p| p != a && p != b) {
        return None;
    }
    let from_b: Vec<usize> = (0..WORDS).filter(|&at| piece[at] == b).collect();
    let of = |p: usize| p as u64;
    Some(match from_b[..] {
        [2, 3] => Step::Two(of(a), of(b), selection(within)),
        [first, second] => {
            let from_a: Vec<usize> = (0..WORDS).filter(|&at| piece[at] == a).collect();
            let gathered = [
                within[from_a[0]],
                within[from_a[1]],
                within[first],
                within[second],
            ];
            let mut order = [0; WORDS];
            for (at, &place) in from_a.iter().chain(&from_b).enumerate() {
                order[place] = at;
            }
            Step::Mixed(of(a), of(b), selection(gathered), selection(order))
        }
        // One of the two has a single word.
        [lone] => lone_step((of(a), of(b)), lone, within),
        _ => lone_step((of(b), of(a)), 0, within),
    })
}

/// The step for three words of `many` and the word at `lone` of `single`.
fn lone_step((many, single): (u64, u64), lone: usize, within: [usize; WORDS]) -> Step {
    let beside = lone ^ 1;
    let low = lone < 2;
    let pair = selection([within[lone], 0, within[beside], 0]);
    // The pair's words lie at 0 and 2 of the first shuffle.
    let ordered = if lone < beside { [0, 2] } else { [2, 0] };
    let rest = if low {
        [within[2], within[3]]
    } else {
        [within[0], within[1]]
    };
    let last = match low {
        true => selection([ordered[0], ordered[1], rest[0], rest[1]]),
        false => selection([rest[0], rest[1], ordered[0], ordered[1]]),
    };
    Step::Lone(many, single, pair, last, low)
}

/// The step for the result bytes taken from `bytes`, numbered through all
/// the inputs' pieces, that do not form whole words.
fn byte_step(bytes: &[usize; PIECE as usize], pshufb: bool) -> Option<Step> {
    let piece = |at: usize| bytes[at] / PIECE as usize;
    let within = |at: usize| bytes[at] % PIECE as usize;
    for (size, low, high) in [
        (1, VectorOp::Punpcklbw, VectorOp::Punpckhbw),
        (2, VectorOp::Punpcklwd, VectorOp::Punpckhwd),
    ] {
        for (op, first) in [(low, 0), (high, PIECE as usize / 2)] {
            let (a, b) = (piece(0), piece(size));
            let interleaved = (0..PIECE as usize).all(|at| {
                let lane = at / size;
                let from = if lane.is_multiple_of(2) { a } else { b };
                piece(at) == from && within(at) == first + lane / 2 * size + at % size
            });
            if interleaved {
                return Some(Step::Pair(op, a as u64, b as u64));
            }
        }
    }
    if !pshufb || (0..PIECE as usize).any(|at| piece(at) != piece(0)) {
        return None;
    }
    let control = [0, 8].map(|half| {
        (0..8).fold(0u64, |word, at| {
            word | (within(half + at) as u64) << (8 * at)
        })
    });
    Some(Step::Bytes(piece(0) as u64, control))
}

impl Lower<'_> {
    /// The shuffle of known lane indices `picks` of vectors `x` and `y`,
    /// of `from`, into `to`; `None` when a piece of the result has no
    /// step.
    pub(super) fn vector_shuffle(
        &mut self,
        (from, to): (Pieces, Pieces),
        (x, y): (u32, u32),
        picks: &[u64],
    ) -> Option<Lowered> {
        if [x, y].iter().any(|&v| self.f.val_slots[v as usize] == NONE) {
            return None;
        }
        let size = 1usize << from.lane.size();
        let lanes = PIECE as usize / size;
        let pshufb = self.has(VectorOp::Pshufb);
        let mut steps = Vec::with_capacity(to.count as usize);
        for picks in picks.chunks_exact(lanes) {
            let byte = |at: usize| picks[at / size] as usize * size + at % size;
            let whole = (0..WORDS).all(|w| {
                byte(4 * w).is_multiple_of(4) && (1..4).all(|k| byte(4 * w + k) == byte(4 * w) + k)
            });
            steps.push(match whole {
                true => word_step(std::array::from_fn(|w| byte(4 * w) / 4)),
                false => byte_step(&std::array::from_fn(byte), pshufb),
            }?);
        }
        let float = from.lane.is_float();
        Some(self.vector_map(to, |this, k| {
            let input = |this: &mut Self, piece: u64| match piece < from.count {
                true => this.piece(x, piece),
                false => this.piece(y, piece - from.count),
            };
            this.shuffle_step(steps[k as usize], float, input)
        }))
    }

    fn shuffle_step(
        &mut self,
        step: Step,
        float: bool,
        mut input: impl FnMut(&mut Self, u64) -> Operand,
    ) -> Operand {
        let shufps = |picks| VecOp::with(VectorOp::Shufps, picks);
        // Within one piece, in the domain of the lanes.
        let words = |this: &mut Self, a, picks| match float {
            true => this.vector(shufps(picks), a, a),
            false => this.vector_of(VecOp::with(VectorOp::Pshufd, picks), a),
        };
        match step {
            Step::Whole(a) => input(self, a),
            Step::One(a, picks) => {
                let a = input(self, a);
                words(self, a, picks)
            }
            Step::Two(a, b, picks) => {
                let (a, b) = (input(self, a), input(self, b));
                self.vector(shufps(picks), a, b)
            }
            Step::Mixed(a, b, gathered, order) => {
                let (a, b) = (input(self, a), input(self, b));
                let both = self.vector(shufps(gathered), a, b);
                words(self, both, order)
            }
            Step::Lone(many, single, pair, last, low) => {
                let (many, single) = (input(self, many), input(self, single));
                let pair = self.vector(shufps(pair), single, many);
                match low {
                    true => self.vector(shufps(last), pair, many),
                    false => self.vector(shufps(last), many, pair),
                }
            }
            Step::Pair(op, a, b) => {
                let (a, b) = (input(self, a), input(self, b));
                self.vector(VecOp::new(op), a, b)
            }
            Step::Bytes(a, control) => {
                let a = input(self, a);
                let [low, high] = control.map(|word| self.vector_word(word));
                let control = self.vector(VecOp::new(VectorOp::Punpcklqdq), low, high);
                self.vector(VecOp::new(VectorOp::Pshufb), a, control)
            }
        }
    }

    fn vector_word(&mut self, word: u64) -> Operand {
        let word = self.p.int(u128::from(word));
        self.vector_of(VecOp::new(VectorOp::Fromi64), word)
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
        if from.count << long != to.count << short {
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
                return Some(self.vector_map(to, |this, k| this.piece(v, k)));
            }
            (a, Single) if a == word => one(VectorOp::Cvtdq2ps),
            (a, Double) if a == word => Some((VecOp::new(VectorOp::Cvtdq2pd), true)),
            (Single, Double) => Some((VecOp::new(VectorOp::Cvtps2pd), true)),
            (Double, Single) => one(VectorOp::Cvtpd2ps),
            (Single, b) if b == word && !saturating => one(VectorOp::Cvttps2dq),
            (Double, b) if b == word && !saturating => one(VectorOp::Cvttpd2dq),
            (Int { size, signed }, Int { size: longer, .. }) if longer == size + 1 => {
                return Some(self.vector_map(to, |this, k| {
                    let x = this.piece(v, k / 2);
                    this.lengthened((size, signed), k % 2 == 1, x)
                }));
            }
            _ => None,
        }?;
        Some(self.vector_map(to, |this, k| {
            if halves {
                let x = this.piece(v, k / 2);
                let x = match k % 2 {
                    0 => x,
                    _ => this.vector_of(VecOp::with(VectorOp::Pshufd, 0b11_10), x),
                };
                return this.vector_of(op, x);
            }
            if short == long {
                let x = this.piece(v, k);
                return this.vector_of(op, x);
            }
            let halves = [2 * k, 2 * k + 1].map(|k| {
                let x = this.piece(v, k);
                this.vector_of(op, x)
            });
            this.vector(VecOp::new(VectorOp::Punpcklqdq), halves[0], halves[1])
        }))
    }

    /// The integer lanes of `1 << size` bytes in the low or `high` half of
    /// `x` at twice their size.
    fn lengthened(&mut self, (size, signed): (u8, bool), high: bool, x: Operand) -> Operand {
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

    /// Lanes `lanes` as pieces of a shuffle's input or result of type `t`.
    pub(super) fn shuffled_pieces(
        &self,
        t: crate::types::ty::TyId,
        lanes: Lanes,
    ) -> Option<Pieces> {
        self.pieces(t)
            .filter(|of| of.count * PIECE == lanes.size * lanes.count)
    }
}
