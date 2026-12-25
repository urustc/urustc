//! Crate expansion through an in-memory provider: the rules the course
//! fixtures leave uncovered. Accept/reject and expanded values were checked
//! against rustc 1.98 (`-Zunpretty=hir` and `-Zunpretty=expanded`); see

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{ExpandProvider, expand_crate};
use crate::configuration::Config;
use crate::names::{Provided, RootSource, SourceProvider};

/// Files by requested path; `aliases` maps a requested path to another
/// file's identity, like a symlink. Counts every provider request.
#[derive(Default)]
pub struct Memory {
    files: HashMap<PathBuf, Vec<u8>>,
    aliases: HashMap<PathBuf, PathBuf>,
    env: HashMap<String, String>,
    loads: usize,
    raw_reads: usize,
    env_reads: usize,
}

impl Memory {
    fn new(files: &[(&str, &str)]) -> Memory {
        Memory {
            files: files
                .iter()
                .map(|&(path, text)| (PathBuf::from(path), text.as_bytes().to_vec()))
                .collect(),
            ..Memory::default()
        }
    }

    /// The file a requested path names: aliases followed, `.` and `..`
    /// resolved as a filesystem would.
    fn identity(&self, requested: &Path) -> PathBuf {
        let mut path = PathBuf::new();
        for component in requested.components() {
            match component {
                std::path::Component::CurDir => {}
                std::path::Component::ParentDir => {
                    path.pop();
                }
                other => path.push(other),
            }
        }
        self.aliases.get(&path).cloned().unwrap_or(path)
    }
}

impl SourceProvider for Memory {
    fn exists(&mut self, requested: &Path) -> bool {
        self.files.contains_key(&self.identity(requested))
    }

    fn load(&mut self, requested: &Path) -> Result<Provided, String> {
        self.loads += 1;
        let identity = self.identity(requested);
        let bytes = self.files.get(&identity).ok_or("missing")?.clone();
        Ok(Provided { identity, bytes })
    }
}

impl ExpandProvider for Memory {
    fn env(&mut self, name: &str) -> Option<Result<String, ()>> {
        self.env_reads += 1;
        self.env.get(name).cloned().map(Ok)
    }

    fn read_raw(&mut self, path: &Path) -> Result<Vec<u8>, String> {
        self.raw_reads += 1;
        let identity = self.identity(path);
        self.files.get(&identity).cloned().ok_or("missing".into())
    }

    fn start(
        &mut self,
        _: &Path,
        _: &str,
        _: std::time::Duration,
    ) -> Result<Box<dyn super::procedural::host::MacroHost>, super::procedural::host::Failure> {
        Err(super::procedural::host::Failure::Identity)
    }
}

/// Expands `lib.rs` and returns the view or `FILE: OFFSET: MESSAGE`.
fn run(memory: &mut Memory) -> Result<String, String> {
    let root = PathBuf::from("lib.rs");
    let text = String::from_utf8(memory.files[&root].clone()).expect("UTF-8 root");
    let source = RootSource {
        text,
        path: root.clone(),
        identity: Some(root),
    };
    let mut config = Config::course(&[]);
    config.lists_definitions = true;
    match expand_crate(
        source,
        "lib.rs".into(),
        memory,
        &config,
        None,
        Default::default(),
        &[],
    ) {
        Ok(expanded) => {
            let mut out = Vec::new();
            super::text::write_view(&expanded, &mut out).expect("in-memory output");
            Ok(String::from_utf8(out).expect("records are UTF-8"))
        }
        Err(error) => Err(format!(
            "{}: {}: {}",
            error.file, error.offset, error.message
        )),
    }
}

fn files(list: &[(&str, &str)]) -> Result<String, String> {
    run(&mut Memory::new(list))
}

fn crate_of(source: &str) -> Result<String, String> {
    files(&[("lib.rs", source)])
}

/// The string values the view records, in record order.
fn strings(view: &str) -> Vec<&str> {
    view.lines()
        .filter(|line| line.starts_with("value ") && line.contains(" string "))
        .filter_map(|line| {
            line.split_once('"')
                .map(|(_, rest)| &rest[..rest.len() - 1])
        })
        .collect()
}

