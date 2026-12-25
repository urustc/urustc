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
use crate::names::apit::ANONYMOUS;
use crate::names::intern::NameId;
use crate::names::{Def, DefKind, FxMap};

/// The names section under construction: each distinct name once, in
/// first-use order.
#[derive(Default)]
pub struct Names {
    ids: FxMap<NameId, u32>,
    ends: Vec<u32>,
    text: Vec<u8>,
    /// The names of `impl Trait` parameters, by position.
    anonymous: Vec<u32>,
    /// The scope of the function that has the last one, and its position.
    last: (u32, usize),
}

impl Names {
    /// The index of `name`, whose text is `text`.
    pub fn id(&mut self, name: NameId, text: &str) -> u32 {
        if let Some(&id) = self.ids.get(&name) {
            return id;
        }
        let id = self.add(text);
        self.ids.insert(name, id);
        id
    }

    /// The name of definition `d`, whose text is `text`. An `impl Trait`
    /// parameter's holds its syntax node, which any edit before it changes:
    /// its position among its function's, defined in a row, stands for it.
    pub fn of(&mut self, d: &Def, text: &str) -> u32 {
        if d.kind != DefKind::Generic || !text.starts_with(ANONYMOUS) {
            return self.id(d.name, text);
        }
        let position = match self.last.0 == d.scope {
            true => self.last.1 + 1,
            false => 0,
        };
        self.last = (d.scope, position);
        if position == self.anonymous.len() {
            let id = self.add(&format!("{ANONYMOUS}{position}"));
            self.anonymous.push(id);
        }
        self.anonymous[position]
    }

