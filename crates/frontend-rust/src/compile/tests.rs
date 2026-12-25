//! What an edit of a library changes in its metadata.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Host, Request, Source, Until, View, Wants, compile};
use crate::expand::ExpandProvider;
use crate::expand::procedural::host::{Failure, MacroHost};
use crate::metadata::profiles::{PROVIDING_PROFILE, SourceRole};
use crate::names::{Provided, RootSource, SourceProvider};

/// A library of one file, and its metadata.
#[derive(Default)]
struct Library(Vec<u8>);

impl SourceProvider for Library {
    fn exists(&mut self, _: &Path) -> bool {
        false
    }

    fn load(&mut self, _: &Path) -> Result<Provided, String> {
        Err("missing".into())
    }
}

impl ExpandProvider for Library {
    fn env(&mut self, _: &str) -> Option<Result<String, ()>> {
        None
    }

    fn read_raw(&mut self, _: &Path) -> Result<Vec<u8>, String> {
        Err("missing".into())
    }

    fn start(&mut self, _: &Path, _: &str, _: Duration) -> Result<Box<dyn MacroHost>, Failure> {
        Err(Failure::Identity)
    }
}

impl Host for Library {
    fn write(&mut self, _: &Path, _: &[u8]) -> Result<(), String> {
        Ok(())
    }

    fn publish(&mut self, metadata: Vec<u8>) -> Result<(), String> {
        self.0 = metadata;
        Ok(())
    }
}

/// The metadata of a library that has functions with the bodies `private`,
/// which no client sees, and `published`, which each may expand.
fn metadata(private: &str, published: &str, level: u32) -> Vec<u8> {
    let text = format!(
        "#![feature(no_core, lang_items)]\n#![no_core]\n\
         #[lang = \"pointee_sized\"] pub trait PointeeSized {{}}\n\
         #[lang = \"meta_sized\"] pub trait MetaSized: PointeeSized {{}}\n\
         #[lang = \"sized\"] pub trait Sized: MetaSized {{}}\n\
         #[lang = \"copy\"] pub trait Copy {{}}\n\
         impl Copy for u32 {{}}\n\
         pub trait Named {{ fn number(&self) -> u32; }}\n\
         #[inline(never)] pub fn opaque(n: u32) -> u32 {{ {private} }}\n\
         #[inline] pub fn of(a: impl Named, b: impl Named) -> u32 {{ a.number(); b.number() }}\n\
         #[inline] pub fn generic<T: Copy + Named>(v: T, n: u32) -> u32 {{ let w = v; {published} }}\n"
    );
    let path = PathBuf::from("lib.rs");
    let source = Source {
        root: RootSource {
            text,
            identity: Some(path.clone()),
            path,
        },
        file_name: "lib.rs".into(),
        graph: Default::default(),
    };
    let request = Request {
        view: View::LowIr,
        cfg: Vec::new(),
        edition: crate::edition::Edition::E2024,
        crate_name: Some("steady".into()),
        library: Some("1".into()),
        object: None,
        source: SourceRole::Core {
            profile: Some(PROVIDING_PROFILE.into()),
        },
        guests: Vec::new(),
        procedural: Default::default(),
        cap_lints: true,
        unwind: false,
        wrapping: true,
        level,
        until: Until::Lowered,
        wants: Wants {
            metadata: true,
            ..Wants::default()
        },
        session: None,
    };
    let mut library = Library::default();
    let compiled = compile(source, &request, &mut library, &mut Vec::new());
    assert!(compiled.is_ok(), "{:?}", compiled.err());
    assert!(!library.0.is_empty());
    library.0
}

/// An edit of a body that is not published leaves the metadata alone,
/// although it renumbers every syntax node and local after it.
#[test]
fn metadata_does_not_change_with_a_body_that_no_client_sees() {
    let long = "let mut a = n; ".to_owned() + &"a = opaque(a); ".repeat(40);
    for level in [0, 3] {
        let before = metadata(&format!("{long} a"), "n", level);
        let edited = format!("let c = opaque(n); let d = opaque(c); {long} opaque(d)");
        assert!(before == metadata(&edited, "n", level), "-O{level}");
        assert!(
            before != metadata(&format!("{long} a"), "7", level),
            "-O{level}"
        );
    }
}

/// What moves to other lines, whole functions or a call in a published one,
/// changes the table of lines alone.
#[test]
fn moved_lines_change_the_lines_section_alone() {
    use crate::metadata::{lines, section};
    for level in [0, 3] {
        let before = metadata("n", "\nw.number()", level);
        for (private, published) in [("n\n\n", "\nw.number()"), ("n", "\n\n\nw.number()")] {
            let after = metadata(private, published, level);
            let changed = lines::changed(&before, &after);
            assert_eq!(changed, [section::LINES], "-O{level}");
        }
    }
}
