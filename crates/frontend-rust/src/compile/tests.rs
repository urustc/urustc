//! What an edit of a library changes in its metadata.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Host, Request, Source, Until, View, Wants, compile};
use crate::expand::ExpandProvider;
use crate::expand::procedural::host::{Failure, MacroHost};
use crate::metadata::Graph;
use crate::metadata::profiles::{HOSTED_CORE_PROFILE, SourceRole};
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

/// The start of a core.
const CORE: &str = r#"#![feature(no_core, lang_items, auto_traits, unboxed_closures)]
#![no_core]
#[lang = "pointee_sized"] pub trait PointeeSized {}
#[lang = "meta_sized"] pub trait MetaSized: PointeeSized {}
#[lang = "sized"] pub trait Sized: MetaSized {}
#[lang = "legacy_receiver"] pub trait LegacyReceiver: PointeeSized {}
impl<T: PointeeSized> LegacyReceiver for &T {}
impl<T: PointeeSized> LegacyReceiver for &mut T {}
#[lang = "sync"] pub unsafe auto trait Sync {}
#[lang = "clone"] pub trait Clone: Sized { #[lang = "clone_fn"] fn clone(&self) -> Self; }
#[lang = "copy"] pub trait Copy: Clone {}
impl Clone for u32 { fn clone(&self) -> u32 { *self } }
impl Copy for u32 {}
#[lang = "tuple_trait"] pub trait Tuple {}
#[lang = "fn_once"] pub trait FnOnce<A: Tuple> {
    #[lang = "fn_once_output"] type Output;
    extern "rust-call" fn call_once(self, args: A) -> Self::Output;
}
#[lang = "fn_mut"] pub trait FnMut<A: Tuple>: FnOnce<A> {
    extern "rust-call" fn call_mut(&mut self, args: A) -> Self::Output;
}
#[lang = "fn"] pub trait Fn<A: Tuple>: FnMut<A> {
    extern "rust-call" fn call(&self, args: A) -> Self::Output;
}
"#;

/// The metadata of library `name` of source `text`, and its program's text.
fn library(
    (name, text): (&str, String),
    source: SourceRole,
    graph: Graph,
    level: u32,
) -> (Vec<u8>, String) {
    let path = PathBuf::from("lib.rs");
    let root = Source {
        root: RootSource {
            text,
            identity: Some(path.clone()),
            path,
        },
        file_name: "lib.rs".into(),
        graph,
    };
    let request = Request {
        view: View::LowIr,
        cfg: Vec::new(),
        edition: crate::edition::Edition::E2024,
        crate_name: Some(name.into()),
        library: Some("1".into()),
        object: None,
        source,
        guests: Vec::new(),
        procedural: Default::default(),
        cap_lints: true,
        unwind: false,
        wrapping: true,
        level,
        until: Until::Lowered,
        wants: Wants {
            metadata: true,
            text: true,
            ..Wants::default()
        },
        session: None,
    };
    let (mut library, mut text) = (Library::default(), Vec::new());
    let compiled = compile(root, &request, &mut library, &mut text);
    assert!(compiled.is_ok(), "{:?}", compiled.err());
    assert!(!library.0.is_empty());
    (library.0, String::from_utf8(text).expect("text"))
}

/// The metadata of the toolchain's core whose source goes on as `rest`.
fn hosted(rest: &str, level: u32) -> Vec<u8> {
    let role = SourceRole::Core {
        profile: Some(HOSTED_CORE_PROFILE.into()),
    };
    library(
        ("core", format!("{CORE}{rest}")),
        role,
        Graph::default(),
        level,
    )
    .0
}

/// The metadata of library `top` of source `text`, a client of the core of
/// metadata `core`, and its program's text.
fn client(text: &str, core: &[u8], level: u32) -> (Vec<u8>, String) {
    let role = SourceRole::Client {
        name: "core".into(),
        disambiguator: "1".into(),
        library: true,
    };
    library(
        ("top", text.into()),
        role,
        Graph::of(&[("core", core)]),
        level,
    )
}

/// The metadata of a library that has functions with the bodies `private`,
/// which no client sees, and `published`, which each may expand.
fn metadata(private: &str, published: &str, level: u32) -> Vec<u8> {
    let rest = format!(
        "pub trait Named {{ fn number(&self) -> u32; }}\n\
         #[inline(never)] pub fn run<F: FnOnce(u32) -> u32>(f: F) -> u32 {{ f(1) }}\n\
         #[inline(never)] pub fn opaque(n: u32) -> u32 {{ {private} }}\n\
         #[inline] pub fn of(a: impl Named, b: impl Named) -> u32 {{ a.number(); b.number() }}\n\
         #[inline] pub fn held(n: u32) -> u32 {{ run(|m| {{ opaque(m); n }}) }}\n\
         #[inline] pub fn generic<T: Copy + Named>(v: T, n: u32) -> u32 {{ let w = v; {published} }}\n"
    );
    hosted(&rest, level)
}

