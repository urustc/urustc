//! The bodies of an artifact and the types that they and its declarations
//! name ([`crate::metadata::bodies`]).

use std::ops::{Deref, DerefMut};

use super::{Encoder, Refused};
use crate::metadata::bodies::{Key, OF_BODIES};
use crate::metadata::section;
use crate::metadata::template::Nodes;
use crate::metadata::wire::Writer;
use crate::names::{FxMap, NONE};
use crate::types::ty::TyId;

/// A hash that does not depend on where the bodies and types are.
#[derive(Clone, Copy, Debug, Default)]
struct Hash(u64);

impl Hash {
    fn word(&mut self, word: u64) {
        self.mix(word, 0xd6e8_feb8_6659_fd93);
    }

    fn mix(&mut self, word: u64, by: u64) {
        let mixed = u128::from(self.0 ^ word ^ 0x9e37_79b9_7f4a_7c15) * u128::from(by);
        self.0 = (mixed as u64 ^ (mixed >> 64) as u64).wrapping_add(word);
    }

    fn bytes(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.word(u64::from_le_bytes(*word));
        }
        let mut last = [0; 8];
        last[..rest.len()].copy_from_slice(rest);
        last[7] = rest.len() as u8;
        self.mix(u64::from_le_bytes(last), 0xa076_1d64_78bd_642f);
    }
}

/// A type's record: its number, with [`OF_BODIES`] if no declaration names it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct TypeRef(pub(super) u32);

impl TypeRef {
    /// Its table and its number there.
    pub(super) fn place(self) -> (usize, usize) {
        let table = usize::from(self.0 & OF_BODIES != 0);
        (table, (self.0 & !OF_BODIES) as usize)
    }
}

/// The records of the types that declarations name, or of those that only
/// bodies do.
#[derive(Default)]
pub(super) struct TypeTable {
    records: Writer,
    /// Each record's offset in `records`: the type index section.
    pub(super) offsets: Vec<u32>,
    /// Each record's hash, which covers the types it names.
    hashes: Vec<Hash>,
    /// What encoding each asked for: a range of [`Encoder::asks`].
    pub(super) asked: Vec<(u32, u32)>,
    /// The record being written: where it starts, up to where it is hashed,
    /// and its hash.
    start: u32,
    hashed: u32,
    hash: Hash,
}

impl Deref for TypeTable {
    type Target = Writer;

    fn deref(&self) -> &Writer {
        &self.records
    }
}

impl DerefMut for TypeTable {
    fn deref_mut(&mut self) -> &mut Writer {
        &mut self.records
    }
}

impl TypeTable {
    fn hash_written(&mut self) {
        let end = self.records.position();
        let written = &self.records.buf[self.hashed as usize..end as usize];
        self.hash.bytes(written);
        self.hashed = end;
    }

    /// Starts a record of tag `tag`.
    fn start(&mut self, tag: u8) {
        self.start = self.records.position();
        self.hashed = self.start;
        self.hash = Hash::default();
        self.records.u8(tag);
    }

    /// Ends the record: its number.
    pub(super) fn end(&mut self) -> u32 {
        self.hash_written();
        self.offsets.push(self.start);
        self.hashes.push(self.hash);
        self.offsets.len() as u32 - 1
    }
}

/// The record of each encoded type, by whether its body regions were erased:
/// a declaration's if there is one.
#[derive(Default)]
pub(super) struct Memo {
    /// One more than the record's number, or zero.
    records: Vec<u32>,
}

impl Memo {
    fn at(t: TyId, erased: bool) -> usize {
        t as usize * 2 + usize::from(erased)
    }

    /// The record of `t` that a declaration, or a `body`, may name.
    pub(super) fn get(&self, t: TyId, erased: bool, body: bool) -> Option<TypeRef> {
        let record = self.records.get(Memo::at(t, erased))?.checked_sub(1)?;
        (body || record & OF_BODIES == 0).then_some(TypeRef(record))
    }

    /// Sets that of `t`, one of `types`.
    pub(super) fn set(&mut self, t: TyId, erased: bool, record: TypeRef, types: usize) {
        if self.records.is_empty() {
            self.records = vec![0; types * 2];
        }
        self.records[Memo::at(t, erased)] = record.0 + 1;
    }

    pub(super) fn retain(&mut self, keep: impl Fn(TypeRef) -> bool) {
        for record in &mut self.records {
            if *record != 0 && !keep(TypeRef(*record - 1)) {
                *record = 0;
            }
        }
    }
}

/// The types, files and nodes that the body being written names.
#[derive(Default)]
pub(super) struct Named {
    types: Vec<(TyId, TypeRef)>,
    /// Each type's place in `types`, if that is there.
    places: Vec<u32>,
    files: Vec<u32>,
    pub(super) nodes: Nodes,
}

impl Named {
    /// What it names now, to go [`back`](Named::back) to.
    pub(super) fn mark(&self) -> (usize, usize) {
        (self.types.len(), self.files.len())
    }

    pub(super) fn back(&mut self, (types, files): (usize, usize)) {
        self.types.truncate(types);
        self.files.truncate(files);
    }

    /// The place of type `t`.
    fn place(&self, t: TyId) -> Option<u32> {
        let place = *self.places.get(t as usize)?;
        let there = self.types.get(place as usize);
        there.is_some_and(|&(known, _)| known == t).then_some(place)
    }

    /// Adds `t`, one of `types`, and its record.
    fn add(&mut self, t: TyId, record: TypeRef, types: usize) -> u32 {
        if self.places.is_empty() {
            self.places = vec![0; types];
        }
        let place = self.types.len() as u32;
        self.types.push((t, record));
        self.places[t as usize] = place;
        place
    }

