//! Values of two words that pass through the code as one `i128`.
//!
//! The Rust frontend passes a slice, a string or another value of two words
//! as one `i128`: it widens both words, shifts one of them and joins them.
//! What receives the value shifts and truncates it again. None of this needs
//! code if every reader takes the words themselves, in their own registers.

use super::function_ir_h::for_each_operand_const;
use super::lowir_instruction_h::{Instruction, TempId, Value, convert_source_type, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, TypeKind, ValueKind, integer_bits};
use crate::compat::{BadAlloc, vector};

/// Half of an `i128`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Word {
    Constant(u64),
    Temp(TempId),
}

/// The low word and the high word.
pub(super) type WordPair = [Word; 2];

/// How often the search starts again without the values it could not split.
const ROUNDS: u32 = 3;

#[derive(Default)]
pub struct Words {
    /// The words that every reader of a temporary takes in its place.
    pairs: Vec<Option<WordPair>>,
    /// The temporaries that a parameter or the result of a call sets, one for
    /// each half that is read.
    received: Vec<[TempId; 2]>,
    /// Temporaries that are another name for a word.
    names: Vec<(TempId, TempId)>,
    /// The instructions that need no code.
    elided: Vec<bool>,
}

/// The instructions of `body` in the order of its layout.
fn instructions(body: &FunctionBody) -> impl Iterator<Item = (usize, &Instruction)> {
    body.layout.iter().flat_map(move |&block| {
        let first = body.blocks[block as usize].first;
        let at = |id: u32| (id != kNoId).then_some(id as usize);
        std::iter::successors(at(first), move |&id| at(body.instructions[id].next))
            .map(|id| (id, &body.instructions[id]))
    })
}

fn is_pair(body: &FunctionBody, temp: TempId) -> bool {
    body.temps[temp as usize].r#type.kind() == TypeKind::I128
}

/// Whether `inst` is the operation `op` of an `i128` by exactly one word.
fn shifts_by_word(body: &FunctionBody, inst: &Instruction, op: BinaryOp) -> bool {
    inst.op == Opcode::Binary
        && inst.sub == op.0
        && inst.r#type.kind() == TypeKind::I128
        && inst.ops[1].is(ValueKind::Integer)
        && {
            let count = body.literals[inst.ops[1].index as usize];
            (count.low, count.high) == (64, 0)
        }
}

/// Whether `inst` truncates an `i128` to a word.
fn takes_word(inst: &Instruction) -> bool {
    inst.op == Opcode::Convert
        && inst.sub == ConvertOp::Trunc.0
        && integer_bits(inst.r#type.kind()) == 64
        && convert_source_type(inst).kind() == TypeKind::I128
        && inst.ops[0].is(ValueKind::Temp)
}

/// Whether the code for `inst` reads its `i128` operands word by word. The
/// product of two widened words has a shorter form of its own.
fn reads_words(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Binary => inst.sub != BinaryOp::Mul.0,
        Opcode::Convert => inst.sub == ConvertOp::Trunc.0,
        Opcode::Unary | Opcode::Compare | Opcode::Copy => true,
        Opcode::Store | Opcode::Call | Opcode::Return => true,
        _ => false,
    }
}

fn join(a: Word, b: Word) -> Option<Word> {
    match (a, b) {
        (Word::Constant(a), Word::Constant(b)) => Some(Word::Constant(a | b)),
        (Word::Constant(0), word) | (word, Word::Constant(0)) => Some(word),
        _ => (a == b).then_some(a),
    }
}

