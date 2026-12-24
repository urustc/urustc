use super::super::scalar_fold_h::normalize_integer;
use super::*;

/// The words of one slot, by eightbyte.
#[derive(Clone, Copy, Default, PartialEq)]
struct Words {
    /// Moved whole somewhere, and read or written by its halves elsewhere.
    parted: u64,
    /// Used in a way that two halves cannot serve.
    refused: u64,
    /// Worth more as two values than as one.
    better: u64,
}

impl Words {
    /// What is known of the words in `covered`, as of words that start at
    /// `to` instead of `from`.
    fn moved(self, covered: u64, from: u64, to: u64) -> Self {
        let shift = |mask: u64| {
            let mask = mask & covered;
            if to >= from {
                mask.checked_shl((to - from) as u32).unwrap_or(0)
            } else {
                mask.checked_shr((from - to) as u32).unwrap_or(0)
            }
        };
        Self {
            parted: shift(self.parted),
            refused: shift(self.refused),
            better: shift(self.better),
        }
    }

    fn learn(&mut self, other: Self) {
        self.parted |= other.parted;
        self.refused |= other.refused;
        self.better |= other.better;
    }
}

/// A store to one half of a word.
#[derive(Clone, Copy)]
struct HalfStore {
    slot: SlotId,
    word: u32,
    block: BlockId,
    high: bool,
    /// The block of the store makes the value.
    made_here: bool,
}

/// The eightbytes from `first` to `end`, as far as a mask goes.
fn words_between(first: u64, end: u64) -> u64 {
    let below = |word: u64| {
        if word >= 64 {
            u64::MAX
        } else {
            (1 << word) - 1
        }
    };
    below(end.div_ceil(8)) & !below(first / 8)
}

fn is_half(f: &Field) -> bool {
    matches!(
        f.r#type.kind(),
        TypeKind::I32 | TypeKind::U32 | TypeKind::F32
    ) && f.offset.is_multiple_of(4)
}

fn is_word(f: &Field) -> bool {
    f.r#type.kind() == TypeKind::I64 && f.offset.is_multiple_of(8)
}

fn words_parted(facts: &SlotFacts) -> u64 {
    let whole = facts.wholes.iter().filter(|whole| whole.0 / 8 < 64);
    let whole = whole.fold(0, |words, whole| words | 1u64 << (whole.0 / 8));
    if whole == 0 || !facts.candidate.get() {
        return 0;
    }
    let halves = facts.fields.iter().filter(|f| is_half(f));
    halves.fold(0, |words, f| {
        words | whole & words_between(f.offset, f.offset + 4)
    })
}

