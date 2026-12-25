//! What a unit asks by key of the crates it is compiled against.
//!
//! Some tables of a library change with a body or with a line above a
//! function: the bodies that a client may compile ([`super::bodies`]), the
//! generic instances its object defines ([`super::instances`]) and the lines
//! of its functions ([`super::lines`]). They are not part of its interface
//! ([`super::Identity`]). A client looks up a key in them, so it is current
//! while its keys have the same answers.
//!
//! A library lists what its object relies on in a section of its own
//! ([`section::ASKED`], version 51), no part of its interface either: per
//! dependency, `KEYS:u32 (KEY:u32*2)*KEYS ROWS:u32 (ROW:u32 LINE:u32)*ROWS
//! BODIES:u32 (ORDINAL:u32 PLACE:u32 HASH:u32*2)*BODIES`, the instances it
//! calls, the lines it holds and the bodies it compiled. A link checks them
//! ([`Graph::stale`]). The crates of the toolchain do not change under a
//! build and have empty lists.

use std::sync::atomic::{AtomicU64, Ordering};

use super::wire::{Malformed, Reader, WResult, Writer};
use super::{Artifact, Graph, bodies, section};
use crate::names::Crate;
use crate::types::Typed;

/// The lookup of a shared instance: in the libraries from `first` to `last`,
/// of which the last alone may have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walk {
    pub key: u64,
    pub first: u32,
    pub last: u32,
    pub found: bool,
}

/// What a unit asked of the crates of its graph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The libraries whose instances it calls, dependencies first.
    pub sources: Vec<u32>,
    pub walks: Vec<Walk>,
    /// Per crate, the rows of its lines and what they hold.
    pub lines: Vec<Vec<(u32, u32)>>,
    /// Per crate, the bodies it decoded and their hashes.
    pub bodies: Vec<Vec<(bodies::Key, u64)>>,
}

/// What a crate no longer answers alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Instance,
    /// The line of a function.
    Line,
    /// The body of the declaration that has this ordinal.
    Body(u32),
}

impl Asked {
    /// [`Asked::of`], if it is `wanted`.
    pub fn when(wanted: bool, k: &Crate, typed: &Typed) -> Asked {
        match wanted {
            true => Asked::of(k, typed),
            false => Asked::default(),
        }
    }

    pub fn of(k: &Crate, typed: &Typed) -> Asked {
        let crates = &k.imported.graph.crates;
        Asked {
            sources: typed.asked.0.clone(),
            walks: typed.asked.1.clone(),
            lines: crates.iter().map(Artifact::asked_lines).collect(),
            bodies: crates.iter().map(Artifact::asked_bodies).collect(),
        }
    }

    /// What crate `c` of the graph, now that it is the one of `tables`, does
    /// not answer as it did.
    pub fn changed(&self, c: u32, tables: &Tables) -> Option<Change> {
        let bodies = self.bodies.get(c as usize).map_or(&[][..], Vec::as_slice);
        let changed = |&&(key, hash): &&(bodies::Key, u64)| tables.body(key) != Some(hash);
        if let Some(&(key, _)) = bodies.iter().find(changed) {
            return Some(Change::Body(key.0));
        }
        let mut lines = self.lines.get(c as usize).into_iter().flatten();
        if lines.any(|&(row, line)| tables.line(row) != Some(line)) {
            return Some(Change::Line);
        }
        let mut walked = (self.walks.iter()).filter(|walk| (walk.first..=walk.last).contains(&c));
        let changed = |walk: &Walk| tables.has_instance(walk.key) != (walk.found && walk.last == c);
        (self.sources.contains(&c) && walked.any(changed)).then_some(Change::Instance)
    }

    /// The section of a library with `k`'s graph.
    pub fn section(&self) -> Vec<u8> {
        let mut found: Vec<Vec<u64>> = vec![Vec::new(); self.lines.len()];
        for walk in self.walks.iter().filter(|walk| walk.found) {
            found[walk.last as usize].push(walk.key);
        }
        let mut w = Writer::default();
        for ((keys, lines), bodies) in found.iter_mut().zip(&self.lines).zip(&self.bodies) {
            keys.sort_unstable();
            keys.dedup();
            w.u32(keys.len() as u32);
            for &key in &*keys {
                w.u32((key >> 32) as u32);
                w.u32(key as u32);
            }
            w.u32(lines.len() as u32);
            for &(row, line) in lines {
                w.u32(row);
                w.u32(line);
            }
            w.u32(bodies.len() as u32);
            for &((ordinal, place), hash) in bodies {
                w.u32(ordinal);
                w.u32(place);
                w.u64(hash);
            }
        }
        w.buf
    }
}

/// The tables of a crate that are asked by key.
pub struct Tables {
    pub instances: Vec<u8>,
    pub lines: Vec<u8>,
    pub bodies: Vec<u8>,
    pub hashes: Vec<u8>,
}

impl Tables {
    fn has_instance(&self, key: u64) -> bool {
        super::instances::holds(&self.instances, key).unwrap_or(false)
    }

