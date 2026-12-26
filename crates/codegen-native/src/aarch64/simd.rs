//! Assembles the floating-point and Advanced SIMD instructions. The
//! operands of a line are read first, then the rows that [`table::ROWS`]
//! has for the instruction's name are tried until one takes them.

#[path = "simd/operands.rs"]
mod operands;
#[path = "simd/table.rs"]
mod table;

use super::{
    aarch64_assembler_h::{AssemblyFeatures, AssemblyWord, Extension},
    assembly_module_expression_h::ExpressionSymbols,
    assembly_module_text_h::{ModuleCursor, ModuleError},
    assembly_parser_h::SymbolLookup,
};
use crate::compat::byte_string::ByteString;
use operands::{Address, List, Operand, Vector};
use table::Row;

/// What the operands of an instruction are. `T` stands for an arrangement
/// such as `4s`; an instruction that takes it takes a scalar register of
/// the same element too where its row says so.
#[derive(Clone, Copy)]
pub(super) enum Form {
    /// Registers by their written arrangement, and what else [`exact`]
    /// describes.
    Exact(&'static str),
    /// `T, T, T`.
    Same,
    /// [`Form::Same`] with its two sources the other way round.
    Swapped,
    /// Three whole registers, as `8b` or `16b`.
    Bytes,
    /// `T, T`.
    Unary,
    /// `T, T, #0`.
    Zero,
    /// `T, T, T[lane]`.
    Lane,
    /// Two narrow sources and a result of twice their width.
    Longer,
    /// The same with a lane as the second source.
    LongerLane,
    /// A source as wide as the result and a narrow one.
    Wider,
    /// Two sources and a result of half their width.
    Narrower,
    /// One source and a result of half its width.
    Narrow,
    /// Sums of neighbors, half as many as the source has lanes.
    PairLonger,
    /// All lanes into a scalar, of the same width or twice that.
    Across,
    AcrossLonger,
    /// `T, T, #count` to the left (from 0) or to the right (from 1).
    ShiftLeft,
    ShiftRight,
    /// A shift into lanes of half or twice the width, without a count, or
    /// by the whole width.
    ShiftNarrow,
    ShiftLong,
    Extend,
    ShiftWhole,
    /// `T, T, T` for more than one lane.
    Permute,
    /// `T, T, T, #first`.
    Extract,
    /// `T, {tables}, T`.
    Lookup,
    /// A lane, or a general register, into all lanes.
    Duplicate,
    /// A lane or a general register into a lane.
    Insert,
    /// A lane into a general register.
    Element,
    /// A whole register, whatever its lanes are called.
    Move,
    /// `T, #byte, lsl #shift`, or `msl`.
    Modified,
    /// The floating-point counterparts.
    Float,
    FloatSwapped,
    FloatUnary,
    FloatZero,
    FloatLane,
    /// A pair, or all four or eight lanes, into a scalar.
    FloatAcross(u32),
    FloatImmediate,
    /// `T, T, #fraction bits`.
    FixedPoint,
    /// Complex numbers: `T, T, T, #rotation`, which starts at the first
    /// and goes up in steps of the second.
    Rotated(u32, u32),
    RotatedLane,
    /// Scalars only: one to three sources, comparisons and a selection.
    FloatScalar(usize),
    Compare,
    CompareIf,
    FloatSelect,
    /// Between a floating-point and a general register.
    ToInteger,
    FromInteger,
    ToFixed,
    FromFixed,
}

/// The half of a register pair of names that ends in `2` works on the upper
/// half of its narrow register.
#[derive(Clone, Copy)]
struct Upper(bool);

impl Upper {
    /// Whether `narrow` has the lanes that the name asks for: all in the
    /// lower half, or the upper ones of sixteen bytes.
    fn takes(self, narrow: Vector) -> bool {
        narrow.wide() == self.0
    }
}

/// Fields that an instruction adds to its row's encoding, if it takes the
/// operands.
type Fields = Option<u32>;

const SCALAR: u32 = 0x5000_0000;
const QUAD: u32 = 1 << 30;

fn registers(numbers: &[u32]) -> u32 {
    (numbers.iter().zip([0, 5, 16, 10])).fold(0, |bits, (&number, at)| bits | number << at)
}

impl Row {
    fn takes(&self, size: u32, scalar: bool) -> bool {
        let sizes = if scalar { self.scalars } else { self.sizes };
        size < 4 && sizes >> size & 1 != 0
    }

