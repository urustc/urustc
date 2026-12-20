use super::*;

pub(super) enum Lookup {
    Hit(FoldedEntry),
    Skip,
    Miss,
}

// After two similar trials produce the same oversized instruction count,
// skip another speculative fold. Keep looking for an exact hit first. Only
// an exact match can supply a body, and the wave forgets trials on a change
// to the callee.
pub(super) fn lookup(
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

impl<F> InlineWaveRunner<'_, F> {
    pub(super) fn remember_fold(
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
