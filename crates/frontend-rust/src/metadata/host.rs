//! A procedural-macro crate's metadata: its entries alone, as the root
//! module's macros. A dependent sees no other item of the crate and none
//! of the crates it was compiled with, which are the host's; it starts
//! the host, the file that holds the metadata, for its macros'
//! expansions.

use super::link::Link;
use super::macros::{self, EntryDecl, MacroBinding, MacroDecl};
use super::marks::{Legacy, Places, Stability};
use super::wire::Writer;
use super::{ABI, MAGIC, ROOT, pack, schema_word, section};
use crate::configuration::Platform;
use crate::edition::Edition;
use crate::expand::procedural::interface::Entry;

/// The profile of a macro crate's artifact.
pub const PROFILE: &str = "procedural-macros-v1";

/// The artifact of macro crate `name` of `edition` with `entries`, for the
/// host `platform`.
pub fn interface(
    platform: Platform,
    (name, disambiguator): (&str, &str),
    edition: Edition,
    entries: &[Entry],
) -> Vec<u8> {
    let decls: Vec<MacroDecl> = (entries.iter())
        .map(|entry| MacroDecl {
            name: entry.name.clone(),
            body: String::new(),
            local_inner: false,
            allow: 0,
            deprecated: None,
            builtin: String::new(),
            features: Vec::new(),
            entry: Some(EntryDecl {
                kind: entry.kind,
                helpers: entry.helpers.clone(),
                location: entry.location.clone(),
            }),
        })
        .collect();
    let bindings: Vec<MacroBinding> = (0u32..)
        .zip(entries)
        .map(|(index, entry)| MacroBinding {
            module: ROOT,
            name: entry.name.clone(),
            krate: 0,
            index,
        })
        .collect();
    let mut w = Writer::default();
    w.buf.extend_from_slice(&MAGIC);
    w.u32(platform.code());
    w.u8(ABI);
    w.u16(schema_word(Some(PROFILE)));
    w.str(name);
    w.str(disambiguator);
    w.u8(1);
    w.str(PROFILE);
    let part = |write: &dyn Fn(&mut Writer)| {
        let mut w = Writer::default();
        write(&mut w);
        w.buf
    };
    let mut sections = [const { Vec::new() }; section::COUNT];
    // Counted sections without a record.
    for s in [
        section::DEPS,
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
    sections[section::NAMES] = pack::Names::default().section();
    sections[section::CLOSURES] = vec![0; 4];
    sections[section::LINK] = part(&|w| Link::default().write_section(w, false));
    sections[section::MACROS] = part(&|w| macros::write(w, edition, &decls, &bindings, &[]));
    pack::assemble(w, &sections)
}

#[cfg(test)]
mod tests {
    use super::interface;
    use crate::edition::Edition;
    use crate::expand::procedural::interface::{Entry, EntryKind};
    use crate::metadata::Artifact;

    #[test]
    fn an_interface_reads_back() {
        let entry = Entry {
            kind: EntryKind::Derive,
            name: "Name".into(),
            function: "derive_name".into(),
            helpers: vec!["skip".into()],
            location: "src/lib.rs:1:1".into(),
        };
        let bytes = interface(Default::default(), ("m", "d"), Edition::E2021, &[entry]);
        let read =
            Artifact::admit_from(bytes.clone(), None, bytes.len() as u64).expect("an artifact");
        assert!(read.hosts_macros() && !read.is_source_core() && !read.provides());
        assert_eq!((read.macros.len(), read.macro_bindings.len()), (1, 1));
        assert_eq!(read.edition, Edition::E2021);
        let found = read.macros[0].entry.as_ref().expect("an entry");
        assert_eq!(
            (found.kind, &found.helpers[..]),
            (EntryKind::Derive, &["skip".to_owned()][..])
        );
    }
}