    /// The arrangement field of an integer instruction on `of`.
    fn shape(&self, of: Vector) -> Fields {
        let plain = of.scalar || of.wide() || of.size < 3;
        (plain && self.takes(of.size, of.scalar) && of.fills()).then(|| {
            let mode = match of.scalar {
                true => SCALAR,
                false => of.quad(),
            };
            mode | of.size << 22
        })
    }

    /// The encoding for floating-point lanes of `of`. Half-precision ones
    /// have a group of instructions of their own, `half`, with the same
    /// operation bits.
    fn float(&self, of: Vector, half: u32) -> Fields {
        let plain = of.scalar || of.wide() || of.size < 3;
        if !self.takes(of.size, of.scalar) || !plain || !of.fills() {
            return None;
        }
        let mode = match of.scalar {
            true => SCALAR,
            false => of.quad(),
        };
        Some(match of.size {
            1 => half | mode,
            size => self.bits | mode | (size & 1) << 22,
        })
    }

    /// The encoding for a scalar of `size`.
    fn scalar(&self, of: Vector) -> Fields {
        const KINDS: [u32; 4] = [0, 3 << 22, 0, 1 << 22];
        (of.scalar && self.takes(of.size, true)).then(|| self.bits | KINDS[of.size as usize])
    }

    /// Whether the instruction calculates with floating-point numbers, for
    /// which half precision is an extension.
    fn calculates(&self) -> bool {
        use Form::*;
        let vectors = matches!(
            self.form,
            Float | FloatSwapped | FloatUnary | FloatZero | FloatLane | FloatAcross(_)
        );
        let chooses = matches!(self.form, Compare | CompareIf | FloatSelect);
        let converts = matches!(self.form, ToInteger | FromInteger | ToFixed | FromFixed);
        let others = matches!(
            self.form,
            FloatImmediate | FixedPoint | Rotated(..) | RotatedLane | FloatScalar(_)
        );
        vectors || chooses || converts || others
    }

    fn encode(&self, operands: &[Operand], upper: Upper) -> Fields {
        use Form::*;
        match self.form {
            Exact(shapes) => exact(shapes, operands).map(|fields| self.bits | fields),
            Same | Swapped | Permute | Bytes => self.same(operands),
            Unary | Zero => self.unary(operands),
            Lane | LongerLane => self.lane(operands, upper),
            Longer | Wider | Narrower => self.three_widths(operands, upper),
            Narrow | PairLonger | Across | AcrossLonger | ShiftWhole => {
                self.two_widths(operands, upper)
            }
            ShiftLeft | ShiftRight | ShiftNarrow | ShiftLong | Extend | FixedPoint => {
                self.shift(operands, upper)
            }
            Extract | Lookup => self.bytes(operands),
            Duplicate | Insert | Element | Move => self.copy(operands),
            Modified => self.modified(operands),
            Float | FloatSwapped | FloatUnary | FloatZero | FloatLane | FloatAcross(_) => {
                self.floats(operands)
            }
            Rotated(..) | RotatedLane => self.rotated(operands),
            FloatImmediate => self.float_immediate(operands),
            FloatScalar(_) | Compare | CompareIf | FloatSelect => self.scalars(operands),
            ToInteger | FromInteger | ToFixed | FromFixed => self.converted(operands),
        }
    }

    fn same(&self, operands: &[Operand]) -> Fields {
        let &[Operand::Vector(d), Operand::Vector(n), Operand::Vector(m)] = operands else {
            return None;
        };
        if !d.like(n) || !d.like(m) || matches!(self.form, Form::Permute) && d.lanes < 2 {
            return None;
        }
        let (n, m) = match self.form {
            Form::Swapped => (m, n),
            _ => (n, m),
        };
        Some(self.bits | self.shape(d)? | registers(&[d.number, n.number, m.number]))
    }