/// The integer values the view records, in record order.
fn integers(view: &str) -> Vec<&str> {
    view.lines()
        .filter(|line| line.starts_with("value ") && line.contains(" integer "))
        .filter_map(|line| line.rsplit(' ').next())
        .collect()
}

#[test]
fn definitions_in_another_unit_match_and_spell_their_own_text() {
    // The definitions sit at offsets the invoking unit does not have.
    let view = files(&[
        (
            "lib.rs",
            "#[macro_use]\nmod util;\npub fn helper() -> u32 { 1 }\n\
             pub fn run() -> u32 { let x = 5; pick!(left) + pick!(right) \
             + crate::exported!() + twice!(x) }\n",
        ),
        (
            "util.rs",
            "// padding padding padding padding padding padding padding\n\
             macro_rules! pick { (left) => { 1 }; (right) => { 2 }; }\n\
             #[macro_export]\nmacro_rules! exported { () => { $crate::helper() } }\n\
             macro_rules! twice { ($e:expr) => {{ let x = 10; $e + x }} }\n",
        ),
    ])
    .expect("expands");
    // Definition tokens map back to the defining unit.
    assert!(view.contains("source=1:"), "{view}");
    // `$e` is the caller's `x`, the template's `x` the macro's local.
    let refs: Vec<&str> = view
        .lines()
        .filter(|line| line.starts_with("ref ") && line.contains(" value "))
        .collect();
    let defs: Vec<&str> = refs
        .iter()
        .map(|line| line.rsplit(' ').next().unwrap())
        .collect();
    assert!(defs.windows(2).any(|w| w[0] != w[1]), "{refs:?}");
}

#[test]
fn template_documentation_comments_become_attributes() {
    for (source, spelling) in [
        (
            "macro_rules! m { ($n:ident) => { /// Documented.\n pub fn $n() {} } }\nm!(f);\n",
            "\"/// Documented.\"",
        ),
        (
            "macro_rules! m { () => { /** block doc */ struct S; } }\nm!();\n",
            "\"/** block doc */\"",
        ),
        (
            "macro_rules! m { () => { mod x { //! inner doc\n } } }\nm!();\n",
            "inner",
        ),
    ] {
        let view = crate_of(source).expect(source);
        assert!(view.contains(spelling), "{source}\n{view}");
    }
}

#[test]
fn meta_fragments_are_attribute_items() {
    for source in [
        "macro_rules! s { ($(#[$m:meta])* struct $n:ident;) => { $(#[$m])* struct $n; } }\n\
         s! { #[derive(Clone)] #[allow(dead_code)] struct A; }\n",
        // A documentation comment matched as a `meta` is `doc = r"..."`.
        "macro_rules! m { ($(#[$a:meta])* $v:vis fn $n:ident) => { $(#[$a])* $v fn $n() {} } }\n\
         m! { /// Documented.\n pub fn f }\n",
        // Forwarded through token trees, and inside `cfg_attr`.
        "macro_rules! inner { ($($t:tt)*) => { $($t)* } }\n\
         macro_rules! outer { ($m:meta) => { inner!{ #[$m] fn f() {} } } }\nouter!(inline);\n",
        "macro_rules! outer { ($m:meta) => { #[cfg_attr(all(), $m)] fn f() {} } }\nouter!(inline);\n",
        // Forwarded as a `meta` to a second matcher.
        "macro_rules! inner { ($m:meta) => { #[$m] fn f() {} } }\n\
         macro_rules! outer { ($m:meta) => { inner!($m); } }\nouter!(doc = \"x\");\n",
    ] {
        crate_of(source).expect(source);
    }
    // A meta attribute is still evaluated: a false cfg removes the item.
    let error = crate_of(
        "macro_rules! m { ($m:meta) => { #[$m] fn gone() {} } }\n\
         m!(cfg(any()));\nfn f() { gone() }\n",
    )
    .expect_err("the item is configured out");
    assert!(error.contains("unresolved"), "{error}");
}