    fn add(&mut self, text: &str) -> u32 {
        let id = self.ends.len() as u32;
        self.text.extend_from_slice(text.as_bytes());
        self.ends.push(self.text.len() as u32);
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

/// The packet: the preamble `w`, its build and its interface, the directory,
/// then the sections in their file order ([`section::physical`]).
pub fn assemble(mut w: Writer, sections: &[Vec<u8>; section::COUNT]) -> Vec<u8> {
    let stated = section::physical().filter(|s| !section::BY_KEY.contains(s));
    let parts = std::iter::once(&w.buf).chain(stated.map(|s| &sections[s]));
    let interface = hash(&parts.map(Vec::as_slice).collect::<Vec<_>>()).to_le_bytes();
    let [instances, lines, asked] = section::BY_KEY.map(|s| &*sections[s]);
    let build = hash(&[&interface, instances, lines, asked]).to_le_bytes();
    w.buf.extend_from_slice(&build);
    w.buf.extend_from_slice(&interface);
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
    w.buf
}

/// Rewrites `section::DYLIB_DEPS` of an already-assembled metadata packet to
/// record how a linked dylib resolved each dependency, preserving the crate's
/// original hashes so `.rmeta`, `.rlib` and `.so` share one `Identity`.
pub fn with_dylib_deps(
    metadata: &[u8],
    formats: &[super::link::DepLink],
) -> Result<Vec<u8>, String> {
    let mut r = super::wire::Reader::new(metadata, 0);
    let err = |e: super::wire::Malformed| e.0.to_owned();
    if r.take(8).map_err(err)? != super::MAGIC {
        return Err("metadata magic or schema mismatch".into());
    }
    r.take(7).map_err(err)?; // target(4) + abi(1) + version(2)
    let _ = r.bytes().map_err(err)?; // name
    let _ = r.bytes().map_err(err)?; // disambiguator
    match r.u8().map_err(err)? {
        0 => {}
        1 => {
            let _ = r.bytes().map_err(err)?;
        }
        _ => return Err("invalid metadata source descriptor".into()),
    }
    let preamble_end = r.pos();
    let hashes = r.take(32).map_err(err)?;
    let mut old_sections = [(0u32, 0u32); section::COUNT];
    for slot in &mut old_sections {
        *slot = (r.u32().map_err(err)?, r.u32().map_err(err)?);
    }
    let mut dylib_section = Writer::default();
    super::link::write_dylib_deps(&mut dylib_section, Some(formats));
    let mut out = Writer::default();
    out.buf.extend_from_slice(&metadata[..preamble_end]);
    out.buf.extend_from_slice(hashes);
    let mut at = out.buf.len() + 8 * section::COUNT;
    let mut new_sections = [(0u32, 0u32); section::COUNT];
    for s in section::physical() {
        let len = match s {
            section::DYLIB_DEPS => dylib_section.buf.len() as u32,
            _ => old_sections[s].1,
        };
        new_sections[s] = (at as u32, len);
        at += len as usize;
    }
    for (offset, len) in new_sections {
        out.u32(offset);
        out.u32(len);
    }
    out.buf.reserve(at - out.buf.len());
    for s in section::physical() {
        if s == section::DYLIB_DEPS {
            out.buf.extend_from_slice(&dylib_section.buf);
        } else {
            let (off, len) = old_sections[s];
            let slice = metadata
                .get(off as usize..off as usize + len as usize)
                .ok_or_else(|| "truncated metadata".to_owned())?;
            out.buf.extend_from_slice(slice);
        }
    }
    Ok(out.buf)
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

/// The bytes that the four [`Lanes`] of a hash take at a time.
const BLOCK: usize = 32;

/// Lanes that each take every fourth word, so that the processor works on
/// all of them at once.
struct Blocks([Lanes; 4]);

impl Blocks {
    const NEW: Blocks = Blocks([Lanes(K0, K1), Lanes(K1, K0), Lanes(!K0, K1), Lanes(K0, !K1)]);

    /// Takes `bytes`: whole blocks, or the last of a part.
    fn add(&mut self, bytes: &[u8]) {
        let (blocks, rest) = bytes.as_chunks::<BLOCK>();
        for block in blocks {
            for (lanes, &bytes) in self.0.iter_mut().zip(block.as_chunks::<8>().0) {
                lanes.add(u64::from_le_bytes(bytes));
            }
        }
        for (lanes, bytes) in self.0.iter_mut().zip(rest.chunks(8)) {
            let mut word = [0; 8];
            word[..bytes.len()].copy_from_slice(bytes);
            lanes.add(u64::from_le_bytes(word));
        }
    }

    /// Ends a part of `length` bytes.
    fn end(&mut self, length: u64) {
        self.0[0].add(length);
    }

    fn finish(self) -> u128 {
        let [mut all, others @ ..] = self.0;
        for Lanes(a, b) in others {
            all.add(a);
            all.add(b);
        }
        all.finish()
    }
}

/// The hash of `parts`.
pub fn hash(parts: &[&[u8]]) -> super::Build {
    let mut blocks = Blocks::NEW;
    for part in parts {
        blocks.add(part);
        blocks.end(part.len() as u64);
    }
    blocks.finish()
}

/// The length of what `file` has left, and its [`hash`]. A large file goes
/// through a buffer that stays in the processor's cache.
pub fn hash_file(mut file: impl std::io::Read) -> std::io::Result<(u64, super::Build)> {
    let mut blocks = Blocks::NEW;
    let (mut buffer, mut length, mut held) = (vec![0u8; BLOCK << 12], 0, 0);
    loop {
        match file.read(&mut buffer[held..]) {
            Ok(0) => {
                blocks.add(&buffer[..held]);
                blocks.end(length);
                return Ok((length, blocks.finish()));
            }
            Ok(read) => {
                held += read;
                length += read as u64;
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
        if held == buffer.len() {
            blocks.add(&buffer);
            held = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::link::{DepLink, Link};
    use super::super::marks::{Legacy, Places, Stability};
    use super::super::{ABI, Artifact, MAGIC, TARGET, VERSION, macros, section};
    use super::{Names, Writer, assemble, closures, with_dylib_deps};
    use crate::edition::Edition;

    fn minimal_artifact(name: &str, deps: &[(&str, &str, u128)], uses_recorded: bool) -> Vec<u8> {
        let mut w = Writer::default();
        w.buf.extend_from_slice(&MAGIC);
        w.u32(TARGET);
        w.u8(ABI);
        w.u16(VERSION);
        w.str(name);
        w.str("dis");
        w.u8(0);
        let mut sections: [Vec<u8>; section::COUNT] = Default::default();
        let part = |write: &dyn Fn(&mut Writer)| {
            let mut w = Writer::default();
            write(&mut w);
            w.buf
        };
        sections[section::DEPS] = part(&|w| {
            w.u32(deps.len() as u32);
            for &(n, d, b) in deps {
                w.str(n);
                w.str(d);
                w.u64(b as u64);
                w.u64((b >> 64) as u64);
            }
        });
        for s in [
            section::ROLES,
            section::PRIMITIVES,
            section::EXTENSIONS,
            section::FILES,
        ] {
            sections[s] = part(&|w| w.u32(0));
        }
        sections[section::LEGACY] = part(&|w| Legacy::write(&[], w));
        sections[section::PLACES] = part(&|w| Places::default().write(w));
        sections[section::STABILITY] = part(&|w| Stability::write(&[], Default::default(), w));
        sections[section::NAMES] = Names::default().section();
        sections[section::CLOSURES] = closures(0, &[]);
        sections[section::LINK] = part(&|w| Link::default().write_section(w, uses_recorded));
        sections[section::MACROS] = part(&|w| macros::write(w, Edition::E2024, &[], &[], &[]));
        assemble(w, &sections)
    }

    #[test]
    fn with_dylib_deps_preserves_build_identity() {
        let bytes = minimal_artifact("dep", &[("common", "c1", 7), ("std", "hosted", 9)], true);
        let orig = Artifact::admit_from(bytes.clone(), None, bytes.len() as u64).expect("admits");
        assert!(orig.uses_recorded);
        assert_eq!(orig.dylib_deps, None);

        let rewritten = with_dylib_deps(&bytes, &[DepLink::Dynamic, DepLink::Static]).expect("ok");
        let dylib = Artifact::admit_from(rewritten.clone(), None, rewritten.len() as u64)
            .expect("rewritten admits");
        assert_eq!(dylib.identity(), orig.identity());
        assert_eq!(
            dylib.dylib_deps,
            Some(vec![DepLink::Dynamic, DepLink::Static])
        );
    }

    #[test]
    fn old_metadata_version_is_rejected() {
        let mut bytes = minimal_artifact("old", &[], true);
        // Header: MAGIC(8) + TARGET(4) + ABI(1) + VERSION(2) at bytes 13..15.
        bytes[13..15].copy_from_slice(&48u16.to_le_bytes());
        assert!(Artifact::admit_from(bytes.clone(), None, bytes.len() as u64).is_err());
    }

    #[test]
    fn a_hash_tells_every_bit_and_every_part() {
        let bytes = [0u8; 100];
        let mut seen = std::collections::HashSet::from([super::hash(&[&bytes])]);
        for bit in 0..800 {
            let mut other = bytes;
            other[bit / 8] ^= 1 << (bit % 8);
            assert!(seen.insert(super::hash(&[&other])), "bit {bit}");
        }
        for at in 0..=100 {
            let parts: [&[u8]; 2] = [&bytes[..at], &bytes[at..]];
            assert!(seen.insert(super::hash(&parts)), "a part of {at} bytes");
            assert!(at == 100 || seen.insert(super::hash(&[&bytes[..at]])));
        }
    }

    /// Gives at most `1` bytes a read, as a file may.
    struct Slow<'b>(&'b [u8], usize);

    impl std::io::Read for Slow<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let (now, later) = self.0.split_at(self.0.len().min(self.1).min(buffer.len()));
            buffer[..now.len()].copy_from_slice(now);
            self.0 = later;
            Ok(now.len())
        }
    }

    #[test]
    fn a_file_has_the_hash_of_its_bytes() {
        let bytes: Vec<u8> = (0..400_000u32).map(|n| (n * 7 >> 3) as u8).collect();
        let whole = 1 << 17;
        let ends = [
            0,
            1,
            7,
            8,
            9,
            31,
            32,
            33,
            whole - 1,
            whole,
            whole + 1,
            2 * whole,
        ];
        for length in ends.into_iter().chain([bytes.len()]) {
            let bytes = &bytes[..length];
            let expected = (length as u64, super::hash(&[bytes]));
            for most in [usize::MAX, 4099] {
                let found = super::hash_file(Slow(bytes, most)).expect("no error");
                assert_eq!(found, expected, "{length} bytes, {most} a read");
            }
        }
    }
}
