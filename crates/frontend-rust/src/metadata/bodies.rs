//! The bodies that a crate's clients may compile, by key (version 52).
//!
//! They are no part of the crate's interface: a declaration says only whether
//! it has a body here, and a client that decodes one records its hash
//! ([`super::asked`]). So an edited body reaches the clients that compiled it
//! and no other.
//!
//! ```text
//! BODIES      (ORDINAL:u32 PLACE:u32 OFFSET:u32)*, ascending
//! HASHES      a u64 for each
//! TEMPLATES   LENGTH:u32 TYPES:vu32 (TYPE:vu32)* FILES:vu32 (FILE:vu32)* BODY
//! ```
//!
//! A function's or a constant's body has place 0 and a closure's record the
//! closure's place among those of its declaration, from 1. A body numbers the
//! types and files that it names from 0, in the order it first names them, so
//! its bytes do not depend on the other bodies. The types that no declaration
//! names are records of their own ([`section::BODY_TYPES`]); they and the
//! bodies name type `n` of these as `2n + 1` and of the declarations' as `2n`.

use super::wire::{self, Malformed, Reader, WResult};
use super::{Artifact, TypeRecord, extent, section, word};

/// A body's declaration and its place there.
pub type Key = (u32, u32);

/// The mark of a type that only bodies name, in a client.
pub const OF_BODIES: u32 = 1 << 31;

/// The bytes of a body's row.
pub const ROW: usize = 12;

/// How much of a template a client reads at once: more than most have.
const TEMPLATE_READ: u32 = 2048;

const BAD: Malformed = Malformed("invalid metadata body template");

/// The type that a body or its types name as `stated`.
pub fn type_of(stated: u32) -> u32 {
    stated >> 1 | (stated & 1) << 31
}

/// What `rows` hold for `key`: the row's number and its offset.
pub fn row(rows: &[u8], key: Key) -> Option<(u32, u32)> {
    let of = |at: usize| Some((word(rows, ROW * at)?, word(rows, ROW * at + 4)?));
    let (mut low, mut high) = (0, rows.len() / ROW);
    while low < high {
        let at = low + (high - low) / 2;
        match of(at)?.cmp(&key) {
            std::cmp::Ordering::Less => low = at + 1,
            std::cmp::Ordering::Greater => high = at,
            std::cmp::Ordering::Equal => return Some((at as u32, word(rows, ROW * at + 8)?)),
        }
    }
    None
}

/// The hash in row `at` of `hashes`.
pub fn hash_at(hashes: &[u8], at: u32) -> Option<u64> {
    let low = word(hashes, 8 * at as usize)?;
    let high = word(hashes, 8 * at as usize + 4)?;
    Some(u64::from(low) | u64::from(high) << 32)
}

/// A body's bytes, and the types and files that it names.
#[derive(Debug, Default)]
pub struct Body {
    pub bytes: Vec<u8>,
    /// Where the template starts, or a closure's record.
    pub start: usize,
    pub types: Vec<u32>,
    pub files: Vec<u32>,
}

impl Body {
    fn read(bytes: Vec<u8>, declared_files: u32) -> WResult<Body> {
        let mut r = Reader::new(&bytes, 0);
        let n = r.vcount(1)?;
        let types = r.list(n, |r| r.vu32().map(type_of))?;
        let n = r.vcount(1)?;
        let files = r.list(n, |r| r.vu32()?.checked_add(declared_files).ok_or(BAD))?;
        let start = r.pos();
        Ok(Body {
            bytes,
            start,
            types,
            files,
        })
    }
}