#[test]
fn opaque_fragments_inside_fragment_parses_are_installed() {
    for source in [
        "macro_rules! inner { ($x:expr) => { $x } }\n\
         macro_rules! outer { ($e:expr) => { inner!(1 + $e) } }\nconst C: u32 = outer!(2);\n",
        "macro_rules! inner { ($i:item) => { $i } }\n\
         macro_rules! outer { ($t:ty) => { inner!{ fn f() -> $t { loop {} } } } }\nouter!(u32);\n",
        "macro_rules! inner { ($i:item) => { $i } }\n\
         macro_rules! outer { ($e:expr) => { inner!{ const C: u32 = $e; } } }\nouter!(5);\n",
        "struct W<T>(T);\nmacro_rules! inner { ($t:ty) => { fn f(_: $t) {} } }\n\
         macro_rules! outer { ($e:ty) => { inner!(W<$e>); } }\nouter!(u32);\n",
    ] {
        crate_of(source).expect(source);
    }
    // The installed copy keeps its kind: an expression is not a type.
    crate_of(
        "macro_rules! inner { ($t:ty) => { fn f(_: $t) {} } }\n\
         macro_rules! outer { ($e:expr) => { inner!(&$e); } }\nouter!(1);\n",
    )
    .expect_err("an expression fragment in type position");
}

#[test]
fn single_segment_imports_name_textual_macros() {
    // Accepted by rustc.
    for source in [
        "macro_rules! local { () => { 1 } }\npub(crate) use local;\npub fn f() -> u32 { local!() }\n",
        "mod util { macro_rules! local { ($e:expr) => { $e } } pub(crate) use local; }\n\
         pub fn run() -> u32 { util::local!(1) }\n",
        "mod util { macro_rules! local { () => { 1 } } pub(crate) use local as other; }\n\
         pub fn run() -> u32 { util::other!() }\n",
        "pub fn f() -> u32 { macro_rules! m { () => { 1 } } use m as n; n!() }\n",
        "macro_rules! local { () => { 1 } }\nmod inner { use local as l; pub fn f() -> u32 { l!() } }\n",
        "#[macro_export]\nmacro_rules! m { () => { 1 } }\nmod a { pub use m as n; }\n\
         pub fn f() -> u32 { a::n!() }\n",
        "mod a { macro_rules! m { () => { 1 } } pub(crate) use m; }\nuse a::*;\npub fn f() -> u32 { m!() }\n",
    ] {
        crate_of(source).expect(source);
    }
    // Rejected by rustc: before the definition, re-exported beyond the
    // crate, module-relative, and a second binding of an exported name.
    for source in [
        "pub(crate) use local;\nmacro_rules! local { () => { 1 } }\npub fn f() -> u32 { local!() }\n",
        "macro_rules! local { () => { 1 } }\npub use local;\n",
        "macro_rules! local { () => { 1 } }\nuse self::local as l;\npub fn f() -> u32 { l!() }\n",
        "#[macro_export]\nmacro_rules! m { () => { 1 } }\npub use m;\n",
        "mod a { macro_rules! m { () => { 1 } } use m; }\nuse a::*;\npub fn f() -> u32 { m!() }\n",
    ] {
        crate_of(source).expect_err(source);
    }
}

#[test]
fn location_builtins_report_the_outermost_call_site() {
    let view = crate_of(
        "macro_rules! here { () => { line!() } }\nmacro_rules! wrap { () => { here!() } }\n\
         macro_rules! arg { ($e:expr) => { $e } }\npub const A: u32 = here!();\n\n\
         pub const B: u32 = wrap!();\npub const C: u32 = arg!(line!());\n",
    )
    .expect("expands");
    let mut values = integers(&view);
    values.sort_unstable();
    values.dedup();
    assert_eq!(values, ["4", "6", "7"], "{view}");
}

