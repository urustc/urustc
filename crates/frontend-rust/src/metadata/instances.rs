//! The generic instances that a library's object defines for its clients
//! ([`section::INSTANCES`], version 45). A library compiled for little or
//! no optimization lists them, each by its key
//! ([`crate::monomorphization::share`]), which its symbol ends in.
//!
//! The section is empty, or the keys' count, the number of leading key bits
//! that select a bucket, the buckets' first keys and one end, then the keys in
//! order: a client looks a key up in one bucket.

use super::wire::{Malformed, WResult, Writer};
use super::{Artifact, section, word};

/// A key's halves.
const ENTRY: usize = 8;
/// The words before the buckets.
const HEADER: usize = 8;
const BAD_TABLE: Malformed = Malformed("invalid metadata instance table");

/// The section of `keys`.
pub fn table(mut keys: Vec<u64>) -> Vec<u8> {
    let mut w = Writer::default();
    if keys.is_empty() {
        return w.buf;
    }
    keys.sort_unstable();
    keys.dedup();
    // About four keys a bucket.
    let bits = (keys.len() / 4).max(2).next_power_of_two().ilog2();
    w.u32(keys.len() as u32);
    w.u32(bits);
    let mut at = 0;
    for bucket in 0..1u64 << bits {
        w.u32(at as u32);
        at += (keys[at..].iter())
            .take_while(|&&key| key >> (u64::BITS - bits) == bucket)
            .count();
    }
    w.u32(at as u32);
    for key in keys {
        w.u32((key >> 32) as u32);
        w.u32(key as u32);
    }
    w.buf
}

impl Artifact {
    /// Whether the crate's object defines instances for its clients.
    pub fn shares_instances(&self) -> bool {
        !self.section(section::INSTANCES).is_empty()
    }

    /// Whether the crate's object defines the instance of key `key`.
    pub fn has_instance(&self, key: u64) -> bool {
        holds(self.section(section::INSTANCES), key).unwrap_or(false)
    }

    /// Checks the table's framing and that a client finds each key.
    pub(super) fn check_instances(&self) -> WResult<()> {
        check(self.section(section::INSTANCES))
    }
}

/// The number of bits that select a bucket of `table`, and where its keys
/// start.
fn layout(table: &[u8]) -> Option<(u32, usize)> {
    let bits = word(table, 4).filter(|bits| (1..=30).contains(bits))?;
    Some((bits, HEADER + 4 * ((1 << bits) + 1)))
}

/// The key at `at` of `table`.
fn key_at(table: &[u8], at: usize) -> Option<u64> {
    Some(u64::from(word(table, at)?) << 32 | u64::from(word(table, at + 4)?))
}

/// Whether `table` has `key`; [`None`] for one that is empty or damaged.
pub(super) fn holds(table: &[u8], key: u64) -> Option<bool> {
    let (bits, keys) = layout(table)?;
    let bucket = HEADER + 4 * (key >> (u64::BITS - bits)) as usize;
    let mut range = word(table, bucket)? as usize..word(table, bucket + 4)? as usize;
    Some(range.any(|at| key_at(table, keys + ENTRY * at) == Some(key)))
}

fn check(table: &[u8]) -> WResult<()> {
    if table.is_empty() {
        return Ok(());
    }
    let count = word(table, 0).ok_or(BAD_TABLE)? as usize;
    let (_, keys) = layout(table).ok_or(BAD_TABLE)?;
    if table.len() != keys + ENTRY * count {
        return Err(BAD_TABLE);
    }
    for at in (0..count).map(|n| keys + ENTRY * n) {
        let key = key_at(table, at).ok_or(BAD_TABLE)?;
        if holds(table, key) != Some(true) {
            return Err(BAD_TABLE);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{check, holds, table};

    #[test]
    fn finds_each_instance_by_its_key() {
        let key = |n: u32| u64::from(n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for count in [1, 2, 5, 1000] {
            let table = table((1..=count).map(key).collect());
            check(&table).expect("a sound table");
            for n in 1..=count {
                assert_eq!(holds(&table, key(n)), Some(true));
            }
            assert_eq!(holds(&table, key(count + 1)), Some(false));
            assert_eq!(holds(&table, 0), Some(false));
            check(&table[..table.len() - 1]).expect_err("a cut table");
        }
        let none = table(Vec::new());
        assert!(none.is_empty() && holds(&none, 1).is_none());
    }
}
