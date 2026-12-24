//! The operations that move the bytes of a shuffle ([`super::simdshuffle`]).
//!
//! Each piece of a result is planned by itself. Every byte of it comes from
//! a known byte of an input's piece, or may be anything. The plan is the
//! first of these that gives those bytes:
//!
//! - the piece itself, or one operation: a blend, an interleaving, or a
//!   shift over the bytes of one piece or of two;
//! - for four-byte words of one piece or two, a word shuffle, with a second
//!   one where the first cannot give the order;
//! - for bytes of one piece, `pshufb`, or shuffles of the two-byte words in
//!   each half;
//! - every second byte or two-byte word of two pieces, packed;
//! - a bitwise choice between two pieces, or two shifts and their union;
//! - a `pshufb` of each piece, and their union.

use crate::lowered::VecOp;
use urc_lowir::lowir_types_h::VectorOp;

/// A piece's bytes, and its four-byte words.
const BYTES: usize = 16;
const WORDS: usize = 4;

/// An input piece, and a byte or word in it.
type Place = (u64, usize);

/// Where each byte of a piece comes from; `None` for one that may be any.
pub(super) type Bytes = [Option<Place>; BYTES];

/// An operand of a step.
#[derive(Clone, Copy)]
pub(super) enum Input {
    Piece(u64),
    Step(usize),
    Bits(u128),
    Nothing,
}

#[derive(Clone, Copy)]
pub(super) struct Step {
    pub(super) op: VecOp,
    pub(super) a: Input,
    pub(super) b: Input,
}

/// The steps that make a piece, and the operand that is it.
pub(super) struct Plan {
    pub(super) steps: Vec<Step>,
    pub(super) value: Input,
}

impl Plan {
    fn new() -> Self {
        Plan {
            steps: Vec::new(),
            value: Input::Nothing,
        }
    }

    fn step(&mut self, op: VecOp, a: Input, b: Input) -> Input {
        self.steps.push(Step { op, a, b });
        self.value = Input::Step(self.steps.len() - 1);
        self.value
    }

    fn one(op: VecOp, a: Input, b: Input) -> Option<Self> {
        let mut plan = Plan::new();
        plan.step(op, a, b);
        Some(plan)
    }

    /// Words of one piece, by an operation of the lanes' domain.
    fn words(&mut self, float: bool, a: Input, picks: u8) -> Input {
        match float {
            true => self.step(VecOp::with(VectorOp::Shufps, picks), a, a),
            false => self.step(VecOp::with(VectorOp::Pshufd, picks), a, Input::Nothing),
        }
    }
}

/// The operation `at` places behind `first`.
fn family(first: VectorOp, at: usize) -> VecOp {
    VecOp::new(VectorOp(first.0 + at as u8))
}

/// The plan for `bytes` of lanes that are floats where `float`, with the
/// operations that the function `has`; `None` when no plan here fits.
pub(super) fn plan(bytes: &Bytes, float: bool, has: impl Fn(VectorOp) -> bool) -> Option<Plan> {
    let mut pieces: Vec<u64> = Vec::new();
    for &(piece, _) in bytes.iter().flatten() {
        if !pieces.contains(&piece) {
            pieces.push(piece);
        }
    }
    let a = pieces.first().copied().unwrap_or(0);
    let b = pieces.get(1).copied().unwrap_or(a);
    if comes(bytes, |at| Some((a, at))) {
        return Some(Plan {
            steps: Vec::new(),
            value: Input::Piece(a),
        });
    }
    let shuffled = has(VectorOp::Pshufb);
    if pieces.len() > 2 {
        return shuffled.then(|| gathered(bytes, &pieces));
    }
    let blends = has(VectorOp::Pblendw);
    let one = |x, y| moved(bytes, (x, y), (float, blends, has(VectorOp::Palignr)));
    let packs = |x, y| packed(bytes, (x, y), has(VectorOp::Packusdw));
    one(a, b)
        .or_else(|| one(b, a))
        .or_else(|| words(bytes, float))
        .or_else(|| (shuffled && a == b).then(|| gathered(bytes, &pieces)))
        .or_else(|| halves(bytes, a))
        .or_else(|| packs(a, b))
        .or_else(|| packs(b, a))
        .or_else(|| chosen(bytes, (a, b)))
        .or_else(|| shifted(bytes, (a, b)))
        .or_else(|| shifted(bytes, (b, a)))
        .or_else(|| shuffled.then(|| gathered(bytes, &pieces)))
}