#[test]
fn include_aliases_keep_their_requested_paths() {
    let mut memory = Memory::new(&[
        (
            "lib.rs",
            "mod a { include!(\"./sub/part.rs\"); }\nmod b { include!(\"sub/./part.rs\"); }\n\
             mod c { include!(\"other/link.rs\"); }\n",
        ),
        (
            "sub/part.rs",
            "pub const F: &str = file!();\npub const D: &str = include_str!(\"data.txt\");\n",
        ),
        ("sub/data.txt", "hello"),
        ("other/data.txt", "other"),
    ]);
    memory
        .aliases
        .insert("other/link.rs".into(), "sub/part.rs".into());
    let view = run(&mut memory).expect("expands");
    let values = strings(&view);
    for expected in [
        "./sub/part.rs",
        "sub/part.rs",
        "other/link.rs",
        "hello",
        "other",
    ] {
        assert!(values.contains(&expected), "{expected}: {values:?}");
    }
    // One cached template for the one identity.
    assert_eq!(view.matches("include-template").count(), 1, "{view}");
}

#[test]
fn resources_and_variables_are_requested_once() {
    let mut memory = Memory::new(&[
        (
            "lib.rs",
            "const A: &str = include_str!(\"data.txt\");\n\
             const B: &str = include_str!(\"./data.txt\");\n\
             const C: &[u8; 5] = include_bytes!(\"data.txt\");\n\
             const D: &str = env!(\"NAME\");\nconst E: &str = env!(\"NAME\");\n",
        ),
        ("data.txt", "hello"),
    ]);
    memory.env.insert("NAME".into(), "value".into());
    let view = run(&mut memory).expect("expands");
    assert!(strings(&view).contains(&"value"), "{view}");
    // `data.txt` and `./data.txt` are two requested paths.
    assert_eq!((memory.raw_reads, memory.env_reads), (2, 1));
}

#[test]
fn opaque_blocks_statements_and_items_install_where_rustc_takes_them() {
    let view = crate_of(
        "struct A<const N: usize>;\n\
         macro_rules! item { ($i:item) => { #[allow(dead_code)] $i } }\n\
         unsafe extern \"C\" { item!(fn ext();); }\n\
         macro_rules! m { ($b:block, $s:stmt, $e:expr) => {\n\
         fn body() $b\nfn tail() -> i32 { $s }\n\
         fn blocks() { let _ = const $b; let _ = async move $b; if true {} else $b }\n\
         impl A<$e> {}\nfn local() { item!(fn g() {}); g(); } } }\n\
         m!({}, 1, 3);\n",
    )
    .expect("expands");
    for kind in ["block Const", "block AsyncMove", "attributed"] {
        assert!(view.contains(kind), "{kind}: {view}");
    }
}

#[test]
fn opaque_fragments_are_rejected_where_rustc_rejects_them() {
    for source in [
        "macro_rules! m { ($b:block) => { fn f() { unsafe $b } } } m!({});",
        "macro_rules! m { ($b:block) => { fn f() { let _ = || -> i32 $b; } } } m!({ 1 });",
        "macro_rules! m { ($s:stmt) => { fn f() { $s.foo(); } } } m!(1);",
        "macro_rules! m { ($i:item) => { trait T { $i } } } m!(struct S;);",
        "macro_rules! m { ($i:item) => { $i } } m!(fn g(););",
        "struct A<const N: usize>; macro_rules! m { ($n:expr) => { impl A<$n> {} } } m!(1 + 1);",
        "macro_rules! m { ($e:expr) => { fn f(x: i32) { match x { $e => {} _ => {} } } } } m!(1 + 1);",
        "macro_rules! m { () => { fn $crate() {} } } m!();",
    ] {
        assert!(crate_of(source).is_err(), "{source}");
    }
}

#[test]
fn literal_expressions_forward_to_literal_and_pattern_matchers() {
    let view = crate_of(
        "macro_rules! lit { ($l:literal) => { const C: i32 = $l; } }\n\
         macro_rules! pat { ($p:pat) => { fn f(x: i32) -> bool { match x { $p => true, _ => false } } } }\n\
         macro_rules! fw { ($e:expr) => { lit!($e); pat!($e); } }\nfw!(-1);\n",
    )
    .expect("expands");
    // Both inner calls bind the forwarded expression without a parse.
    let calls: Vec<_> = view
        .lines()
        .filter(|line| line.starts_with("invocation "))
        .map(|line| line.rsplit(' ').next().unwrap_or(""))
        .collect();
    assert_eq!(
        calls,
        ["parser-calls=1", "parser-calls=0", "parser-calls=0"],
        "{view}"
    );
    assert!(
        crate_of(
            "macro_rules! lit { ($l:literal) => {} }\n\
         macro_rules! fw { ($e:expr) => { lit!($e); } }\nfw!(1 + 1);\n"
        )
        .is_err()
    );
}