    fn unary(&self, operands: &[Operand]) -> Fields {
        let (d, n) = match (self.form, operands) {
            (Form::Unary, &[Operand::Vector(d), Operand::Vector(n)]) => (d, n),
            (
                Form::Zero,
                &[
                    Operand::Vector(d),
                    Operand::Vector(n),
                    Operand::Immediate(0),
                ],
            ) => (d, n),
            _ => return None,
        };
        // Names whose size field tells instructions apart have it in their
        // bits, for one size.
        let shape = match self.sizes {
            1 => self.shape(d)? & !(3 << 22),
            4 => self.shape(d)? & QUAD | 2 << 22,
            _ => self.shape(d)?,
        };
        d.like(n)
            .then(|| self.bits | shape | registers(&[d.number, n.number]))
    }

    /// The index and register fields of lane `m` as a source.
    fn lane_fields(m: operands::Lane, size: u32) -> Fields {
        if m.group != 0 || m.size != size {
            return None;
        }
        let (high, low, extra, registers) = match size {
            1 => (m.index >> 2, m.index >> 1 & 1, m.index & 1, 16),
            2 => (m.index >> 1, m.index & 1, 0, 32),
            _ => (m.index, 0, 0, 32),
        };
        (m.number < registers).then_some(high << 11 | low << 21 | extra << 20 | m.number << 16)
    }

    fn lane(&self, operands: &[Operand], upper: Upper) -> Fields {
        let &[Operand::Vector(d), Operand::Vector(n), Operand::Lane(m)] = operands else {
            return None;
        };
        let fits = match self.form {
            Form::Lane => d.like(n),
            _ => d.is_twice(n) && upper.takes(n),
        };
        let shape = self.shape(n)?;
        let lane = Row::lane_fields(m, n.size)?;
        fits.then(|| self.bits | shape | lane | registers(&[d.number, n.number]))
    }

    fn three_widths(&self, operands: &[Operand], upper: Upper) -> Fields {
        let &[Operand::Vector(d), Operand::Vector(n), Operand::Vector(m)] = operands else {
            return None;
        };
        let (narrow, fits) = match self.form {
            Form::Longer => (n, d.is_twice(n) && n.like(m)),
            Form::Wider => (m, d.like(n) && d.is_twice(m)),
            _ => (d, n.is_twice(d) && n.like(m)),
        };
        if !fits || !upper.takes(narrow) {
            return None;
        }
        Some(self.bits | self.shape(narrow)? | registers(&[d.number, n.number, m.number]))
    }

    fn two_widths(&self, operands: &[Operand], upper: Upper) -> Fields {
        let (d, n, shift) = match *operands {
            [Operand::Vector(d), Operand::Vector(n)] => (d, n, None),
            [
                Operand::Vector(d),
                Operand::Vector(n),
                Operand::Immediate(shift),
            ] => (d, n, Some(shift)),
            _ => return None,
        };
        let whole = matches!(self.form, Form::ShiftWhole);
        if shift != whole.then_some(8 << n.size) {
            return None;
        }
        let (narrow, fits) = match self.form {
            Form::Narrow => (d, n.is_twice(d) && upper.takes(d)),
            Form::ShiftWhole => (n, d.is_twice(n) && upper.takes(n)),
            Form::PairLonger => (
                n,
                !d.scalar && d.size == n.size + 1 && d.lanes * 2 == n.lanes,
            ),
            form => {
                let size = n.size + u32::from(matches!(form, Form::AcrossLonger));
                (n, d.scalar && d.size == size && n.lanes > 2)
            }
        };
        fits.then_some(())?;
        Some(self.bits | self.shape(narrow)? | registers(&[d.number, n.number]))
    }

    fn shift(&self, operands: &[Operand], upper: Upper) -> Fields {
        let (d, n, count) = match *operands {
            [Operand::Vector(d), Operand::Vector(n)] if matches!(self.form, Form::Extend) => {
                (d, n, 0)
            }
            [
                Operand::Vector(d),
                Operand::Vector(n),
                Operand::Immediate(count),
            ] => (d, n, u32::try_from(count).ok()?),
            _ => return None,
        };
        let (of, fits) = match self.form {
            Form::ShiftNarrow => (d, n.is_twice(d) && upper.takes(d)),
            Form::ShiftLong | Form::Extend => (n, d.is_twice(n) && upper.takes(n)),
            _ => (d, d.like(n)),
        };
        let width = 8 << of.size;
        let left = matches!(self.form, Form::ShiftLeft | Form::ShiftLong | Form::Extend);
        let field = match left {
            true if count < width => width + count,
            false if (1..=width).contains(&count) => 2 * width - count,
            _ => return None,
        };
        let shape = self.shape(of)? & !(3 << 22);
        fits.then(|| self.bits | shape | field << 16 | registers(&[d.number, n.number]))
    }