impl Artifact {
    /// The keys of its bodies.
    pub(super) fn bodies(&self) -> impl Iterator<Item = Key> + '_ {
        let rows = self.section(section::BODIES).as_chunks::<ROW>().0.iter();
        rows.filter_map(|row| Some((word(row, 0)?, word(row, 4)?)))
    }

    /// Whether it has a body for `key`.
    pub fn has_body(&self, key: Key) -> bool {
        row(self.section(section::BODIES), key).is_some()
    }

    /// The body for `key`, which its client then relies on.
    pub fn body(&self, key: Key) -> WResult<Body> {
        let rows = self.section(section::BODIES);
        let (row, at) = row(rows, key).ok_or(BAD)?;
        if !self.fixed {
            self.read.bodies.row(row, rows.len() / ROW);
        }
        Body::read(self.template(at)?, self.declared_files())
    }

    /// The bytes at offset `at` of the templates.
    fn template(&self, at: u32) -> WResult<Vec<u8>> {
        let (start, len) = self.sections[section::TEMPLATES];
        let room = len.checked_sub(at).filter(|&room| room >= 4).ok_or(BAD)?;
        let Some((file, base)) = &self.file else {
            let s = &self.section(section::TEMPLATES)[at as usize..];
            let n = word(s, 0).ok_or(BAD)? as usize;
            return s.get(4..4 + n).map(<[u8]>::to_vec).ok_or(BAD);
        };
        let from = base + u64::from(start) + u64::from(at);
        let first = room.min(TEMPLATE_READ) as usize;
        let mut bytes = vec![0; first];
        extent::read_at(file, &mut bytes, from).map_err(|_| wire::TRUNCATED)?;
        let n = word(&bytes, 0).ok_or(BAD)?;
        if n > room - 4 {
            return Err(BAD);
        }
        let all = 4 + n as usize;
        if all > first {
            bytes.resize(all, 0);
            extent::read_at(file, &mut bytes[first..], from + first as u64)
                .map_err(|_| wire::TRUNCATED)?;
        }
        bytes.truncate(all);
        bytes.drain(..4);
        Ok(bytes)
    }

    /// The hashes of its bodies, which no client reads that compiles alone.
    pub(super) fn hashes(&self) -> WResult<Vec<u8>> {
        let (at, len) = self.sections[section::HASHES];
        let Some((file, base)) = &self.file else {
            return Ok(self.section(section::HASHES).to_vec());
        };
        let mut bytes = vec![0; len as usize];
        extent::read_at(file, &mut bytes, base + u64::from(at)).map_err(|_| wire::TRUNCATED)?;
        Ok(bytes)
    }

    /// Record `n` of the types that only its bodies name.
    pub(super) fn body_type_record(&self, n: u32) -> WResult<TypeRecord> {
        let index = self.section(section::BODY_TYPE_INDEX);
        let at = word(index, 4 * n as usize).ok_or(super::BAD_TYPE)?;
        let types = self.section(section::BODY_TYPES);
        let mut record = super::read_type(&mut Reader::new(types, at as usize))?;
        record.each_type(&mut |t| *t = type_of(*t));
        Ok(record)
    }

    pub(super) fn body_type_count(&self) -> u32 {
        self.sections[section::BODY_TYPE_INDEX].1 / 4
    }

    /// Checks each body's row, names and types: the self-check
    /// ([`super::verifies`]).
    pub(super) fn check_bodies(&self) -> WResult<()> {
        let ndeps = self.dep_ids.len() as u32;
        let (types, own) = (self.type_count(), self.body_type_count());
        for n in 0..own {
            let mut record = self.body_type_record(n)?;
            // Its own come before it, as if after the declarations'.
            record.each_type(&mut |t| {
                *t = match *t & OF_BODIES {
                    0 if *t >= types => u32::MAX,
                    0 => *t,
                    _ => types.saturating_add(*t & !OF_BODIES),
                }
            });
            super::check_type(&record, types + n, ndeps)?;
        }
        let known = |&t: &u32| match t & OF_BODIES {
            0 => t < types,
            _ => t & !OF_BODIES < own,
        };
        let rows = self.section(section::BODIES);
        let hashes = self.sections[section::HASHES].1 as usize / 8;
        let mut last = None;
        for at in 0..rows.len() / ROW {
            let row = |n: usize| word(rows, ROW * at + 4 * n).ok_or(BAD);
            let key = (row(0)?, row(1)?);
            let body = Body::read(self.template(row(2)?)?, self.declared_files())?;
            let files = self.site_files().len() as u32;
            if key.0 >= self.decls
                || last.is_some_and(|last| last >= key)
                || !body.types.iter().all(known)
                || body.files.iter().any(|&file| file >= files)
            {
                return Err(BAD);
            }
            last = Some(key);
        }
        match rows.len() / ROW == hashes {
            true => Ok(()),
            false => Err(BAD),
        }
    }
}

impl TypeRecord {
    /// Calls `f` with each type that the record names.
    pub fn each_type(&mut self, f: &mut dyn FnMut(&mut u32)) {
        use TypeRecord as R;
        let (one, list): ([Option<&mut u32>; 2], &mut [u32]) = match self {
            R::Never | R::Prim(_) | R::Foreign { .. } | R::Param { .. } => return,
            R::Tuple(items) => ([None, None], items),
            R::Array(t, _)
            | R::Slice(t)
            | R::Pattern(t, _)
            | R::Pointer(_, t)
            | R::Reference(_, _, t)
            | R::ConstParam { ty: t, .. }
            | R::ConstValue { ty: t, .. }
            | R::ConstAggregate { ty: t, .. } => ([Some(t), None], &mut []),
            R::ArrayN { elem, len } => ([Some(elem), Some(len)], &mut []),
            R::Function { params, result, .. } => ([Some(result), None], params),
            R::FnItem { sig, targs, .. } => ([Some(sig), None], targs),
            R::Closure { targs, .. }
            | R::Opaque { targs, .. }
            | R::Adt { targs, .. }
            | R::Projection { targs, .. }
            | R::Dyn { targs, .. } => ([None, None], targs),
        };
        one.into_iter().flatten().chain(list).for_each(f);
    }
}