/// An edit of a body that is not published leaves the metadata alone,
/// although it renumbers every syntax node, local and closure after it.
#[test]
fn metadata_does_not_change_with_a_body_that_no_client_sees() {
    let long = "let mut a = n; ".to_owned() + &"a = opaque(a); ".repeat(40);
    for level in [0, 3] {
        let before = metadata(&format!("{long} a"), "n", level);
        for edited in [
            format!("let c = opaque(n); let d = opaque(c); {long} opaque(d)"),
            format!("let c = run(|m| opaque(m)); {long} run(|m| {{ opaque(c); m }})"),
        ] {
            assert!(before == metadata(&edited, "n", level), "-O{level}");
        }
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
    use crate::metadata::{changed_sections, section};
    for level in [0, 3] {
        let before = metadata("n", "\nw.number()", level);
        for (private, published) in [("n\n\n", "\nw.number()"), ("n", "\n\n\nw.number()")] {
            let after = metadata(private, published, level);
            let changed = changed_sections(&before, &after);
            assert_eq!(changed, Some(vec![section::LINES]), "-O{level}");
        }
    }
}

/// A crate's names do not count what is in the crates it depends on.
#[test]
fn symbols_do_not_change_with_a_new_item_in_a_dependency() {
    let top = "#![feature(no_core)]\n#![no_core]\nuse core::{Copy, FnOnce, Sized, Sync};\n\
         static HIDDEN: u32 = 1;\n\
         #[inline] pub fn read() -> u32 { HIDDEN }\n\
         pub fn pick<T: Copy>(a: T, _: T) -> T { a }\n\
         pub fn ordinary(n: u32) -> u32 { pick(n, core::run(|m| { core::opaque(m); n })) }\n";
    let bottom = "#[inline(never)] pub fn run<F: FnOnce(u32) -> u32>(f: F) -> u32 { f(1) }\n\
         #[inline(never)] pub fn opaque(n: u32) -> u32 { n }\n";
    let defined = |bottom: &str, level: u32| {
        let (_, text) = client(top, &hosted(bottom, level), level);
        let named = |line: &str| {
            let words = line.split([' ', '(']);
            let symbol = words
                .map(str::to_owned)
                .find(|word| word.starts_with("@rgc$3_746f70"));
            symbol.filter(|_| !line.starts_with(' '))
        };
        text.lines().filter_map(named).collect::<Vec<_>>()
    };
    for level in [0, 3] {
        let before = defined(bottom, level);
        assert!(before.len() > 3, "{before:?}");
        let new = format!("fn hidden() -> u32 {{ run(|m| m) }}\nstruct Hidden(u32);\n{bottom}");
        assert_eq!(before, defined(&new, level), "-O{level}");
    }
}

/// A client of a library is current while what it asked by key has the same
/// answers: an instance it calls, and the lines of a function that it
/// compiled.
#[test]
fn a_client_is_stale_when_what_it_asked_has_changed() {
    let bottom = |before: &str, uses: &str| {
        format!(
            "pub trait Named: Copy {{ fn number(&self) -> u32; }}\n\
             impl Named for u32 {{ fn number(&self) -> u32 {{ *self }} }}\n{before}\
             pub fn pick<T: Copy>(a: T, _: T) -> T {{ a }}\n\
             pub fn next<T: Named>(a: T) -> T {{\na.number(); a }}\n\
             #[inline(never)] pub fn uses(n: u32) -> u32 {{ {uses} }}\n\
             pub fn last<T: Named>(a: T) -> T {{\na.number(); a }}\n"
        )
    };
    let top = "#![feature(no_core)]\n#![no_core]\nuse core::Sized;\n\
         pub fn top(n: u32) -> u32 { core::pick(core::next(n), n) }\n";
    let first = hosted(&bottom("", "pick(n, n)"), 0);
    let (metadata, _) = client(top, &first, 0);
    let interface = |core: &[u8]| Graph::of(&[("core", core)]).crates[0].interface;
    let stale = |core: &[u8]| Graph::of(&[("core", core), ("top", &metadata)]).stale();
    assert_eq!(stale(&first), Ok(()));
    let cases = [
        // What it calls and holds is where it was.
        ("", "pick(n, n);\npick(n, n)", true),
        // The instance is no longer there.
        ("", "n", false),
        // The function has moved.
        ("\n", "pick(n, n)", false),
    ];
    for (before, uses, current) in cases {
        let now = hosted(&bottom(before, uses), 0);
        assert!(now != first, "{before:?} {uses:?}");
        assert_eq!(interface(&now), interface(&first), "{before:?} {uses:?}");
        assert_eq!(stale(&now).is_ok(), current, "{before:?} {uses:?}");
    }
    let published = bottom("", "pick(n, n)").replace("{ *self }", "{ 3 }");
    assert!(interface(&hosted(&published, 0)) != interface(&first));
}