/// Whether an operation that puts byte `f` of `at` at each `at` gives
/// `bytes`.
fn comes(bytes: &Bytes, f: impl Fn(usize) -> Option<Place>) -> bool {
    (0..BYTES).all(|at| bytes[at].is_none_or(|place| f(at) == Some(place)))
}

/// One operation of pieces `x` and `y`, which can be the same.
fn moved(
    bytes: &Bytes,
    (x, y): (u64, u64),
    (float, blends, aligns): (bool, bool, bool),
) -> Option<Plan> {
    let (first, second) = (Input::Piece(x), Input::Piece(y));
    let kept = |at: usize| bytes[at].is_none_or(|place| place == (x, at));
    if comes(bytes, |at| Some((if kept(at) { x } else { y }, at))) {
        let mask = |size: usize| {
            (0..BYTES / size).fold(0u8, |mask, lane| {
                let taken = (0..size).any(|k| !kept(lane * size + k));
                mask | u8::from(taken) << lane
            })
        };
        let whole = |size: usize| {
            (0..BYTES).all(|at| {
                let lane = at / size * size;
                kept(at) || (lane..lane + size).all(|k| bytes[k].is_none_or(|place| place.0 == y))
            })
        };
        if blends && float && whole(WORDS) {
            return Plan::one(VecOp::with(VectorOp::Blendps, mask(WORDS)), first, second);
        }
        if blends && whole(2) {
            return Plan::one(VecOp::with(VectorOp::Pblendw, mask(2)), first, second);
        }
    }
    for (size, op) in [(4, VectorOp::Movss), (8, VectorOp::Movsd)] {
        if comes(bytes, |at| Some((if at < size { y } else { x }, at))) {
            return Plan::one(VecOp::new(op), first, second);
        }
    }
    for at in 0..4 {
        let size = 1 << at;
        for (high, start) in [(false, 0), (true, BYTES / 2)] {
            let lane = |k: usize| {
                let from = if (k / size).is_multiple_of(2) { x } else { y };
                Some((from, start + k / size / 2 * size + k % size))
            };
            if comes(bytes, lane) {
                let op = match (float && size >= WORDS, high) {
                    (true, false) => family(VectorOp::Unpcklps, at - 2),
                    (true, true) => family(VectorOp::Unpckhps, at - 2),
                    (false, false) => family(VectorOp::Punpcklbw, at),
                    (false, true) => family(VectorOp::Punpckhbw, at),
                };
                return Plan::one(op, first, second);
            }
        }
    }
    for by in 1..BYTES {
        let shift = |op| VecOp::with(op, by as u8);
        if comes(bytes, |at| (at + by < BYTES).then_some((x, at + by))) {
            return Plan::one(shift(VectorOp::Psrldq), first, Input::Nothing);
        }
        if comes(bytes, |at| Some((x, at.checked_sub(by)?))) {
            return Plan::one(shift(VectorOp::Pslldq), first, Input::Nothing);
        }
        if aligns && comes(bytes, |at| Some(joined((x, y), by, at))) {
            return Plan::one(shift(VectorOp::Palignr), first, second);
        }
    }
    None
}

/// Byte `at` of `y` and then `x`, behind their first `by` bytes.
fn joined((x, y): (u64, u64), by: usize, at: usize) -> Place {
    match at + by < BYTES {
        true => (y, at + by),
        false => (x, at + by - BYTES),
    }
}

/// The lanes of `size` bytes, when each byte of a lane comes from the same
/// place in one.
fn lanes<const N: usize>(bytes: &Bytes) -> Option<[Option<Place>; N]> {
    let size = BYTES / N;
    let mut lanes = [None; N];
    for (at, place) in bytes.iter().enumerate() {
        let &Some((piece, byte)) = place else {
            continue;
        };
        let within = byte.checked_sub(at % size)?;
        let lane = Some((piece, within / size));
        if within % size != 0 || lanes[at / size].is_some_and(|other| Some(other) != lane) {
            return None;
        }
        lanes[at / size] = lane;
    }
    Some(lanes)
}