    fn line(&self, row: u32) -> Option<u32> {
        super::word(&self.lines, 4 * row as usize)
    }

    fn body(&self, key: bodies::Key) -> Option<u64> {
        bodies::hash_at(&self.hashes, bodies::row(&self.bodies, key)?.0)
    }
}

/// The rows of a table that were read, a bit each.
#[derive(Default)]
pub struct Rows(std::sync::OnceLock<Box<[AtomicU64]>>);

/// What of an artifact was read by key.
#[derive(Default)]
pub struct Read {
    pub lines: Rows,
    pub bodies: Rows,
}

impl Rows {
    pub fn row(&self, row: u32, rows: usize) {
        let words = self.0.get_or_init(|| {
            let empty = (0..rows.div_ceil(64)).map(|_| AtomicU64::new(0));
            empty.collect()
        });
        words[row as usize / 64].fetch_or(1 << (row % 64), Ordering::Relaxed);
    }

    fn rows(&self) -> impl Iterator<Item = u32> + '_ {
        let words = self.0.get().map_or(&[][..], |words| &words[..]);
        (0..).zip(words).flat_map(|(at, word)| {
            let word = word.load(Ordering::Relaxed);
            (0..64)
                .filter(move |bit| word >> bit & 1 != 0)
                .map(move |bit| 64 * at + bit)
        })
    }
}

impl Artifact {
    /// The rows of its lines that were read, unless it cannot change.
    fn asked_lines(&self) -> Vec<(u32, u32)> {
        if self.fixed {
            return Vec::new();
        }
        let line = |row| {
            (
                row,
                super::word(self.section(section::LINES), 4 * row as usize),
            )
        };
        let read = self.read.lines.rows().map(line);
        read.map(|(row, line)| (row, line.unwrap_or(0))).collect()
    }

    /// The bodies that were decoded, unless it cannot change.
    fn asked_bodies(&self) -> Vec<(bodies::Key, u64)> {
        let mut read = self.read.bodies.rows().peekable();
        if self.fixed || read.peek().is_none() {
            return Vec::new();
        }
        let hashes = self.hashes().unwrap_or_else(|error| super::refuse(error));
        let rows = self.section(section::BODIES);
        let word = |at: usize| super::word(rows, at).unwrap_or(0);
        let body = |row: u32| {
            let at = bodies::ROW * row as usize;
            let hash = bodies::hash_at(&hashes, row).unwrap_or(0);
            ((word(at), word(at + 4)), hash)
        };
        read.map(body).collect()
    }

    /// Checks its section against the crates of `graph` it depends on: the
    /// first that no longer answers alike.
    fn changed(&self, graph: &Graph) -> WResult<Option<u32>> {
        let mut r = self.section_reader(section::ASKED);
        if r.is_done() {
            return Ok(None);
        }
        let mut changed = None;
        for &c in &self.deps {
            let dependency = &graph.crates[c as usize];
            let mut same = true;
            for _ in 0..r.count(8)? {
                let key = u64::from(r.u32()?) << 32 | u64::from(r.u32()?);
                same = same && dependency.has_instance(key);
            }
            let rows = Reader::new(dependency.section(section::LINES), 0);
            for _ in 0..r.count(8)? {
                let (row, line) = (r.u32()?, r.u32()?);
                same = same && super::word(rows.rest(), 4 * row as usize) == Some(line);
            }
            let hashes = match r.count(16)? {
                0 => None,
                n => Some((n, dependency.hashes()?)),
            };
            if let Some((n, hashes)) = hashes {
                let rows = dependency.section(section::BODIES);
                for _ in 0..n {
                    let (key, hash) = ((r.u32()?, r.u32()?), r.u64()?);
                    let found =
                        bodies::row(rows, key).and_then(|row| bodies::hash_at(&hashes, row.0));
                    same = same && found == Some(hash);
                }
            }
            changed = changed.or_else(|| (!same).then_some(c));
        }
        match r.is_done() {
            true => Ok(changed),
            false => Err(Malformed("invalid metadata section")),
        }
    }
}

impl Graph {
    /// Marks the crates that cannot change under a build.
    pub fn fix(&mut self, fixed: impl Fn(&Artifact) -> bool) {
        for artifact in &mut self.crates {
            artifact.fixed = fixed(artifact);
        }
    }

    /// Checks that the crates' objects fit together: refuses one that calls
    /// an instance that its library no longer defines, or that holds a line
    /// of a function that has moved.
    pub fn stale(&self) -> Result<(), String> {
        for artifact in self.crates.iter().filter(|artifact| !artifact.fixed) {
            let changed = artifact.changed(self);
            if let Some(c) = changed.map_err(|Malformed(message)| message.to_owned())? {
                let found = &self.crates[c as usize];
                return Err(super::graph::newer(
                    &found.name,
                    &artifact.name,
                    &found.path,
                ));
            }
        }
        Ok(())
    }
}