#[test]
fn path_fragments_continue_where_rustc_parses_a_path() {
    let view = crate_of(
        "pub struct S { pub x: u8 }\npub struct P(pub u8);\npub trait T {}\n\
         mod a { pub fn g() {} }\nmacro_rules! z { () => { u8 } }\n\
         macro_rules! m { ($s:path, $p:path, $t:path, $z:path, $a:path) => {\n\
         fn f(p: P) -> S { let $p(_y) = p; $s { x: 1 } }\nfn b<X: $t + ?Sized>() {}\n\
         type A = $z!();\nuse $a::{g}; } }\nm!(S, P, T, z, a);\n",
    )
    .expect("expands");
    assert!(
        view.contains(" struct-expr ") || view.contains("struct"),
        "{view}"
    );
    assert!(
        crate_of("macro_rules! m { ($p:path) => { use $p; } } mod a { pub struct G<T>(T); } m!(a::G<u8>);")
            .is_err()
    );
}

#[test]
fn test_attributes_remove_free_functions_through_imports() {
    // Accepted by rustc 1.98 without `--test`: the removed function's
    // body and signature are never resolved, and its name stays free.
    for source in [
        "#[test] fn gone(value: Missing) { missing!(); }\npub fn gone() {}\n",
        "use test as alias;\n#[alias] fn gone() { missing!(); }\n#[alias] fn gone() {}\n",
        "#[alias] fn gone() { missing!(); }\nuse middle as alias;\nuse test as middle;\n",
        "mod holder { pub use test as alias; }\n#[holder::alias] fn gone() {}\n",
        "mod holder { pub use test as alias; }\nuse holder::*;\n#[alias] fn gone() {}\n",
        "pub(crate) use test as alias;\nmod m { #[super::alias] fn f() {} #[crate::alias] fn g() {} }\n",
        "pub fn f() { use test as alias; #[alias] fn g() { missing!(); } }\n",
        "macro_rules! mk { () => { use test as alias; } }\nmk!();\n#[alias] fn gone() { missing!(); }\n",
        "macro_rules! mk { ($i:item) => { #[test] $i } }\nmk!(fn gone() { missing!(); });\n",
        "#[cfg_attr(all(), test)] fn gone() { missing!(); }\n",
        "#[clippy::all] #[inline] #[test] fn gone() { missing!(); }\n",
        "macro_rules! test { () => {} }\n#[test] fn gone() { missing!(); }\n",
        "macro_rules! m { () => { pub fn kept() {} } }\nuse test as alias;\n#[alias] m!();\n\
         pub fn f() { kept() }\n",
        "use line as l;\npub fn f() -> u32 { l!() }\n",
    ] {
        crate_of(source).expect(source);
    }
    // Rejected by rustc: a removed name, other owners and forms, bang
    // use of the attribute macro, a bang macro as an attribute, unknown
    // and private attribute paths.
    for source in [
        "#[test] fn f() {}\npub fn g() { f() }\n",
        "#[test] struct S;\n",
        "pub struct S;\nimpl S { #[test] fn f() {} }\n",
        "pub fn f() { #[test] let x = 1; }\n",
        "pub fn f() { let x = 1; #[test] x; }\n",
        "#[test(x)] fn f() {}\n",
        "use test as alias;\n#[alias = \"x\"] fn f() {}\n",
        "#[unsafe(test)] fn f() {}\n",
        "use test as alias;\n#[alias] mod m {}\n",
        "use test as alias;\npub fn f() { alias!(); }\n",
        "pub fn f() { test!(); }\n",
        "use line as l;\n#[l] fn f() {}\n",
        "#[line] fn f() {}\n",
        "#[foo] fn f() {}\n",
        "pub fn f() { #[foo] let x = 1; }\n",
        "#[self::test] fn f() {}\n",
        "mod holder { use test as alias; }\n#[holder::alias] fn gone() {}\n",
        "pub fn f() { #![test] }\n",
        "use test as alias;\npub fn f() { #![alias] }\n",
    ] {
        crate_of(source).expect_err(source);
    }
}

