use super::*;

enum Lookup {
    Hit(FoldedEntry),
    Skip,
    Miss,
}

// After two similar trials produce the same oversized instruction count,
// skip another speculative fold. Keep looking for an exact hit first. Only
// an exact match can supply a body, and the wave forgets trials on a change
// to the callee.
fn lookup(
    entries: &[FoldedEntry],
    mut head: u32,
    constants: &[FoldedConstant],
    first: usize,
    cap: u32,
    level: i32,
) -> Lookup {
    let current = &constants[first..];
    let mut oversized = 0;
    let mut repeated = false;
    while head != kNoId {
        let entry = entries[head as usize];
        let start = entry.first as usize;
        let previous = &constants[start..start + entry.count as usize];
        if previous == current {
            return Lookup::Hit(entry);
        }
        if entry.size > cap
            && level >= 2
            && !repeated
            && similar_address_arguments(previous, current)
        {
            repeated = oversized == entry.size;
            oversized = entry.size;
        }
        head = entry.next;
    }
    if repeated { Lookup::Skip } else { Lookup::Miss }
}

// Calls to diagnostic helpers often vary only in strings and line numbers.
// Group these for the retry budget only. A different flag or a newly known
// argument can remove a whole branch, so give it its own trials.
fn similar_address_arguments(a: &[FoldedConstant], b: &[FoldedConstant]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut changed_address = false;
    for (x, y) in a.iter().zip(b) {
        if x.parameter != y.parameter || (x.global == kNoId) != (y.global == kNoId) {
            return false;
        }
        if x.global != kNoId {
            changed_address |= x.global != y.global;
        } else if x != y && ((x.high == 0 && x.low <= 1) || (y.high == 0 && y.low <= 1)) {
            return false;
        }
    }
    changed_address
}