    fn bytes(&self, operands: &[Operand]) -> Fields {
        let (d, fields) = match *operands {
            [
                Operand::Vector(d),
                Operand::Vector(n),
                Operand::Vector(m),
                Operand::Immediate(at),
            ] if d.like(n) && d.like(m) && at < u64::from(d.lanes) => (
                d,
                (at as u32) << 11 | registers(&[d.number, n.number, m.number]),
            ),
            [Operand::Vector(d), Operand::List(n), Operand::Vector(m)]
                if d.like(m) && n.index.is_none() && n.of.size == 0 && n.of.wide() =>
            {
                let count = n.count - 1;
                (
                    d,
                    count << 13 | registers(&[d.number, n.of.number, m.number]),
                )
            }
            _ => return None,
        };
        Some(self.bits | self.shape(d)? | fields)
    }

    fn copy(&self, operands: &[Operand]) -> Fields {
        let place = |size: u32, index: u32| (2 * index + 1) << size << 16;
        Some(match (self.form, operands) {
            (Form::Duplicate, &[Operand::Vector(d), Operand::Lane(n)])
                if d.size == n.size && n.group == 0 =>
            {
                let shape = self.shape(d)? & !(3 << 22);
                self.bits | shape | place(n.size, n.index) | registers(&[d.number, n.number])
            }
            (Form::Duplicate, &[Operand::Vector(d), Operand::General(n)])
                if !d.scalar && n.holds(d.size) =>
            {
                let shape = self.shape(d)? & !(3 << 22);
                self.bits | 0x800 | shape | place(d.size, 0) | registers(&[d.number, n.number])
            }
            (Form::Insert, &[Operand::Lane(d), Operand::General(n)])
                if d.group == 0 && n.holds(d.size) =>
            {
                self.bits | place(d.size, d.index) | registers(&[d.number, n.number])
            }
            (Form::Insert, &[Operand::Lane(d), Operand::Lane(n)])
                if d.size == n.size && d.group == 0 && n.group == 0 =>
            {
                let from = n.index << n.size << 11;
                0x6e00_0400 | place(d.size, d.index) | from | registers(&[d.number, n.number])
            }
            (Form::Element, &[Operand::General(d), Operand::Lane(n)])
                if n.group == 0 && self.takes(n.size, false) && !d.stack =>
            {
                let signed = self.sizes & 8 == 0;
                let fits = match signed {
                    true => d.wide || n.size < 2,
                    false => d.wide == (n.size == 3),
                };
                fits.then_some(())?;
                let wide = u32::from(d.wide) * QUAD;
                self.bits | wide | place(n.size, n.index) | registers(&[d.number, n.number])
            }
            (Form::Move, &[Operand::Vector(d), Operand::Vector(n)]) if d.like(n) => {
                d.fills().then_some(())?;
                self.bits | d.quad() | registers(&[d.number, n.number, n.number])
            }
            _ => return None,
        })
    }

    fn modified(&self, operands: &[Operand]) -> Fields {
        let (d, value, shift, ones) = match *operands {
            [Operand::Vector(d), Operand::Immediate(value)] => (d, value, 0, false),
            [
                Operand::Vector(d),
                Operand::Immediate(value),
                Operand::Shift { ones, count },
            ] => (d, value, count, ones),
            _ => return None,
        };
        let inverted = self.bits & 1 << 29;
        let logic = self.bits & 1 << 12;
        // A doubleword's bytes are zeros or ones, a bit for each.
        if d.size == 3 {
            let bytes = (0..8).map(|at| (value >> (8 * at) & 255, at));
            let mut byte = 0;
            for (bits, at) in bytes {
                match bits {
                    0 => {}
                    255 => byte |= 1u32 << at,
                    _ => return None,
                }
            }
            let shape = self.shape(d)? & !(3 << 22) & !(SCALAR & !QUAD);
            let shape = if d.scalar { 0 } else { shape };
            return (operands.len() == 2)
                .then(|| 0x2f00_e400 | shape | immediate_fields(byte) | d.number);
        }
        let limit = if ones { 16 } else { (8 << d.size) - 8 };
        if value > 255 || shift % 8 != 0 || shift > limit {
            return None;
        }
        let mode = match (d.size, ones) {
            (0, false) => 14,
            (1, false) => 8 + shift / 4,
            (2, false) => shift / 4,
            (2, true) if shift != 0 && logic == 0 => 12 + (shift / 8 - 1),
            _ => return None,
        };
        let shape = self.shape(d)? & QUAD;
        Some(
            0x0f00_0400
                | inverted
                | logic
                | shape
                | mode << 12
                | immediate_fields(value as u32)
                | d.number,
        )
    }