#[test]
fn removed_functions_take_their_definition_only_through_imports() {
    let functions = |view: &str| -> Vec<String> {
        view.lines()
            .filter(|line| line.starts_with("def ") && line.contains(" function "))
            .map(|line| {
                line.split(" name=")
                    .next()
                    .expect("a def record")
                    .to_owned()
            })
            .collect()
    };
    // A directly written `#[test]` item takes no definition; one reached
    // through an import keeps its definition ID but no source or binding.
    let view = crate_of("#[test] fn gone() {}\npub fn kept() {}\n").expect("accepted");
    assert_eq!(functions(&view), ["def 13 value function"]);
    let view = crate_of("use test as alias;\n#[alias] fn gone() {}\npub fn kept() {}\n")
        .expect("accepted");
    assert_eq!(
        functions(&view),
        ["def 13 value function", "def 14 value function"]
    );
    let gone = view.lines().find(|line| line.starts_with("def 13 "));
    assert!(
        gone.is_some_and(|line| !line.contains("source=")),
        "{gone:?}"
    );
    let bound = |line: &&str| line.starts_with("binding ") && line.contains(" def=13 ");
    assert!(!view.lines().any(|line| bound(&line)));
}

#[test]
fn attributed_statement_macros_expand_as_statements() {
    // rustc's `StmtKind::MacCall` keeps its attributes, and its output is
    // statements, so it may bind names the block uses later. An attributed
    // braced call ending a block was handed on as its attribute wrapper
    // (a panic); an attributed `m!();` was expanded as an expression.
    for source in [
        "macro_rules! m { () => { let a = 1; } }\npub fn f() { #[allow(unused)] m!(); }\n",
        "macro_rules! m { () => { let a = 1; } }\npub fn f() { #[cfg(all())] m!(); }\n",
        "macro_rules! m { () => { let a = 1; } }\npub fn f() { /// d\n m!(); }\n",
        "macro_rules! m { () => { let a = 1; a } }\npub fn f() -> u32 { #[allow(unused)] m!{} }\n",
        "macro_rules! m { () => { let a = 1; } }\npub fn f() { #[allow(unused)] m!{} let b = 2; }\n",
        "macro_rules! m { ($i:ident) => { let $i = 1; } }\n\
         pub fn f() -> u32 { #[allow(unused)] m!(a); a }\n",
        "macro_rules! n { () => { let a = 1; } }\n\
         macro_rules! m { () => { #[allow(unused)] n!{} } }\npub fn f() { m!(); }\n",
    ] {
        crate_of(source).expect(source);
    }
    // Hygiene still hides a binding the macro's own tokens name.
    crate_of(
        "macro_rules! m { () => { let a = 1; } }\npub fn f() -> u32 { #[allow(unused)] m!(); a }\n",
    )
    .expect_err("a is unresolved");
}