    /// The body's number for file `file` of the bodies'.
    pub(super) fn file(&mut self, file: u32) -> u32 {
        let known = self.files.iter().position(|&known| known == file);
        known.unwrap_or_else(|| {
            self.files.push(file);
            self.files.len() - 1
        }) as u32
    }
}

/// The bodies written so far.
#[derive(Default)]
pub(super) struct Bodies {
    templates: Writer,
    /// Each one's offset and hash. The last row of a key counts, and says
    /// with the offset [`NONE`] that it has none.
    rows: Vec<(Key, u32, u64)>,
}

impl Bodies {
    /// Drops the body for `key`, if there is one.
    pub(super) fn forget(&mut self, key: Key) {
        self.rows.push((key, NONE, 0));
    }

    pub(super) fn sections(&mut self, sections: &mut [Vec<u8>; section::COUNT]) {
        let (mut rows, mut hashes) = (Writer::default(), Writer::default());
        self.rows.sort_by_key(|&(key, ..)| key);
        let last = |rows: &&[(Key, u32, u64)]| rows.last().is_some_and(|row| row.1 != NONE);
        let kept = self.rows.chunk_by(|a, b| a.0 == b.0).filter(last);
        for &((ordinal, place), offset, hash) in kept.flat_map(<[_]>::last) {
            rows.u32(ordinal);
            rows.u32(place);
            rows.u32(offset);
            hashes.u64(hash);
        }
        sections[section::BODIES] = rows.buf;
        sections[section::HASHES] = hashes.buf;
        sections[section::TEMPLATES] = std::mem::take(&mut self.templates.buf);
    }
}

impl Encoder<'_> {
    /// Which of the type tables what is being written adds to.
    pub(super) fn side(&self) -> usize {
        usize::from(self.named.is_some())
    }

    /// Starts a type record of tag `tag`.
    pub(super) fn record(&mut self, tag: u8) -> &mut TypeTable {
        let table = &mut self.types[usize::from(self.named.is_some())];
        table.start(tag);
        table
    }

    /// Writes `t` to the record that names it.
    pub(super) fn part(&mut self, t: TypeRef) {
        let (table, index) = t.place();
        let hash = self.types[table].hashes[index];
        let side = self.side();
        let table = &mut self.types[side];
        table.hash_written();
        table.hash.word(hash.0);
        table.records.vu32(match side {
            0 => t.0,
            _ => stated(t),
        });
        table.hashed = table.records.position();
    }

    pub(super) fn parts(&mut self, types: &[TypeRef]) {
        self.types[self.side()].vu32(types.len() as u32);
        types.iter().for_each(|&t| self.part(t));
    }

    /// The number of type `t` among those that the body being written names.
    pub(super) fn name_type(&mut self, t: TyId) -> Result<u32, Refused> {
        let named = self.named.as_ref().expect("a body");
        if let Some(place) = named.place(t) {
            return Ok(place);
        }
        let record = self.type_ref(t)?;
        let named = self.named.as_mut().expect("a body");
        Ok(named.add(t, record, self.typed.types.len()))
    }

    /// `site`, with its file as the body being written names it.
    pub(super) fn name_file(&mut self, site: Option<(u32, u32, u32)>) -> Option<(u32, u32, u32)> {
        let (file, line, column) = site?;
        Some((self.named.as_mut()?.file(file), line, column))
    }

    /// Writes the body for `key`. A refused one leaves nothing; one that it
    /// names may be written meanwhile.
    pub(super) fn body(
        &mut self,
        key: Key,
        write: impl FnOnce(&mut Self, &mut Writer) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let mut w = Writer {
            buf: std::mem::take(&mut self.scratch),
        };
        w.buf.clear();
        let erase = std::mem::replace(&mut self.erase, true);
        let outer = self.named.replace(self.spare.pop().unwrap_or_default());
        let written = write(self, &mut w);
        let mut named = std::mem::replace(&mut self.named, outer).expect("a body");
        self.erase = erase;
        if written.is_ok() {
            self.add_body(key, &named, &w.buf);
        }
        named.back((0, 0));
        self.spare.push(named);
        self.scratch = w.buf;
        written
    }

    fn add_body(&mut self, key: Key, named: &Named, bytes: &[u8]) {
        let mut hash = Hash::default();
        hash.bytes(bytes);
        let templates = &mut self.templates.templates;
        let offset = templates.position();
        templates.u32(0);
        templates.vu32(named.types.len() as u32);
        for &(_, t) in &named.types {
            templates.vu32(stated(t));
            let (table, index) = t.place();
            hash.word(self.types[table].hashes[index].0);
        }
        templates.vu32(named.files.len() as u32);
        for &file in &named.files {
            templates.vu32(file);
            hash.bytes(self.site_files[1].paths[file as usize].as_bytes());
        }
        templates.buf.extend_from_slice(bytes);
        let length = templates.position() - offset - 4;
        templates.buf[offset as usize..][..4].copy_from_slice(&length.to_le_bytes());
        self.templates.rows.push((key, offset, hash.0));
    }
}

/// How a body and its types name type `t`.
fn stated(t: TypeRef) -> u32 {
    t.0.rotate_left(1)
}

/// The files of sites, in the order that they are first named.
#[derive(Default)]
pub(super) struct Files {
    pub(super) paths: Vec<String>,
    numbers: FxMap<String, u32>,
}

impl Files {
    /// The number of `path`.
    pub(super) fn number(&mut self, path: &str) -> u32 {
        if let Some(&number) = self.numbers.get(path) {
            return number;
        }
        let number = self.paths.len() as u32;
        self.paths.push(path.to_owned());
        self.numbers.insert(path.to_owned(), number);
        number
    }
}