impl Words {
    pub fn find(body: &FunctionBody) -> Result<Self, BadAlloc> {
        let count = body.temps.len();
        if !(0..count as u32).any(|temp| is_pair(body, temp)) {
            return Ok(Self::default());
        }
        let mut whole = Vec::new();
        vector::resize(&mut whole, count, false)?;
        for round in 0..=ROUNDS {
            if round == ROUNDS {
                whole.fill(true);
            }
            let mut words = Self::default();
            vector::resize(&mut words.pairs, count, None)?;
            vector::resize(&mut words.received, count, [kNoId; 2])?;
            vector::resize(&mut words.elided, body.instructions.len(), false)?;
            words.split(body, &whole)?;
            words.compose(body)?;
            words.elide(body)?;
            if words.settled(body, &mut whole)? {
                return Ok(words);
            }
        }
        Ok(Self::default())
    }

    /// Finds the halves that are read of each parameter and each result of a
    /// call, except for those that `whole` lists.
    fn split(&mut self, body: &FunctionBody, whole: &[bool]) -> Result<(), BadAlloc> {
        let arrives = |value: Value| {
            let index = value.index as usize;
            value.is(ValueKind::Temp)
                && !whole[index]
                && (value.index < body.parameter_count
                    || body.instructions[body.temps[index].def as usize].op == Opcode::Call)
        };
        for (id, inst) in instructions(body) {
            if !takes_word(inst) || inst.result == kNoId {
                continue;
            }
            let source = inst.ops[0];
            let (root, half) = if arrives(source) {
                (source, 0)
            } else if source.index >= body.parameter_count
                && let shift = &body.instructions[body.temps[source.index as usize].def as usize]
                && shifts_by_word(body, shift, BinaryOp::UShr)
                && arrives(shift.ops[0])
            {
                (shift.ops[0], 1)
            } else {
                continue;
            };
            let word = &mut self.received[root.index as usize][half];
            if *word == kNoId {
                *word = inst.result;
            } else {
                vector::push(&mut self.names, (inst.result, *word))?;
            }
            self.elided[id] = true;
        }
        for (pair, &[low, high]) in self.pairs.iter_mut().zip(&self.received) {
            if low != kNoId && high != kNoId {
                *pair = Some([Word::Temp(low), Word::Temp(high)]);
            }
        }
        Ok(())
    }

    /// The word of `value` in the given half, if it is known.
    fn half(&self, body: &FunctionBody, value: Value, half: usize) -> Option<Word> {
        if value.is(ValueKind::Integer) {
            let bits = body.literals[value.index as usize];
            return Some(Word::Constant([bits.low, bits.high][half]));
        }
        if !value.is(ValueKind::Temp) {
            return None;
        }
        let received = self.received[value.index as usize][half];
        if received != kNoId {
            return Some(Word::Temp(received));
        }
        self.pairs[value.index as usize].map(|pair| pair[half])
    }

    /// Finds the words of the values that are made from words.
    fn compose(&mut self, body: &FunctionBody) -> Result<(), BadAlloc> {
        for (id, inst) in instructions(body) {
            if inst.result == kNoId || self.elided[id] {
                continue;
            }
            let source = inst.ops[0];
            if takes_word(inst) {
                if let Some(Word::Temp(word)) = self.half(body, source, 0) {
                    vector::push(&mut self.names, (inst.result, word))?;
                    self.elided[id] = true;
                }
                continue;
            }
            if !is_pair(body, inst.result) {
                continue;
            }
            let both = |low: Option<Word>, high: Option<Word>| Some([low?, high?]);
            let zero = Some(Word::Constant(0));
            let pair = if inst.op == Opcode::Copy {
                both(self.half(body, source, 0), self.half(body, source, 1))
            } else if inst.op == Opcode::Convert
                && inst.sub == ConvertOp::ZExt.0
                && integer_bits(convert_source_type(inst).kind()) == 64
            {
                match source.kind {
                    ValueKind::Temp => both(Some(Word::Temp(source.index)), zero),
                    ValueKind::Integer => both(self.half(body, source, 0), zero),
                    _ => None,
                }
            } else if shifts_by_word(body, inst, BinaryOp::Shl) {
                both(zero, self.half(body, source, 0))
            } else if shifts_by_word(body, inst, BinaryOp::UShr) {
                both(self.half(body, source, 1), zero)
            } else if inst.op == Opcode::Binary && inst.sub == BinaryOp::Or.0 {
                let half = |k| {
                    join(
                        self.half(body, source, k)?,
                        self.half(body, inst.ops[1], k)?,
                    )
                };
                both(half(0), half(1))
            } else {
                None
            };
            if pair.is_some() {
                self.pairs[inst.result as usize] = pair;
            }
        }
        Ok(())
    }