impl InlineWaveRunner<'_> {
    fn remember_fold(
        &mut self,
        g: u32,
        first: usize,
        copy: SymbolId,
        size: u32,
        unwinds: bool,
    ) -> Result<(), BadAlloc> {
        if copy == kNoId {
            self.folded_failures_[g as usize] += 1;
        }
        let entry = FoldedEntry {
            next: self.folded_first_[g as usize],
            first: first as u32,
            count: (self.folded_constants_.len() - first) as u32,
            copy,
            size,
            unwinds,
        };
        self.folded_first_[g as usize] = self.folded_entries_.len() as u32;
        vector::push(&mut self.folded_entries_, entry)
    }

    pub(super) fn release(&mut self, copy: SymbolId) {
        let symbol = &mut self.program_.symbols[copy as usize];
        self.program_.functions[symbol.detail as usize]
            .body
            .reset(None);
        symbol.kind = SymbolKind::FunctionDeclaration;
    }
    pub(super) fn folded_copy(
        &mut self,
        caller_symbol: SymbolId,
        call: &Instruction,
        g: u32,
        handler_code: bool,
    ) -> Result<SymbolId, BadAlloc> {
        let callee = self.graph_.functions[g as usize];
        let metadata = self.program_.symbols[callee as usize].metadata;
        let detail = self.program_.symbols[callee as usize].detail;
        let caller_detail = self.program_.symbols[caller_symbol as usize].detail as usize;
        let shape = self.shape(g);
        let hint = (metadata.facts.flags & (SF_INLINE_HINT.0 | SF_FORCE_INLINE.0)) != 0;
        if (!shape.eh && self.options_.level < 2)
            || shape.size > kFoldedCalleeCap
            || self.graph_.recursive[g as usize] != 0
            || shape.r#unsafe
            || (metadata.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0)) != 0
            || (shape.r#loop && (!hint || !self.loop_welcome(shape)))
            || self.folded_budget_ == 0
        {
            return Ok(kNoId);
        }
        let mut constants = Vec::new();
        let parameters = self.program_.signatures
            [self.program_.functions[detail as usize].signature as usize]
            .parameter_count;
        {
            let caller = self.program_.functions[caller_detail]
                .body
                .get()
                .expect("a call graph function has a body");
            for k in 0..parameters {
                let mut c = Value::none();
                if constant_argument(
                    self.program_,
                    caller,
                    caller.operands[call.extra_first.wrapping_add(k) as usize],
                    &mut c,
                ) {
                    crate::compat::cpp_try!(vector::push(&mut constants, (k, c)));
                }
            }
        }
        if constants.is_empty() {
            return Ok(kNoId);
        }
        // All callers share the copies and the number of failures.
        if self.program_.waits_for_turn() {
            return Err(BadAlloc);
        }
        if self.folded_failures_[g as usize] >= kFoldedFailures {
            return Ok(kNoId);
        }
        let first = self.folded_constants_.len();
        {
            let caller = self.program_.functions[caller_detail]
                .body
                .get()
                .expect("a call graph function has a body");
            for c in &constants {
                let constant = if c.1.is(ValueKind::Integer) {
                    let bits = caller.literals[c.1.index as usize];
                    FoldedConstant {
                        parameter: c.0,
                        global: kNoId,
                        low: bits.low,
                        high: bits.high,
                    }
                } else {
                    FoldedConstant {
                        parameter: c.0,
                        global: c.1.index,
                        low: 0,
                        high: 0,
                    }
                };
                crate::compat::cpp_try!(vector::push(&mut self.folded_constants_, constant));
            }
        }
        let cap = if hint { kFoldedHintCap } else { kFoldedCap };
        match lookup(
            &self.folded_entries_,
            self.folded_first_[g as usize],
            &self.folded_constants_,
            first,
            cap,
            self.options_.level,
        ) {
            Lookup::Hit(entry) => {
                self.folded_constants_.truncate(first);
                if entry.copy == kNoId
                    || u64::from(entry.size) > self.folded_budget_
                    || (handler_code && entry.unwinds)
                {
                    return Ok(kNoId);
                }
                self.folded_budget_ = self.folded_budget_.wrapping_sub(u64::from(entry.size));
                return Ok(entry.copy);
            }
            Lookup::Skip => {
                // Charge each distinct skipped key once against the existing
                // limit, without cloning and simplifying the body again.
                self.remember_fold(g, first, kNoId, 0, false)?;
                return Ok(kNoId);
            }
            Lookup::Miss => {}
        }
        // std::to_string on uint32 and string concatenation use the existing
        // byte-string small-string storage; the decimal buffer is stack-only.
        let mut name;
        loop {
            let number = self.folded_names_;
            self.folded_names_ = self.folded_names_.wrapping_add(1);
            let mut digits = [0u8; 10];
            let mut at = digits.len();
            let mut n = number;
            loop {
                at -= 1;
                digits[at] = b'0' + (n % 10) as u8;
                n /= 10;
                if n == 0 {
                    break;
                }
            }
            let mut made = crate::compat::cpp_try!(
                crate::compat::byte_string::ByteString::from_bytes(b"__folded_copy")
                    .map_err(|_| BadAlloc)
            );
            crate::compat::cpp_try!(made.append(&digits[at..]).map_err(|_| BadAlloc));
            name = made;
            let id = self.program_.names().find_bytes(name.as_bytes());
            if id == 0 || self.program_.find_symbol(id) == kNoId {
                break;
            }
        }
        let name_id = crate::compat::cpp_try!(self.program_.intern_name(name.as_bytes()));
        let copy = crate::compat::cpp_try!(self.program_.symbol_for(name_id));
        let source = &self.program_.functions[detail as usize];
        let mut function = Function {
            signature: source.signature,
            location: source.location,
            body: NullableOwned::default(),
        };
        let body = self.program_.body_of(callee);
        function.body.reset(Some(crate::compat::cpp_try!(copy_body(
            &body.expect("a call graph function has a body"),
        ))));
        self.program_.symbols[copy as usize].kind = SymbolKind::FunctionDefinition;
        self.program_.symbols[copy as usize].detail = self.program_.functions.len() as u32;
        self.program_.symbols[copy as usize].metadata = metadata;
        self.program_.symbols[copy as usize].metadata.facts.binding = SBM_INTERNAL;
        self.program_.symbols[copy as usize].metadata.object = 0;
        self.program_.symbols[copy as usize].metadata.facts.flags &= !SF_OBJECT_ROOT.0;
        crate::compat::cpp_try!(vector::push(&mut self.program_.functions, function));
        let copy_detail = self.program_.symbols[copy as usize].detail as usize;
        // copy_detail was just pushed at the end, strictly after caller_detail.
        let (head, tail) = self.program_.functions.split_at_mut(copy_detail);
        let caller = head[caller_detail]
            .body
            .get()
            .expect("a call graph function has a body");
        let body = tail[0].body.get_mut().expect("a folded copy has a body");
        for c in &constants {
            let value = if c.1.is(ValueKind::Integer) {
                crate::compat::cpp_try!(integer_value(body, caller.literals[c.1.index as usize]))
            } else {
                c.1
            };
            for k in 0..body.layout.len() {
                let b = body.layout[k];
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &mut body.instructions[i as usize];
                    let op = inst.op;
                    let mut position = 0u32;
                    let called = for_each_operand_mut(&mut body.operands, inst, |v| {
                        let callee_slot = op == Opcode::Call && {
                            let old = position;
                            position = position.wrapping_add(1);
                            old == 0
                        };
                        if v.is(ValueKind::Temp)
                            && v.index == c.0
                            && !(callee_slot && value.is_literal())
                        {
                            *v = value;
                        }
                        Ok::<(), BadAlloc>(())
                    });
                    crate::compat::cpp_try!(called);
                    i = body.instructions[i as usize].next;
                }
            }
        }
        crate::compat::cpp_try!((self.simplify_)(
            self.program_,
            self.stats_,
            self.unrolled_size_,
            self.nounwind_,
            copy,
        ));
        let folded = shape_of::<false>(self.program_, copy, self.nounwind_, None);
        let folded = crate::compat::cpp_try!(folded);
        let usable = !folded.eh && !folded.r#unsafe && folded.size <= cap;
        if !usable {
            self.release(copy);
        }
        self.remember_fold(
            g,
            first,
            if usable { copy } else { kNoId },
            folded.size,
            folded.unwinds,
        )?;
        if !usable
            || u64::from(folded.size) > self.folded_budget_
            || (handler_code && folded.unwinds)
        {
            return Ok(kNoId);
        }
        self.folded_budget_ = self.folded_budget_.wrapping_sub(u64::from(folded.size));
        Ok(copy)
    }
    // The wave is over: its folded copies have gone inline wherever a call
    // took one, and none is called.
    pub(super) fn release_folded_copies(&mut self) {
        for k in 0..self.folded_entries_.len() {
            let copy = self.folded_entries_[k].copy;
            if copy != kNoId {
                self.release(copy);
            }
        }
        self.folded_entries_.clear();
        self.folded_constants_.clear();
    }
    // Classify terminal paths and predicted rare edges in the frozen order.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(global: u32, line: u64, flag: u64) -> [FoldedConstant; 3] {
        [
            FoldedConstant {
                parameter: 0,
                global,
                low: 0,
                high: 0,
            },
            FoldedConstant {
                parameter: 1,
                global: kNoId,
                low: line,
                high: 0,
            },
            FoldedConstant {
                parameter: 2,
                global: kNoId,
                low: flag,
                high: 0,
            },
        ]
    }

    #[test]
    fn repeated_oversize_trials_only_suppress_similar_misses() {
        let mut constants = [
            args(3, 10, 0),
            args(4, 20, 0),
            args(5, 30, 0),
            args(6, 40, 0),
        ]
        .concat();
        let entry = |next, first, copy, size| FoldedEntry {
            next,
            first,
            count: 3,
            copy,
            size,
            unwinds: false,
        };
        let entries = [
            entry(kNoId, 0, 9, 20),
            entry(0, 3, kNoId, 90),
            entry(1, 6, kNoId, 90),
        ];
        let find = |constants: &[FoldedConstant], head, level| {
            lookup(&entries, head, constants, 9, 80, level)
        };
        assert!(matches!(find(&constants, 1, 3), Lookup::Miss));
        assert!(matches!(find(&constants, 2, 1), Lookup::Miss));
        assert!(matches!(find(&constants, 2, 3), Lookup::Skip));
        constants[9..].copy_from_slice(&args(6, 40, 1));
        assert!(matches!(find(&constants, 2, 3), Lookup::Miss));
        constants[9..].copy_from_slice(&args(3, 10, 0));
        assert!(matches!(
            find(&constants, 2, 3),
            Lookup::Hit(FoldedEntry { copy: 9, .. })
        ));
    }
}