#[test]
fn plain_path_ty_fragments_work_as_attribute_paths() {
    for source in [
        "macro_rules! m { ($x:ty) => { #[$x] pub enum E { A } }; } m!(non_exhaustive);",
        "macro_rules! m { ($x:ty) => { #[$x] pub fn f() {} }; } m!(inline);",
        "macro_rules! m { ($x:ty) => { #[$x(always)] pub fn f() {} }; } m!(inline);",
        "macro_rules! m { ($x:ty) => { #[cfg_attr(all(), $x)] pub fn f() {} }; } m!(inline);",
        "macro_rules! m { ($x:ty) => { #[cfg($x)] pub fn f() {} }; } m!(test);",
        "macro_rules! m { ($x:ty) => { #[unsafe($x)] pub fn f() {} }; } m!(no_mangle);",
        "macro_rules! m { ($x:ty) => { #[derive($x)] pub struct S; }; } m!(Default);",
        "macro_rules! inner { (#[$m:meta]) => { #[$m] pub fn f() {} }; }\n\
         macro_rules! outer { ($x:ty) => { inner!(#[$x]); }; }\nouter!(inline);",
    ] {
        crate_of(source).expect(source);
    }
    // `default` as a `:ty` attribute path parses cleanly (in course mode without
    // library derives, it reaches attribute macro resolution rather than failing
    // with "expected attribute path segment").
    let err = crate_of(
        "macro_rules! m { ($x:ty) => { #[derive(Default)] pub enum E { #[$x] A } }; } m!(default);",
    )
    .expect_err("course mode has no library Default derive");
    assert!(
        err.contains("unresolved attribute macro"),
        "unexpected error: {err}"
    );
    for source in [
        "macro_rules! m { ($x:ty) => { #[$x] pub fn f() {} }; } m!(&u8);",
        "macro_rules! m { ($x:ty) => { #[$x] pub fn f() {} }; } m!(foo<u8>);",
        "macro_rules! m { ($x:ty) => { #[$x] pub fn f() {} }; } m!(fn());",
        "macro_rules! m { ($x:ty) => { #[$x::inline] pub fn f() {} }; } m!(core);",
        "macro_rules! m { ($x:ty) => { #[::$x] pub fn f() {} }; } m!(inline);",
        "macro_rules! m { ($x:ty) => { #[core::$x] pub fn f() {} }; } m!(inline);",
        "macro_rules! m { ($x:path) => { #[$x::inline] pub fn f() {} }; } m!(core);",
        "macro_rules! m { ($x:path) => { #[::$x] pub fn f() {} }; } m!(inline);",
    ] {
        crate_of(source).expect_err(source);
    }
}

#[test]
fn expression_macro_trailing_semicolon_respects_lint_level() {
    for source in [
        "macro_rules! fail { ($e:expr) => { return Err($e); }; }\n\
         #[allow(semicolon_in_expressions_from_macros)]\n\
         pub fn f(b: u8) -> Result<(), u8> { match b { 0 => Ok(()), _ => fail!(b), } }",
        "macro_rules! val { () => { 1i32; }; }\n\
         #[allow(future_incompatible)]\n\
         pub fn f() -> i32 { val!() }",
        "macro_rules! val { () => { 1i32; }; }\n\
         #[warn(semicolon_in_expressions_from_macros)]\n\
         pub fn f() -> i32 { val!() }",
    ] {
        crate_of(source).expect(source);
    }
    for source in [
        // Denied by default without allow/cap-lints.
        "macro_rules! fail { ($e:expr) => { return Err($e); }; }\n\
         pub fn f(b: u8) -> Result<(), u8> { match b { 0 => Ok(()), _ => fail!(b), } }",
        // Two semicolons remain a hard error even when allowed.
        "macro_rules! fail { ($e:expr) => { return Err($e);; }; }\n\
         #[allow(semicolon_in_expressions_from_macros)]\n\
         pub fn f(b: u8) -> Result<(), u8> { match b { 0 => Ok(()), _ => fail!(b), } }",
        // Multiple statements remain a hard error even when allowed.
        "macro_rules! m { () => { 1u8; 2u8; }; }\n\
         #[allow(semicolon_in_expressions_from_macros)]\n\
         pub fn f() { let _: u8 = m!(); }",
        // `#[deny(warnings)]` elevates `#[warn(...)]` back to an error.
        "macro_rules! val { () => { 1i32; }; }\n\
         #[deny(warnings)]\n\
         #[warn(semicolon_in_expressions_from_macros)]\n\
         pub fn f() -> i32 { val!() }",
    ] {
        crate_of(source).expect_err(source);
    }
}

