//! The generic instances that a library's object defines for its clients
//! ([`section::INSTANCES`], version 45). A library compiled for little or
//! no optimization lists them, each by its key
//! ([`crate::monomorphization::share`]) and its number, which its symbol
//! ends in ([`crate::lower::shared_symbol`]).
//!
//! The section is empty, or the entries' count, the number of leading key
//! bits that select a bucket, the buckets' first entries and one end, then
//! the entries by key: a client looks a key up in one bucket.

use super::wire::{Malformed, WResult, Writer};
use super::{Artifact, section, word};

/// An entry's words: its key's halves and its number.
const ENTRY: usize = 12;
/// The words before the buckets.
const HEADER: usize = 8;
const BAD_TABLE: Malformed = Malformed("invalid metadata instance table");

/// The section of `entries`, of which the first of a key counts.
pub fn table(mut entries: Vec<(u64, u32)>) -> Vec<u8> {
    let mut w = Writer::default();
    if entries.is_empty() {
        return w.buf;
    }
    entries.sort_by_key(|&(key, _)| key);
    entries.dedup_by_key(|&mut (key, _)| key);
    // About four entries a bucket.
    let bits = (entries.len() / 4).max(2).next_power_of_two().ilog2();
    w.u32(entries.len() as u32);
    w.u32(bits);
    let mut at = 0;
    for bucket in 0..1u64 << bits {
        w.u32(at as u32);
        at += (entries[at..].iter())
            .take_while(|&&(key, _)| key >> (u64::BITS - bits) == bucket)
            .count();
    }
    w.u32(at as u32);
    for (key, number) in entries {
        w.u32((key >> 32) as u32);
        w.u32(key as u32);
        w.u32(number);
    }
    w.buf
}

impl Artifact {
    /// Whether the crate's object defines instances for its clients.
    pub fn shares_instances(&self) -> bool {
        !self.section(section::INSTANCES).is_empty()
    }

    /// The number of the instance of key `key`, if the crate's object
    /// defines one.
    pub fn instance(&self, key: u64) -> Option<u32> {
        find(self.section(section::INSTANCES), key)
    }

    /// Checks the table's framing and that a client finds each entry.
    pub(super) fn check_instances(&self) -> WResult<()> {
        check(self.section(section::INSTANCES))
    }
}

/// The number of bits that select a bucket of `table`, and where its
/// entries start.
fn layout(table: &[u8]) -> Option<(u32, usize)> {
    let bits = word(table, 4).filter(|bits| (1..=30).contains(bits))?;
    Some((bits, HEADER + 4 * ((1 << bits) + 1)))
}

fn find(table: &[u8], key: u64) -> Option<u32> {
    let (bits, entries) = layout(table)?;
    let bucket = HEADER + 4 * (key >> (u64::BITS - bits)) as usize;
    let range = word(table, bucket)? as usize..word(table, bucket + 4)? as usize;
    range.map(|at| entries + ENTRY * at).find_map(|at| {
        let same = word(table, at)? == (key >> 32) as u32 && word(table, at + 4)? == key as u32;
        word(table, at + 8).filter(|_| same)
    })
}

fn check(table: &[u8]) -> WResult<()> {
    if table.is_empty() {
        return Ok(());
    }
    let count = word(table, 0).ok_or(BAD_TABLE)? as usize;
    let (_, entries) = layout(table).ok_or(BAD_TABLE)?;
    if table.len() != entries + ENTRY * count {
        return Err(BAD_TABLE);
    }
    for at in (0..count).map(|n| entries + ENTRY * n) {
        let read = |at: usize| word(table, at).ok_or(BAD_TABLE);
        let key = u64::from(read(at)?) << 32 | u64::from(read(at + 4)?);
        if find(table, key) != Some(read(at + 8)?) {
            return Err(BAD_TABLE);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{check, find, table};

    #[test]
    fn finds_each_instance_by_its_key() {
        let key = |n: u32| u64::from(n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for count in [1, 2, 5, 1000] {
            let table = table((1..=count).map(|n| (key(n), n)).collect());
            check(&table).expect("a sound table");
            for n in 1..=count {
                assert_eq!(find(&table, key(n)), Some(n));
            }
            assert_eq!(find(&table, key(count + 1)), None);
            assert_eq!(find(&table, 0), None);
            check(&table[..table.len() - 1]).expect_err("a cut table");
        }
        let none = table(Vec::new());
        assert!(none.is_empty() && find(&none, 1).is_none());
    }
}