    /// Keeps the words of the values that are only read word by word. Such a
    /// value needs neither code nor a place in the frame.
    fn elide(&mut self, body: &FunctionBody) -> Result<(), BadAlloc> {
        for (id, inst) in instructions(body) {
            if self.elided[id] || reads_words(inst) {
                continue;
            }
            for_each_operand_const::<BadAlloc>(body, inst, |value| {
                if value.is(ValueKind::Temp) {
                    self.pairs[value.index as usize] = None;
                }
                Ok(())
            })?;
        }
        for (id, inst) in instructions(body) {
            self.elided[id] |= inst.op != Opcode::Call
                && inst.result != kNoId
                && self.pairs[inst.result as usize].is_some();
        }
        Ok(())
    }

    /// Whether nothing reads a split value whole. `whole` learns the others.
    fn settled(&self, body: &FunctionBody, whole: &mut [bool]) -> Result<bool, BadAlloc> {
        let mut settled = true;
        for (id, inst) in instructions(body) {
            if self.elided[id] {
                continue;
            }
            for_each_operand_const::<BadAlloc>(body, inst, |value| {
                let index = value.index as usize;
                if value.is(ValueKind::Temp)
                    && self.received[index] != [kNoId; 2]
                    && self.pairs[index].is_none()
                {
                    whole[index] = true;
                    settled = false;
                }
                Ok(())
            })?;
        }
        Ok(settled)
    }

    /// The words to read in place of `value`.
    pub(super) fn of(&self, value: Value) -> Option<WordPair> {
        if value.is(ValueKind::Temp) {
            self.pairs.get(value.index as usize).copied().flatten()
        } else {
            None
        }
    }

    /// The temporaries that an instruction reads for its operand `value`.
    #[inline(always)]
    pub fn read(&self, value: Value) -> [Value; 2] {
        match self.of(value) {
            None => [value, Value::none()],
            Some(pair) => pair.map(|word| match word {
                Word::Temp(temp) => Value::temp(temp),
                Word::Constant(_) => Value::none(),
            }),
        }
    }

    /// The temporaries that take the halves of the parameter or result `temp`.
    #[inline(always)]
    pub fn received(&self, temp: TempId) -> Option<[TempId; 2]> {
        let words = *self.received.get(temp as usize)?;
        (words != [kNoId; 2]).then_some(words)
    }

    /// The parameters and results whose halves have temporaries.
    pub fn received_temps(&self) -> impl Iterator<Item = TempId> {
        (0..self.received.len() as u32).filter(|&temp| self.received(temp).is_some())
    }

    #[inline(always)]
    pub fn elided(&self, inst: usize) -> bool {
        self.elided.get(inst) == Some(&true)
    }

    /// Adds the other names of words to the names in `aliases`.
    pub(super) fn add_names(&self, aliases: &mut Vec<u32>, temps: usize) -> Result<(), BadAlloc> {
        if self.names.is_empty() {
            return Ok(());
        }
        if aliases.is_empty() {
            vector::reserve(aliases, temps)?;
            aliases.extend(0..temps as u32);
        }
        for &(name, word) in &self.names {
            aliases[name as usize] = word;
        }
        for temp in 0..temps {
            let mut named = aliases[temp];
            while aliases[named as usize] != named {
                named = aliases[named as usize];
            }
            aliases[temp] = named;
        }
        Ok(())
    }
}