    fn floats(&self, operands: &[Operand]) -> Fields {
        const THREE: u32 = 0x0e40_0400;
        const TWO: u32 = 0x0e78_0800;
        let choice = self.bits & 0x2080_0000;
        let fields = match (self.form, operands) {
            (Form::FloatAcross(lanes), &[Operand::Vector(d), Operand::Vector(n)]) => {
                let fits = match lanes {
                    2 => n.lanes == 2,
                    _ => n.size == 1 && n.lanes > 2 || n.size == 2 && n.lanes == 4,
                };
                if !fits || !d.scalar || d.size != n.size || !self.takes(n.size, false) {
                    return None;
                }
                let bits = match n.size {
                    1 => self.bits & !(1 << 29),
                    size => self.bits | (size & 1) << 22,
                };
                let quad = if lanes == 2 { 0 } else { n.quad() };
                return Some(bits | quad | registers(&[d.number, n.number]));
            }
            (Form::FloatLane, &[Operand::Vector(d), Operand::Vector(n), Operand::Lane(m)])
                if d.like(n) =>
            {
                let bits = self.float(d, self.bits)?;
                let size = u32::from(d.size > 1) << 23;
                let lane = Row::lane_fields(m, d.size)?;
                return Some(bits | size | lane | registers(&[d.number, n.number]));
            }
            (
                Form::Float | Form::FloatSwapped,
                &[Operand::Vector(d), Operand::Vector(n), Operand::Vector(m)],
            ) if d.like(n) && d.like(m) => {
                let (n, m) = match self.form {
                    Form::FloatSwapped => (m, n),
                    _ => (n, m),
                };
                let half = THREE | choice | self.bits & 0x3800;
                self.float(d, half)? | registers(&[d.number, n.number, m.number])
            }
            (Form::FloatUnary, &[Operand::Vector(d), Operand::Vector(n)]) if d.like(n) => {
                let half = TWO | choice | self.bits & 0x1f000;
                self.float(d, half)? | registers(&[d.number, n.number])
            }
            (
                Form::FloatZero,
                &[
                    Operand::Vector(d),
                    Operand::Vector(n),
                    Operand::Immediate(0),
                ]
                | &[Operand::Vector(d), Operand::Vector(n), Operand::Float(0.0)],
            ) if d.like(n) => {
                let half = TWO | choice | self.bits & 0x1f000;
                self.float(d, half)? | registers(&[d.number, n.number])
            }
            _ => return None,
        };
        Some(fields)
    }

    fn rotated(&self, operands: &[Operand]) -> Fields {
        let (&Operand::Immediate(rotation), sources) = operands.split_last()? else {
            return None;
        };
        let turn = |first: u32, step: u32| {
            let from = u32::try_from(rotation).ok()?.checked_sub(first)?;
            (rotation < 360 && from.is_multiple_of(step)).then_some(from / step)
        };
        match (self.form, sources) {
            (
                Form::Rotated(first, step),
                &[Operand::Vector(d), Operand::Vector(n), Operand::Vector(m)],
            ) if d.like(n) && d.like(m) && !d.scalar => {
                let at = if step == 180 { 12 } else { 11 };
                let turned = turn(first, step)? << at;
                Some(
                    self.bits
                        | self.shape(d)?
                        | turned
                        | registers(&[d.number, n.number, m.number]),
                )
            }
            (Form::RotatedLane, &[Operand::Vector(d), Operand::Vector(n), Operand::Lane(m)])
                if d.like(n) && !d.scalar && m.size == d.size && m.group == 0 =>
            {
                // The lane is a pair, so only half as many can be named.
                let index = match d.size {
                    1 if 2 * m.index < d.lanes => (m.index >> 1) << 11 | (m.index & 1) << 21,
                    2 if d.wide() && m.index < 2 => m.index << 11,
                    _ => return None,
                };
                let turned = turn(0, 90)? << 13;
                let sources = registers(&[d.number, n.number, m.number]);
                Some(self.bits | self.shape(d)? | index | turned | sources)
            }
            _ => None,
        }
    }

