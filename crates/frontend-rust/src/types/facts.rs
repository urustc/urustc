//! Lookups in the sorted fact table ([`super::Typed::facts`]).

use super::Fact;
use std::cell::Cell;

/// The first index of `facts` whose key is at least `key`, searched
/// outward from `hint`, where an earlier search ended: a walk asks node
/// after node of one body, so the answer is near and the search stays
/// in the part of the table it just read.
pub fn lower_bound_near(facts: &[(u64, Fact)], hint: usize, key: u64) -> usize {
    let len = facts.len();
    let hint = hint.min(len);
    if hint < len {
        let hk = facts[hint].0;
        if hk == key && (hint == 0 || facts[hint - 1].0 < key) {
            return hint;
        }
        if hk < key {
            // Later: every key before `lo` is below `key`.
            let mut lo = hint + 1;
            let mut step = 1;
            loop {
                let hi = (lo + step).min(len);
                if hi == len || facts[hi - 1].0 >= key {
                    return lo + facts[lo..hi].partition_point(|&(k, _)| k < key);
                }
                lo = hi;
                step *= 2;
            }
        }
    }
    // Not later: no key from `hi` on is below `key`.
    let mut hi = hint;
    let mut step = 1;
    loop {
        let lo = hi.saturating_sub(step);
        if lo == 0 || facts[lo - 1].0 < key {
            return lo + facts[lo..hi].partition_point(|&(k, _)| k < key);
        }
        hi = lo;
        step *= 2;
    }
}

/// The facts of `key`, found from `hint` ([`lower_bound_near`]), which
/// moves to them.
#[inline]
pub fn facts_near<'f>(facts: &'f [(u64, Fact)], hint: &Cell<usize>, key: u64) -> &'f [(u64, Fact)] {
    let lo = lower_bound_near(facts, hint.get(), key);
    hint.set(lo);
    if lo == facts.len() || facts[lo].0 != key {
        return &[];
    }
    let mut hi = lo + 1;
    while hi < facts.len() && facts[hi].0 == key {
        hi += 1;
    }
    &facts[lo..hi]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_search_agrees_with_a_whole_search() {
        let keys = [1u64, 1, 4, 4, 4, 9, 12, 12, 30, 31, 31, 31, 40];
        let facts: Vec<(u64, Fact)> = keys.iter().map(|&k| (k, Fact::WrittenArgs(1))).collect();
        for hint in 0..=facts.len() + 1 {
            for key in 0..=42 {
                let whole = facts.partition_point(|&(k, _)| k < key);
                assert_eq!(lower_bound_near(&facts, hint, key), whole, "{hint} {key}");
                let cell = Cell::new(hint);
                let found = facts_near(&facts, &cell, key);
                assert!(found.iter().all(|&(k, _)| k == key));
                assert_eq!(found.len(), keys.iter().filter(|&&k| k == key).count());
            }
        }
    }
}