fn selection(picks: [usize; WORDS]) -> u8 {
    (picks[0] | picks[1] << 2 | picks[2] << 4 | picks[3] << 6) as u8
}

/// Four-byte words of one piece or two.
fn words(bytes: &Bytes, float: bool) -> Option<Plan> {
    let mut words = lanes::<WORDS>(bytes)?;
    // A word that may be any repeats another, so that it needs no piece of
    // its own.
    for at in 0..WORDS {
        words[at] = words[at]
            .or(words[at ^ 2])
            .or(words[at ^ 1])
            .or(words[at ^ 3]);
    }
    let words = words.map(|word| word.expect("a piece of no known byte is any other"));
    let within = words.map(|word| word.1);
    let a = words[0].0;
    let mut plan = Plan::new();
    let Some(&(b, _)) = words.iter().find(|word| word.0 != a) else {
        plan.words(float, Input::Piece(a), selection(within));
        return Some(plan);
    };
    let shufps = |picks| VecOp::with(VectorOp::Shufps, picks);
    let from_b: Vec<usize> = (0..WORDS).filter(|&at| words[at].0 == b).collect();
    match from_b[..] {
        [2, 3] => {
            plan.step(shufps(selection(within)), Input::Piece(a), Input::Piece(b));
        }
        // Two words of each piece, then their order.
        [first, second] => {
            let from_a: Vec<usize> = (0..WORDS).filter(|&at| words[at].0 == a).collect();
            let gathered = [from_a[0], from_a[1], first, second].map(|at| within[at]);
            let mut order = [0; WORDS];
            for (at, &place) in from_a.iter().chain(&from_b).enumerate() {
                order[place] = at;
            }
            let both = plan.step(
                shufps(selection(gathered)),
                Input::Piece(a),
                Input::Piece(b),
            );
            plan.words(float, both, selection(order));
        }
        // One of the two has a single word.
        [lone] => lone_word(&mut plan, (a, b), lone, within),
        _ => lone_word(&mut plan, (b, a), 0, within),
    }
    Some(plan)
}

/// Three words of `many` and the word at `lone` of `single`: the lone word
/// beside its neighbor, then that pair and the other half.
fn lone_word(plan: &mut Plan, (many, single): (u64, u64), lone: usize, within: [usize; WORDS]) {
    let shufps = |picks| VecOp::with(VectorOp::Shufps, selection(picks));
    let (many, single) = (Input::Piece(many), Input::Piece(single));
    let beside = lone ^ 1;
    let pair = plan.step(shufps([within[lone], 0, within[beside], 0]), single, many);
    // The pair's words lie at 0 and 2 of the first shuffle.
    let ordered = if lone < beside { [0, 2] } else { [2, 0] };
    if lone < 2 {
        let picks = [ordered[0], ordered[1], within[2], within[3]];
        plan.step(shufps(picks), pair, many);
    } else {
        let picks = [within[0], within[1], ordered[0], ordered[1]];
        plan.step(shufps(picks), many, pair);
    }
}

/// Two-byte words of piece `a` that stay in their half.
fn halves(bytes: &Bytes, a: u64) -> Option<Plan> {
    let lanes = lanes::<8>(bytes)?;
    let mut plan = Plan::new();
    let mut value = Input::Piece(a);
    for (first, op) in [(0, VectorOp::Pshuflw), (WORDS, VectorOp::Pshufhw)] {
        let mut picks = [0, 1, 2, 3];
        for (at, pick) in picks.iter_mut().enumerate() {
            if let Some((piece, lane)) = lanes[first + at] {
                *pick = lane
                    .checked_sub(first)
                    .filter(|&k| piece == a && k < WORDS)?;
            }
        }
        if picks != [0, 1, 2, 3] {
            value = plan.step(VecOp::with(op, selection(picks)), value, Input::Nothing);
        }
    }
    Some(plan)
}