    fn float_immediate(&self, operands: &[Operand]) -> Fields {
        let value = match operands.get(1) {
            Some(&Operand::Float(value)) => value,
            Some(&Operand::Immediate(value)) => value as i64 as f64,
            _ => return None,
        };
        let &[Operand::Vector(d), _] = operands else {
            return None;
        };
        let byte = operands::float_byte(value)?;
        if d.scalar {
            return Some(self.scalar(d)? | byte << 13 | d.number);
        }
        let bits = match d.size {
            1 => 0x0f00_fc00,
            2 => 0x0f00_f400,
            3 if d.wide() => 0x2f00_f400,
            _ => return None,
        };
        Some(bits | d.quad() | immediate_fields(byte) | d.number)
    }

    fn scalars(&self, operands: &[Operand]) -> Fields {
        let &Operand::Vector(d) = operands.first()? else {
            return None;
        };
        let bits = self.scalar(d)?;
        let same = |operand: &Operand| match operand {
            Operand::Vector(of) if of.scalar && of.size == d.size => Some(of.number),
            _ => None,
        };
        match self.form {
            Form::FloatScalar(sources) if operands.len() == sources + 1 => {
                let mut numbers = [0; 4];
                for (number, operand) in numbers.iter_mut().zip(operands) {
                    *number = same(operand)?;
                }
                Some(bits | registers(&numbers))
            }
            Form::Compare => match &operands[1..] {
                [Operand::Immediate(0) | Operand::Float(0.0)] => Some(bits | 8 | d.number << 5),
                [m] => Some(bits | d.number << 5 | same(m)? << 16),
                _ => None,
            },
            Form::CompareIf => match &operands[1..] {
                [
                    m,
                    Operand::Immediate(flags @ 0..=15),
                    Operand::Condition(when),
                ] => Some(bits | d.number << 5 | same(m)? << 16 | when << 12 | *flags as u32),
                _ => None,
            },
            Form::FloatSelect => match &operands[1..] {
                [n, m, Operand::Condition(when)] => {
                    Some(bits | registers(&[d.number, same(n)?, same(m)?]) | when << 12)
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn converted(&self, operands: &[Operand]) -> Fields {
        let (first, second, count) = match *operands {
            [first, second] => (first, second, None),
            [first, second, Operand::Immediate(count)] => (first, second, Some(count)),
            _ => return None,
        };
        let (float, general, numbers) = match (first, second) {
            (Operand::General(d), Operand::Vector(n))
                if matches!(self.form, Form::ToInteger | Form::ToFixed) =>
            {
                (n, d, [d.number, n.number])
            }
            (Operand::Vector(d), Operand::General(n))
                if matches!(self.form, Form::FromInteger | Form::FromFixed) =>
            {
                (d, n, [d.number, n.number])
            }
            _ => return None,
        };
        let fraction = match (self.form, count) {
            (Form::ToInteger | Form::FromInteger, None) => 0,
            (Form::ToFixed | Form::FromFixed, Some(count)) => {
                let width = if general.wide { 64 } else { 32 };
                (1..=width).contains(&count).then_some(())?;
                (64 - count as u32) << 10
            }
            _ => return None,
        };
        let wide = u32::from(general.wide) << 31;
        let bits = self.scalar(float)?;
        (!general.stack).then(|| bits | wide | fraction | registers(&numbers))
    }
}

/// The eight bits of an immediate operand in their two fields.
fn immediate_fields(byte: u32) -> u32 {
    (byte & 0xe0) << 11 | (byte & 31) << 5
}

/// Matches operands against `shapes`: an arrangement, a scalar or general
/// register's letter, `d[1]` for that lane, `h[]`, `2h[]` or `4b[]` for a
/// lane that the instruction names, `s[]` for one of SM3's, `v[4]` for one
/// of four parts of a register, `{16b}` and `{2*8h}` for lists of one and
/// two registers, and `#` for six bits.
fn exact(shapes: &str, operands: &[Operand]) -> Fields {
    let mut fields = 0;
    let mut count = 0;
    for (shape, at) in shapes.split(' ').zip([0, 5, 16, 10]) {
        fields |= match *operands.get(count)? {
            Operand::Vector(of) if of.is(shape) => of.number << at,
            Operand::General(of) if !of.stack && shape == if of.wide { "x" } else { "w" } => {
                of.number << at
            }
            Operand::Lane(of) => match (shape, of.size, of.group) {
                ("d[1]", 3, 0) if of.index == 1 => of.number << at,
                ("h[]", 1, 0) => Row::lane_fields(of, 1)?,
                ("s[]", 2, 0) => of.number << at | of.index << 12,
                (_, 0, 1) => {
                    let parts: u32 = shape.strip_prefix("v[")?.strip_suffix(']')?.parse().ok()?;
                    let index = (of.index < parts).then_some(of.index)?;
                    of.number << at | index << (15 - parts.ilog2())
                }
                ("4b[]", 0, 4) | ("2h[]", 1, 2) => {
                    of.number << at | (of.index >> 1) << 11 | (of.index & 1) << 21
                }
                _ => return None,
            },
            Operand::List(List {
                of,
                count: listed,
                index: None,
            }) => {
                let shape = shape.strip_prefix('{')?.strip_suffix('}')?;
                let (registers, shape) = match shape.strip_prefix("2*") {
                    Some(shape) => (2, shape),
                    None => (1, shape),
                };
                (listed == registers && of.is(shape)).then_some(of.number << at)?
            }
            Operand::Immediate(value @ 0..=63) if shape == "#" => (value as u32) << 10,
            _ => return None,
        };
        count += 1;
    }
    (count == operands.len()).then_some(fields)
}

/// The loads and stores of whole structures and of one lane of them.
fn structure(name: &[u8], operands: &[Operand]) -> Option<(u32, i32)> {
    let load = name.starts_with(b"ld");
    let (&[Operand::List(list), Operand::Address(address)], &count) = (operands, name.get(2)?)
    else {
        return None;
    };
    let List {
        of,
        count: listed,
        index,
    } = list;
    let fields = u32::from(count - b'1');
    let all = name.len() == 4;
    let (bits, bytes) = match index {
        None if all && listed == fields + 1 => {
            let pattern = 6 | fields >> 1;
            let shape = of.quad() | (fields & 1) << 21 | pattern << 13 | of.size << 10;
            (0x0d00_0000 | shape, listed << of.size)
        }
        None if !all && (fields == 0 || listed == fields + 1 && (of.wide() || of.size < 3)) => {
            const LISTS: [u32; 4] = [7, 10, 6, 2];
            let pattern = match fields {
                0 => LISTS[listed as usize - 1],
                _ => [8, 4, 0][fields as usize - 1],
            };
            let shape = of.quad() | pattern << 12 | of.size << 10;
            (0x0c00_0000 | shape, listed * of.bytes())
        }
        Some(index) if !all && listed == fields + 1 => {
            let (pattern, size) = match of.size {
                0 => (0, 0),
                1 => (2, 0),
                2 => (4, 0),
                _ => (4, 1),
            };
            // The index is in the bits `Q`, `S` and `size` from the lane's
            // own size on.
            let place = index << of.size;
            let lane = (place >> 3) << 30 | (place >> 2 & 1) << 12 | (place & 3) << 10;
            let shape = (fields & 1) << 21 | (pattern | fields >> 1) << 13 | size << 10;
            (0x0d00_0000 | lane | shape, listed << of.size)
        }
        _ => return None,
    };
    let bits = bits | u32::from(load) << 22 | address.base << 5 | of.number;
    let Address { base, after } = address;
    Some(match after {
        None => (bits, 0),
        Some(operands::After::Bytes(by)) if by == u64::from(bytes) => {
            let change = if base == 31 { -(bytes as i32) } else { 0 };
            (bits | 1 << 23 | 31 << 16, change)
        }
        Some(operands::After::Register(by)) => {
            let change = if base == 31 { i32::MIN } else { 0 };
            (bits | 1 << 23 | by << 16, change)
        }
        Some(operands::After::Bytes(_)) => return None,
    })
}

fn is_structure(name: &[u8]) -> bool {
    let (Some(b"ld" | b"st"), Some(b'1'..=b'4')) = (name.get(..2), name.get(2)) else {
        return false;
    };
    name.len() == 3 || name.starts_with(b"ld") && name.get(3..) == Some(b"r")
}

fn rows_named(name: &[u8]) -> &'static [Row] {
    let rows = table::ROWS;
    let start = rows.partition_point(|row| row.name.as_bytes() < name);
    let end = rows.partition_point(|row| row.name.as_bytes() <= name);
    &rows[start..end]
}

/// The rows for `name`, or those of the instruction whose upper half `name`
/// is.
fn rows(name: &[u8]) -> (&'static [Row], Upper) {
    use Form::*;
    let own = rows_named(name);
    let Some(lower) = name.strip_suffix(b"2").filter(|_| own.is_empty()) else {
        return (own, Upper(false));
    };
    let rows = rows_named(lower);
    let halves = (rows.iter()).all(|row| {
        let widths = matches!(row.form, Longer | LongerLane | Wider | Narrower | Narrow);
        widths || matches!(row.form, ShiftNarrow | ShiftLong | ShiftWhole | Extend)
    });
    (if halves { rows } else { &[] }, Upper(true))
}

/// An error whose message is `parts` in a row.
fn fail(cursor: &ModuleCursor<'_>, parts: &[&[u8]]) -> ModuleError {
    let mut message = ByteString::new();
    for part in parts {
        if let Err(error) = message.append(part) {
            return error.into();
        }
    }
    cursor.fail(&message)
}

/// Whether `name` is an instruction of this table, where names that general
/// registers share need a floating-point or vector operand.
pub fn uses_simd(name: &[u8], cursor: &ModuleCursor<'_>) -> bool {
    const SHARED: [&[u8]; 25] = [
        b"abs", b"add", b"and", b"bic", b"cls", b"clz", b"cnt", b"eor", b"mov", b"mul", b"mvn",
        b"neg", b"orn", b"orr", b"rbit", b"rev16", b"rev32", b"rev64", b"smax", b"smin", b"smull",
        b"sub", b"umax", b"umin", b"umull",
    ];
    if is_structure(name) {
        return true;
    }
    match SHARED.contains(&name) {
        true => operands::name_vectors(cursor),
        false => !rows(name).0.is_empty(),
    }
}

pub fn assemble_simd(
    name: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
    features: &AssemblyFeatures,
) -> Result<AssemblyWord, ModuleError> {
    let operands = operands::operands(cursor, symbols)?;
    let vectors = (operands.iter()).any(|operand| match operand {
        Operand::Vector(of) => !of.scalar,
        Operand::Lane(_) | Operand::List(_) => true,
        _ => false,
    });
    if vectors && !features.neon || !features.fp {
        let missing: &[u8] = if vectors { b"simd" } else { b"fp" };
        return Err(fail(
            cursor,
            &[b"AArch64 ", name, b" requires the ", missing, b" extension"],
        ));
    }
    if is_structure(name) {
        if let Some((bits, change)) = structure(name, &operands) {
            let mut word = AssemblyWord::new(bits, 0, 0, 0);
            word.stack_change = change;
            return Ok(word);
        }
    } else {
        let (rows, upper) = rows(name);
        for row in rows {
            let Some(bits) = row.encode(&operands, upper) else {
                continue;
            };
            // These two extensions include their half-precision forms.
            let own = Extension::FAMINMAX.with(Extension::FP8);
            let halves = row.calculates()
                && row.needs.without(own) == row.needs
                && operands.iter().any(Operand::is_half);
            let needs = match halves {
                true => row.needs.with(Extension::FP16),
                false => row.needs,
            };
            if let Some(missing) = needs.missing(features.extensions) {
                let missing = missing.as_bytes();
                return Err(fail(
                    cursor,
                    &[b"AArch64 ", name, b" requires the ", missing, b" extension"],
                ));
            }
            return Ok(AssemblyWord::new(bits, 0, 0, 0));
        }
    }
    Err(fail(cursor, &[b"invalid operands for AArch64 ", name]))
}
