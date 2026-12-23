//! The artifact's container (version 37). After the preamble (the header,
//! the crate's identity and its source profile) a directory gives each
//! section's offset and length ([`section`]), so a client reads a
//! section, and one record of a fixed table, without parsing what
//! precedes it: admitting a provider costs its small sections, and
//! naming a declaration costs that declaration.
//!
//! The fixed tables are the heads ([`super::HEAD_BYTES`] each), the
//! type index (each type record's offset), the namespace
//! ([`super::BINDING_BYTES`] each) and the traits' members. The names
//! section holds each distinct name once; heads and bindings name theirs
//! by index.

use super::wire::Writer;
use super::{Head, section};
use crate::names::FxMap;
use crate::names::intern::NameId;

/// The names section under construction: each distinct name once, in
/// first-use order.
#[derive(Default)]
pub struct Names {
    ids: FxMap<NameId, u32>,
    ends: Vec<u32>,
    text: Vec<u8>,
}

impl Names {
    /// The index of `name`, whose text is `text`.
    pub fn id(&mut self, name: NameId, text: &str) -> u32 {
        if let Some(&id) = self.ids.get(&name) {
            return id;
        }
        let id = self.ends.len() as u32;
        self.text.extend_from_slice(text.as_bytes());
        self.ends.push(self.text.len() as u32);
        self.ids.insert(name, id);
        id
    }

    /// The section: the names' count, a zero and their end offsets, then
    /// their bytes ([`super::Artifact::name`]).
    pub fn section(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.u32(self.ends.len() as u32);
        w.u32(0);
        self.ends.iter().for_each(|&end| w.u32(end));
        w.buf.extend_from_slice(&self.text);
        w.buf
    }
}

impl Head {
    /// A head to write: its flags hold its namespace.
    pub fn new(kind: super::DeclKind, name: u32, parent: u32, payload: u32) -> Head {
        Head {
            kind,
            sub: 0,
            flags: 0,
            value_ns: false,
            name,
            parent,
            payload,
            link: super::ROOT,
        }
    }

    /// The head's record ([`super::Artifact::head_at`]).
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.kind as u8);
        w.u8(self.sub);
        w.u8(self.flags);
        w.u8(0);
        w.u32(self.name);
        w.u32(self.parent);
        w.u32(self.payload);
        w.u32(self.link);
    }
}

/// The closures section (version 26): the provider's closure count, the
/// entries' count, a zero and their end offsets, then their records
/// ([`super::Artifact::closure`]).
pub fn closures(count: u32, entries: &[Vec<u8>]) -> Vec<u8> {
    let mut w = Writer::default();
    w.u32(count);
    w.u32(entries.len() as u32);
    w.u32(0);
    let mut end = 0;
    for entry in entries {
        end += entry.len() as u32;
        w.u32(end);
    }
    for entry in entries {
        w.buf.extend_from_slice(entry);
    }
    w.buf
}

/// The packet: the preamble `w`, its build, the directory, then the
/// sections in their file order ([`section::physical`]).
pub fn assemble(mut w: Writer, sections: &[Vec<u8>; section::COUNT]) -> Vec<u8> {
    let build = w.buf.len();
    w.u64(0);
    w.u64(0);
    let mut at = w.buf.len() + 8 * section::COUNT;
    let mut offsets = [0u32; section::COUNT];
    for s in section::physical() {
        offsets[s] = at as u32;
        at += sections[s].len();
    }
    for (s, &offset) in offsets.iter().enumerate() {
        w.u32(offset);
        w.u32(sections[s].len() as u32);
    }
    w.buf.reserve(at - w.buf.len());
    for s in section::physical() {
        w.buf.extend_from_slice(&sections[s]);
    }
    let (named, stated) = w.buf.split_at(build + 16);
    let hash = hash(&[&named[..build], stated]);
    w.buf[build..build + 16].copy_from_slice(&hash.to_le_bytes());
    w.buf
}

/// A 128-bit hash in the making: two lanes of a folded multiplication per
/// word.
#[derive(Clone, Copy)]
pub struct Lanes(u64, u64);

const K0: u64 = 0x9e37_79b9_7f4a_7c15;
const K1: u64 = 0xc2b2_ae3d_27d4_eb4f;

#[inline(always)]
fn fold(a: u64, b: u64) -> u64 {
    let product = u128::from(a) * u128::from(b);
    product as u64 ^ (product >> 64) as u64
}

impl Lanes {
    pub const NEW: Lanes = Lanes(K0, K1);

    #[inline(always)]
    pub fn add(&mut self, word: u64) {
        self.0 = fold(self.0 ^ word, K0).rotate_left(29) ^ word;
        self.1 = fold(self.1 ^ word, K1).rotate_left(29) ^ word;
    }

    pub fn finish(self) -> u128 {
        u128::from(fold(self.0, K1)) | u128::from(fold(self.1, K0)) << 64
    }
}

/// The hash of `parts`, eight bytes a word.
pub fn hash(parts: &[&[u8]]) -> super::Build {
    let mut lanes = Lanes::NEW;
    for part in parts {
        let (chunks, rem) = part.as_chunks::<8>();
        for &chunk in chunks {
            lanes.add(u64::from_le_bytes(chunk));
        }
        let mut last = [0u8; 8];
        last[..rem.len()].copy_from_slice(rem);
        lanes.add(u64::from_le_bytes(last));
        lanes.add(part.len() as u64);
    }
    lanes.finish()
}