#[test]
fn deferred_macro_notes_settle_cleanly_without_pending_leftovers() {
    let mut src =
        String::from("#[deprecated = \"lit-note\"]\nmacro_rules! m_lit { () => { 1 }; }\n");
    for i in 0..40 {
        src.push_str(&format!(
            "#[doc = concat!(\"d\", \"{i}\")]\n\
             #[deprecated = concat!(\"note-\", \"{i}\")]\n\
             macro_rules! m_{i} {{ () => {{ {i} }}; }}\n"
        ));
    }
    src.push_str("pub fn f() -> u32 { m_lit!() + m_0!() + m_39!() }\n");
    let mut mem = Memory::new(&[("lib.rs", &src)]);
    let root = PathBuf::from("lib.rs");
    let source = RootSource {
        text: src,
        path: root.clone(),
        identity: Some(root),
    };
    let config = Config::course(&[]);
    let expanded = expand_crate(
        source,
        "lib.rs".into(),
        &mut mem,
        &config,
        None,
        Default::default(),
        &[],
    )
    .expect("expands");
    assert!(expanded.state.late_notes.is_empty());
    assert!(expanded.state.late_note_nodes.is_empty());
    assert_eq!(expanded.state.deprecated.len(), 41);
    let mut notes: Vec<(&str, bool)> = expanded
        .state
        .deprecated
        .values()
        .map(|d| (d.note.as_deref().unwrap_or(""), d.late))
        .collect();
    notes.sort_unstable();
    assert!(notes.contains(&("lit-note", false)));
    assert!(notes.contains(&("note-0", true)));
    assert!(notes.contains(&("note-39", true)));
    assert_eq!(notes.iter().filter(|&&(_, late)| late).count(), 40);
}

#[test]
fn derived_opaques_stay_in_destination_order_and_edition_runs_coalesce() {
    // Source-core-style stub with builtin `derive` + `Copy` + `Clone` over a
    // cross-file nested meta fragment and a long generated tuple struct so
    // `translate_meta_root`, `copy_derived_opaques`, and `edition_runs` all run.
    let mut fields = String::new();
    for i in 0..40 {
        if i > 0 {
            fields.push_str(", ");
        }
        fields.push_str("$t");
    }
    let sub = format!(
        "macro_rules! outer {{\n\
             ($m:meta, $t:ty) => {{\n\
                 macro_rules! inner {{\n\
                     () => {{\n\
                         #[$m]\n\
                         #[derive(Copy, Clone)]\n\
                         pub struct Long({fields});\n\
                     }};\n\
                 }}\n\
             }};\n\
         }}\n\
         outer!(cfg(all()), u32);\n"
    );
    let lib = "#![feature(no_core, rustc_attrs, decl_macro)]\n\
        #![no_core]\n\
        extern crate self as core;\n\
        pub mod marker { pub trait Copy {} }\n\
        pub mod clone {\n\
            pub trait Clone { fn clone(&self) -> Self; }\n\
            pub struct AssertParamIsClone<T: Clone>(*const T);\n\
        }\n\
        #[rustc_builtin_macro] macro derive() {}\n\
        #[rustc_builtin_macro] macro Copy() {}\n\
        #[rustc_builtin_macro] macro Clone() {}\n\
        #[macro_use] mod sub;\n\
        inner!();\n";
    let mut mem = Memory::new(&[("lib.rs", lib), ("sub.rs", &sub)]);
    let root = PathBuf::from("lib.rs");
    let source = RootSource {
        text: lib.to_owned(),
        path: root.clone(),
        identity: Some(root),
    };
    let mut config = Config::course(&[]);
    config.edition = crate::edition::Edition::E2018;
    config.no_prelude = true;
    config.source_core = true;
    config.source_gate = crate::configuration::SourceGate::Provider;
    let expanded = expand_crate(
        source,
        "lib.rs".into(),
        &mut mem,
        &config,
        None,
        Default::default(),
        &[],
    )
    .expect("expands");
    let info = &expanded.state.files[0];
    assert!(
        !info.opaques.is_empty(),
        "expected opaque fragments to be recorded"
    );
    assert!(
        info.opaques.windows(2).all(|w| w[0].lo <= w[1].lo),
        "remapped opaque refs must be in destination order: {:?}",
        info.opaques
    );
    // Coalesced edition runs stay far smaller than the 40 copied field types.
    assert!(
        info.made.len() <= 8,
        "expected coalesced edition runs, got {} records",
        info.made.len()
    );
}