fn words_refused(facts: &SlotFacts, size: u64) -> u64 {
    if !facts.indexed.is_empty() || size > 8 * u64::from(kMaxFields) {
        return u64::MAX;
    }
    let mut refused = 0;
    for f in &facts.fields {
        if !is_half(f) && !is_word(f) {
            refused |= words_between(f.offset, f.offset + storage_bytes(f.r#type));
        }
    }
    for &(first, end) in &facts.spans {
        for at in [first, end] {
            if !at.is_multiple_of(4) {
                refused |= words_between(at, at + 1);
            }
        }
    }
    refused
}

/// Whether one path writes a single half, as the tag of an empty option, and
/// the values that others write to the other half are older than the paths.
/// That half has only one value then, and nothing chooses it.
fn left_open(word: &[HalfStore]) -> bool {
    [false, true].iter().any(|&high| {
        let mut others = word.iter().filter(|store| store.high == high);
        others.next().is_some_and(|store| !store.made_here)
            && others.all(|store| !store.made_here)
            && (word.chunk_by(|x, y| x.block == y.block))
                .any(|block| block.iter().all(|store| store.high != high))
    })
}

/// Gives both sides of a copy what either knows of the words it moves, and
/// tells which of the two slots learned something.
fn agree_on_copy(copy: &SlotCopy, words: &mut [Words]) -> impl Iterator<Item = SlotId> + use<> {
    let (x, y) = (copy.from, copy.to);
    let (at_x, at_y) = (x.offset as u64, y.offset as u64);
    let covered = words_between(at_x, at_x + copy.bytes);
    let there = words_between(at_y, at_y + copy.bytes);
    let (old_x, old_y) = (words[x.slot as usize], words[y.slot as usize]);
    if at_x % 8 != at_y % 8 {
        words[x.slot as usize].refused |= covered;
        words[y.slot as usize].refused |= there;
    } else {
        let from_x = old_x.moved(covered, at_x / 8, at_y / 8);
        let from_y = old_y.moved(there, at_y / 8, at_x / 8);
        words[y.slot as usize].learn(from_x);
        words[x.slot as usize].learn(from_y);
    }
    let changed_x = words[x.slot as usize] != old_x;
    let changed_y = words[y.slot as usize] != old_y;
    let learned = [changed_x.then_some(x.slot), changed_y.then_some(y.slot)];
    learned.into_iter().flatten()
}

impl<'a, 'ctx> AggregateSlots<'a, 'ctx> {
    /// Moves the two halves of a word one by one where the word is moved whole
    /// in one place and used as two 32-bit values in others.
    ///
    /// The counter and the end of a range, or the tag and the value of an
    /// option, travel in one register through calls. Kept as one value they
    /// are cut out of it for every use, and put back after every change; as
    /// two they are joined only where the word leaves.
    pub(super) fn part_words(&mut self) -> Result<bool, BadAlloc> {
        if !(self.analysis.facts.iter()).any(|facts| words_parted(facts) != 0) {
            return Ok(false);
        }
        let slots = &self.function.body().slots;
        let mut words = Vec::new();
        vector::reserve(&mut words, slots.len())?;
        for (facts, slot) in self.analysis.facts.iter().zip(slots) {
            // A slot that stays in memory agrees with any way to copy it.
            let kept = !facts.candidate.get() || facts.call_written && facts.copied_out;
            let word = if kept {
                Words::default()
            } else {
                Words {
                    parted: words_parted(facts),
                    refused: words_refused(facts, storage_bytes(slot.r#type)),
                    better: 0,
                }
            };
            vector::push(&mut words, word)?;
        }
        self.find_better_words(&mut words)?;
        if words.iter().all(|word| word.better == 0) {
            return Ok(false);
        }
        self.agree_on_words(&mut words)?;
        for word in &mut words {
            word.parted &= word.better & !word.refused;
        }
        if words.iter().all(|word| word.parted == 0) {
            return Ok(false);
        }
        for (facts, word) in self.analysis.facts.iter_mut().zip(&words) {
            if word.parted != 0 {
                distinct(&mut facts.fields);
            }
        }
        self.move_halves(&words)
    }

    /// Where a load or store reads or writes in a slot.
    fn place_in_slot(&self, address: Value) -> Option<SlotAddress> {
        let mut place = SlotAddress {
            slot: kNoId,
            offset: 0,
        };
        let known = self.analysis.address_of(address, &mut place)
            && self.analysis.address_extent(address) == 0
            && (0..512).contains(&place.offset);
        known.then_some(place)
    }

    /// Marks the words that are better taken apart, of those that can be.
    fn find_better_words(&mut self, words: &mut [Words]) -> Result<(), BadAlloc> {
        let mut stores = Vec::new();
        let mut wholes = Vec::new();
        let mut made_in = Vec::new();
        let body = self.function.body();
        vector::assign(&mut made_in, body.temps.len(), kNoId)?;
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while let Some(inst) = body.instructions.get(i as usize) {
                i = inst.next;
                if let Some(made) = made_in.get_mut(inst.result as usize) {
                    *made = block;
                }
                let address = match inst.op {
                    Opcode::Load | Opcode::ZeroInit => inst.ops[0],
                    Opcode::Store => inst.ops[1],
                    _ => continue,
                };
                let Some(place) = self.place_in_slot(address) else {
                    continue;
                };
                let word = place.offset as u32 / 8;
                if words[place.slot as usize].parted >> word & 1 == 0 {
                    continue;
                }
                let bytes = match inst.op {
                    Opcode::ZeroInit => inst.immediate as u64,
                    _ => storage_bytes(inst.r#type),
                };
                if bytes != 4 {
                    vector::push(&mut wholes, (place.slot, word, block))?;
                } else if inst.op != Opcode::Load {
                    let value = inst.ops[0];
                    let made = inst.op == Opcode::Store && value.is(ValueKind::Temp);
                    let store = HalfStore {
                        slot: place.slot,
                        word,
                        block,
                        high: place.offset % 8 != 0,
                        made_here: made && made_in[value.index as usize] == block,
                    };
                    vector::push(&mut stores, store)?;
                }
            }
        }
        stores.sort_unstable_by_key(|store| (store.slot, store.word, store.block, store.high));
        wholes.sort_unstable();
        for word in stores.chunk_by(|x, y| (x.slot, x.word) == (y.slot, y.word)) {
            if left_open(word) {
                words[word[0].slot as usize].better |= 1 << word[0].word;
            }
        }
        self.mark_words_of_loops(&stores, &wholes, words)
    }

    /// A word that a loop changes by halves, and never moves whole, is put
    /// together in every round for nothing.
    fn mark_words_of_loops(
        &mut self,
        stores: &[HalfStore],
        wholes: &[(SlotId, u32, BlockId)],
        words: &mut [Words],
    ) -> Result<(), BadAlloc> {
        if stores.is_empty() {
            return Ok(());
        }
        self.function.ensure_cfg()?;
        let mut forest = LoopForest::default();
        find_loops(
            self.function.body(),
            &self.function.context().cfg,
            &mut forest,
        )?;
        if forest.loops.is_empty() {
            return Ok(());
        }
        // The last word that each loop moves whole.
        let mut moved = Vec::new();
        vector::assign(&mut moved, forest.loops.len(), (kNoId, 0))?;
        for word in stores.chunk_by(|x, y| (x.slot, x.word) == (y.slot, y.word)) {
            let of = (word[0].slot, word[0].word);
            let first = wholes.partition_point(|whole| (whole.0, whole.1) < of);
            let here = wholes[first..].iter();
            for whole in here.take_while(|whole| (whole.0, whole.1) == of) {
                let mut lp = forest.innermost[whole.2 as usize];
                while lp != kNoId && moved[lp as usize] != of {
                    moved[lp as usize] = of;
                    lp = forest.loops[lp as usize].parent;
                }
            }
            let apart = word.iter().any(|store| {
                let lp = forest.innermost[store.block as usize];
                lp != kNoId && moved[lp as usize] != of
            });
            if apart {
                words[of.0 as usize].better |= 1 << of.1;
            }
        }
        Ok(())
    }

    /// The two sides of a copy have to hold the same fields.
    fn agree_on_words(&self, words: &mut [Words]) -> Result<(), BadAlloc> {
        let copies = &self.analysis.copies;
        let kept = |slot: SlotId| {
            let facts = &self.analysis.facts[slot as usize];
            !facts.candidate.get() || facts.call_written && facts.copied_out
        };
        let mut of_slot = Vec::new();
        let mut work = Vec::new();
        for (at, copy) in copies.iter().enumerate() {
            let (x, y) = (copy.from, copy.to);
            if kept(x.slot) || kept(y.slot) || x.offset < 0 || y.offset < 0 {
                continue;
            }
            vector::push(&mut of_slot, (x.slot, at))?;
            vector::push(&mut of_slot, (y.slot, at))?;
            vector::push(&mut work, at)?;
        }
        of_slot.sort_unstable();
        while let Some(at) = work.pop() {
            for slot in agree_on_copy(&copies[at], words) {
                let first = of_slot.partition_point(|other| other.0 < slot);
                let here = of_slot[first..].iter();
                for &(_, other) in here.take_while(|other| other.0 == slot) {
                    if other != at {
                        vector::push(&mut work, other)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn move_halves(&mut self, words: &[Words]) -> Result<bool, BadAlloc> {
        let mut changed = false;
        for at in 0..self.function.body().layout.len() {
            let block = self.function.body().layout[at];
            let mut prev = kNoId;
            let mut i = self.function.body().blocks[block as usize].first;
            while i != kNoId {
                let inst = self.function.body().instructions[i as usize];
                let zero = scalar_zero(&inst) && inst.immediate == 8;
                let word = inst.r#type.kind() == TypeKind::I64 && inst.flags & IF_VOLATILE.0 == 0;
                let address = match inst.op {
                    Opcode::Load if word => inst.ops[0],
                    Opcode::Store if word => inst.ops[1],
                    Opcode::ZeroInit if zero => inst.ops[0],
                    _ => Value::none(),
                };
                let place = self.place_in_slot(address).filter(|place| {
                    place.offset % 8 == 0
                        && words[place.slot as usize].parted >> (place.offset / 8) & 1 != 0
                });
                if let Some(place) = place {
                    let types = self.types_of_halves(&place);
                    if inst.op == Opcode::Load {
                        self.load_halves(block, &mut prev, i, types)?;
                    } else {
                        self.store_halves(block, &mut prev, i, types)?;
                    }
                    changed = true;
                }
                prev = i;
                i = inst.next;
            }
        }
        Ok(changed)
    }

    /// The types that the halves of a word are used at, for a half that
    /// changes its type on the way is a new value.
    fn types_of_halves(&self, word: &SlotAddress) -> [Type; 2] {
        let fields = &self.analysis.facts[word.slot as usize].fields;
        [0, 4].map(|side| {
            let at = word.offset as u64 + side;
            let mut used = fields.iter().filter(|f| f.offset == at && is_half(f));
            used.find(|f| f.r#type.is_integer())
                .map_or(Type::scalar(TypeKind::U32), |f| f.r#type)
        })
    }

    fn then(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        inst: Instruction,
    ) -> Result<Value, BadAlloc> {
        *prev = self.emit(block, *prev, inst, inst.r#type)?;
        Ok(Value::temp(
            self.function.body().instructions[*prev as usize].result,
        ))
    }

    fn load_halves(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        types: [Type; 2],
    ) -> Result<(), BadAlloc> {
        let whole = self.function.body().instructions[id as usize];
        let word = whole.r#type;
        let mut halves = [Value::none(); 2];
        for (side, value) in halves.iter_mut().enumerate() {
            let half = types[side];
            let mut load = make_instruction(Opcode::Load, half);
            let address = whole.ops[0];
            load.ops[0] = match side {
                0 => address,
                _ => self.pointer_at(block, prev, address, 4, whole.location)?,
            };
            load.location = whole.location;
            let loaded = self.then(block, prev, load)?;
            let mut wide = make_instruction(Opcode::Convert, word);
            wide.sub = ConvertOp::ZExt.0;
            wide.ops[0] = loaded;
            set_convert_source_type(&mut wide, half);
            wide.location = whole.location;
            *value = self.then(block, prev, wide)?;
        }
        let mut shift = make_instruction(Opcode::Binary, word);
        shift.sub = BinaryOp::Shl.0;
        shift.ops[0] = halves[1];
        shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(32))?;
        shift.location = whole.location;
        let high = self.then(block, prev, shift)?;
        let mut join = make_instruction(Opcode::Binary, word);
        join.sub = BinaryOp::Or.0;
        join.ops[0] = halves[0];
        join.ops[1] = high;
        join.location = whole.location;
        join.result = whole.result;
        // The last of the new instructions stands before this one.
        join.next = self.function.body().instructions[id as usize].next;
        self.function.body_mut().instructions[id as usize] = join;
        Ok(())
    }

    fn store_halves(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        types: [Type; 2],
    ) -> Result<(), BadAlloc> {
        let whole = self.function.body().instructions[id as usize];
        let word = Type::scalar(TypeKind::I64);
        let value = whole.ops[0];
        let address = whole.ops[usize::from(whole.op == Opcode::Store)];
        let constant = match whole.op {
            Opcode::ZeroInit => Some(0),
            _ if value.is(ValueKind::Integer) => {
                Some(self.function.body().literals[value.index as usize].low)
            }
            _ => None,
        };
        for (side, &half) in types.iter().enumerate() {
            let mut store = make_instruction(Opcode::Store, half);
            store.location = whole.location;
            store.ops[0] = if let Some(bits) = constant {
                let half = Literal {
                    low: bits >> (32 * side) & 0xffff_ffff,
                    high: 0,
                };
                let half = normalize_integer(types[side], half);
                integer_value(self.function.body_mut(), half)?
            } else {
                let mut from = value;
                if side == 1 {
                    let mut shift = make_instruction(Opcode::Binary, word);
                    shift.sub = BinaryOp::UShr.0;
                    shift.ops[0] = value;
                    shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(32))?;
                    shift.location = whole.location;
                    from = self.then(block, prev, shift)?;
                }
                let mut cut = make_instruction(Opcode::Convert, half);
                cut.sub = ConvertOp::Trunc.0;
                cut.ops[0] = from;
                set_convert_source_type(&mut cut, word);
                cut.location = whole.location;
                self.then(block, prev, cut)?
            };
            if side == 0 {
                store.ops[1] = address;
                *prev = self.emit(block, *prev, store, Type::scalar(TypeKind::Void))?;
            } else {
                store.ops[1] = self.pointer_at(block, prev, address, 4, whole.location)?;
                store.next = self.function.body().instructions[id as usize].next;
                self.function.body_mut().instructions[id as usize] = store;
            }
        }
        Ok(())
    }
}