/// The even or the odd lanes of `x`, then those of `y`, by a pack of lanes
/// that it leaves as they are.
fn packed(bytes: &Bytes, (x, y): (u64, u64), unsigned: bool) -> Option<Plan> {
    for (size, odd) in [(1, false), (1, true), (2, false), (2, true)] {
        let lane = |at: usize| {
            let from = if at < BYTES / 2 { x } else { y };
            let lane = at % (BYTES / 2) / size * 2 + usize::from(odd);
            Some((from, lane * size + at % size))
        };
        if !comes(bytes, lane) {
            continue;
        }
        let mut plan = Plan::new();
        let mut half = |piece| {
            let piece = Input::Piece(piece);
            let by = |op| VecOp::with(op, 8 * size as u8);
            match (size, odd) {
                (1, true) => plan.step(by(VectorOp::Psrlwi), piece, Input::Nothing),
                (2, true) => plan.step(by(VectorOp::Psradi), piece, Input::Nothing),
                (2, false) if !unsigned => {
                    let high = plan.step(by(VectorOp::Pslldi), piece, Input::Nothing);
                    plan.step(by(VectorOp::Psradi), high, Input::Nothing)
                }
                _ => {
                    let low = (1u128 << (8 * size)) - 1;
                    let ones = u128::MAX / ((1 << (16 * size)) - 1);
                    plan.step(VecOp::new(VectorOp::Pand), piece, Input::Bits(low * ones))
                }
            }
        };
        let first = half(x);
        let second = if x == y { first } else { half(y) };
        let op = match (size, odd) {
            (1, _) => VectorOp::Packuswb,
            (_, false) if unsigned => VectorOp::Packusdw,
            _ => VectorOp::Packssdw,
        };
        plan.step(VecOp::new(op), first, second);
        return Some(plan);
    }
    None
}

/// Bytes that all stay in their place, of `a` or `b`.
fn chosen(bytes: &Bytes, (a, b): (u64, u64)) -> Option<Plan> {
    let mut mask = 0;
    for (at, place) in bytes.iter().enumerate() {
        match place {
            Some((piece, byte)) if *byte != at || *piece != a && *piece != b => return None,
            Some((piece, _)) if *piece == b => mask |= 0xff << (8 * at),
            _ => {}
        }
    }
    let mut plan = Plan::new();
    let mask = Input::Bits(mask);
    let from_b = plan.step(VecOp::new(VectorOp::Pand), Input::Piece(b), mask);
    let from_a = plan.step(VecOp::new(VectorOp::Pandn), mask, Input::Piece(a));
    plan.step(VecOp::new(VectorOp::Por), from_a, from_b);
    Some(plan)
}

/// The bytes of `y` and then `x` behind some first ones.
fn shifted(bytes: &Bytes, (x, y): (u64, u64)) -> Option<Plan> {
    let by = (1..BYTES).find(|&by| comes(bytes, |at| Some(joined((x, y), by, at))))?;
    let mut plan = Plan::new();
    let op = |op, by: usize| VecOp::with(op, by as u8);
    let low = plan.step(op(VectorOp::Psrldq, by), Input::Piece(y), Input::Nothing);
    let left = op(VectorOp::Pslldq, BYTES - by);
    let high = plan.step(left, Input::Piece(x), Input::Nothing);
    plan.step(VecOp::new(VectorOp::Por), low, high);
    Some(plan)
}

/// The bytes of each of `pieces` in their places, zeros between them, and
/// the union.
fn gathered(bytes: &Bytes, pieces: &[u64]) -> Plan {
    const ZERO: u128 = 0x80;
    let mut plan = Plan::new();
    let mut all = None;
    for &piece in pieces {
        let control = (0..BYTES).fold(0, |control, at| {
            let byte = match bytes[at] {
                Some((from, byte)) if from == piece => byte as u128,
                _ => ZERO,
            };
            control | byte << (8 * at)
        });
        let pshufb = VecOp::new(VectorOp::Pshufb);
        let moved = plan.step(pshufb, Input::Piece(piece), Input::Bits(control));
        all = Some(match all {
            None => moved,
            Some(others) => plan.step(VecOp::new(VectorOp::Por), others, moved),
        });
    }
    plan
}
