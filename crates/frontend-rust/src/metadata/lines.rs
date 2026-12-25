//! The lines of a crate's call sites, checks and sited functions
//! ([`section::LINES`], version 50): a word for each, in the order that their
//! records are written. A record names its row, so an edit that only moves
//! lines changes this section alone.

use super::wire::{Malformed, WResult};
use super::{Artifact, section, word};

/// The rows of the section being written.
#[derive(Default)]
pub struct Rows(Vec<u8>);

impl Rows {
    /// The first of the new rows that hold `lines`.
    pub fn add(&mut self, lines: impl IntoIterator<Item = u32>) -> u32 {
        let row = self.0.len() / 4;
        for line in lines {
            self.0.extend_from_slice(&line.to_le_bytes());
        }
        row as u32
    }

    pub fn section(self) -> Vec<u8> {
        self.0
    }
}

impl Artifact {
    /// The line in row `row`.
    pub fn line(&self, row: u32) -> WResult<u32> {
        word(self.section(section::LINES), 4 * row as usize)
            .ok_or(Malformed("invalid metadata line"))
    }
}

/// The sections in which artifacts `a` and `b` differ.
#[cfg(test)]
pub fn changed(a: &[u8], b: &[u8]) -> Vec<usize> {
    let read = |bytes: &[u8]| {
        let admitted = Artifact::admit_from(bytes.to_vec(), None, bytes.len() as u64);
        admitted.unwrap_or_else(|Malformed(message)| panic!("{message}"))
    };
    let (a, b) = (read(a), read(b));
    (0..section::COUNT)
        .filter(|&s| a.section(s) != b.section(s))
        .collect()
}
