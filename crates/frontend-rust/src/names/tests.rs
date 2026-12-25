//! Name resolution through an in-memory source provider: module path
//! ownership, and the scope, pattern, generic and import rules that the
//! course fixtures leave uncovered. Each rule was checked against rustc
//! 1.98 (`-Zunpretty=hir`, which resolves names without type checking);
//! see

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{Provided, RootSource, SourceProvider, resolve_crate, write_records};
use crate::configuration::Config;

/// Files by requested path. `aliases` maps a requested path to another
/// file's canonical identity, like a symlink.
#[derive(Default)]
struct Memory {
    files: HashMap<PathBuf, String>,
    aliases: HashMap<PathBuf, PathBuf>,
    loads: usize,
}

impl Memory {
    fn new(files: &[(&str, &str)]) -> Memory {
        Memory {
            files: files
                .iter()
                .map(|&(path, text)| (PathBuf::from(path), text.to_owned()))
                .collect(),
            ..Memory::default()
        }
    }

    fn identity(&self, requested: &Path) -> PathBuf {
        self.aliases
            .get(requested)
            .cloned()
            .unwrap_or_else(|| requested.to_path_buf())
    }
}

impl SourceProvider for Memory {
    fn exists(&mut self, requested: &Path) -> bool {
        self.files.contains_key(&self.identity(requested))
    }

    fn load(&mut self, requested: &Path) -> Result<Provided, String> {
        self.loads += 1;
        let identity = self.identity(requested);
        let text = self.files.get(&identity).ok_or("missing")?;
        Ok(Provided {
            identity,
            bytes: text.clone().into_bytes(),
        })
    }
}

/// Resolves `lib.rs` and returns the records or `FILE: OFFSET: MESSAGE`.
fn run(memory: &mut Memory) -> Result<String, String> {
    let root = PathBuf::from("lib.rs");
    let text = memory.files[&root].clone();
    let source = RootSource {
        text,
        path: root.clone(),
        identity: Some(root),
    };
    match resolve_crate(source, memory, &Config::course(&[])) {
        Ok(krate) => {
            let mut out = Vec::new();
            write_records(&krate, &mut out).expect("in-memory output");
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

fn accepts(src: &str) -> String {
    files(&[("lib.rs", src)]).unwrap_or_else(|error| panic!("{src:?} rejected: {error}"))
}

fn rejects(src: &str) -> String {
    match files(&[("lib.rs", src)]) {
        Ok(_) => panic!("{src:?} accepted"),
        Err(error) => error,
    }
}

/// The names the records intern, in ID order.
fn names(records: &str) -> Vec<&str> {
    records
        .lines()
        .filter_map(|line| line.strip_prefix("name "))
        .map(|rest| rest.split_once(' ').expect("an ID").1.trim_matches('"'))
        .collect()
}

#[test]
fn inline_path_modules_own_their_directory() {
    // In a non-`mod.rs` file, `#[path]` drops the relative offset `a/`.
    let out = files(&[
        ("lib.rs", "mod a;"),
        ("a.rs", "#[path = \"p\"] mod x { pub mod y; }"),
        ("p/y.rs", "pub fn from_p_y() {}"),
        ("p/a/y.rs", "pub fn from_p_a_y() {}"),
    ])
    .unwrap();
    assert!(names(&out).contains(&"from_p_y"), "{out}");
    // In a block, `#[path]` gives the module directory ownership.
    let out = files(&[
        ("lib.rs", "fn f() { #[path = \"q\"] mod x { pub mod y; } }"),
        ("q/y.rs", "pub fn g() {}"),
    ])
    .unwrap();
    assert!(names(&out).contains(&"g"), "{out}");
    // Without `#[path]`, an inline module in a block stays unowned.
    let error = files(&[("lib.rs", "fn f() { mod x { mod y; } }")]).unwrap_err();
    assert!(error.ends_with("file module in a block requires #[path]"));
    // A malformed `#[path]` is an error on inline modules too.
    assert_eq!(
        rejects("fn f() { #[path = 1] mod x {} }"),
        "0: 9: path attribute requires a string literal"
    );
}

#[test]
fn aliased_files_parse_once_and_follow_the_requested_directory() {
    let mut memory = Memory::new(&[
        (
            "lib.rs",
            "#[path = \"real/m.rs\"] mod a; #[path = \"link/m.rs\"] mod b;",
        ),
        ("real/m.rs", "pub mod c;"),
        ("real/c.rs", "pub fn real_c() {}"),
        ("link/c.rs", "pub fn link_c() {}"),
    ]);
    memory
        .aliases
        .insert(PathBuf::from("link/m.rs"), PathBuf::from("real/m.rs"));
    let out = run(&mut memory).unwrap();
    // `m.rs` is one file with two module instances; `b::c` is found
    // next to the requested `link/m.rs`, not the physical target.
    assert!(
        out.ends_with("eof files=4 modules=5 definitions=25 references=0\n"),
        "{out}"
    );
    let names = names(&out);
    assert!(names.contains(&"real_c") && names.contains(&"link_c"));
}

#[test]
fn extern_crate_self_needs_a_usable_name() {
    assert_eq!(
        rejects("extern crate self;"),
        "0: 0: `extern crate self;` requires renaming"
    );
    let out = accepts("extern crate self as _; extern crate core as _;");
    assert!(
        out.contains("def 19 type extern-crate name=21 scope=0"),
        "{out}"
    );
    assert!(!out.contains("binding scope=0 type name=21"), "{out}");
}

#[test]
fn hidden_outer_names_do_not_fall_through() {
    // The innermost binding is an outer item's generic or local: rustc
    // reports E0401/E0434 even when an outer item or prelude name exists.
    for src in [
        "struct T; fn outer<T>() { fn inner(_: T) {} }",
        "struct T; fn outer<T>() { struct S(T); }",
        "fn outer<Copy>() { fn inner<X: Copy>() {} }",
        "fn x() {} fn outer() { let x = 2; fn inner() { x(); } }",
    ] {
        let error = rejects(src);
        assert!(error.contains("unresolved"), "{src:?}: {error}");
    }
    // A pattern does not see a hidden constant: it binds a fresh name.
    accepts("const N: u8 = 1; fn f<const N: u8>() { fn g(x: u8) { match x { N => {} } } }");
}

#[test]
fn anonymous_constants_hide_locals_and_labels() {
    for src in [
        "fn f() { let n = 3; let _a = [0; n]; }",
        "fn f() { let n = 3; let _a: [u8; n]; }",
        "fn f(n: usize) -> [u8; n] { loop {} }",
        "fn g<const N: usize>() {} fn f() { let n = 3; g::<n>(); }",
        "fn f() { let n = 3; let _ = const { n }; }",
    ] {
        assert!(
            rejects(src).ends_with("unsupported value declaration"),
            "{src:?}"
        );
    }
    for src in [
        "fn f() { 'a: loop { let _ = [0; { break 'a; 1 }]; } }",
        "fn f() { 'a: loop { let _ = async { break 'a; }; } }",
    ] {
        assert!(rejects(src).ends_with("unresolved label"), "{src:?}");
    }
    accepts("fn f<const N: usize>() { let _ = [0; { let m = N; m }]; let _: [u8; N]; }");
    accepts("fn f(a: [u8; { let a = 1; a }]) { let _ = a; }");
}

#[test]
fn const_parameters_in_patterns_are_rejected() {
    // A const parameter is a path pattern, unusable before
    // instantiation (rustc's E0158 and E0530).
    for (src, message) in [
        (
            "fn f<const N: usize>(x: usize) { match x { N => {} } }",
            "used in patterns",
        ),
        (
            "fn f<const N: usize>() { let N = 3; let _ = [1u8; N]; }",
            "used in patterns",
        ),
        ("fn f<const N: usize>(N: usize) {}", "used in patterns"),
        (
            "fn f<const N: usize>(x: usize) { match x { mut N => {} } }",
            "cannot shadow",
        ),
    ] {
        assert!(rejects(src).contains(message), "{src:?}");
    }
    // An inner function's parameter does not see the outer one.
    accepts("fn f<const N: usize>() { fn g(N: usize) -> usize { N } }");
}

#[test]
fn generic_parameters_cannot_be_reused() {
    for src in [
        "fn f<T, const T: usize>() {}",
        "struct S<T>(T); impl<T> S<T> { fn f<T>() {} }",
        "trait Tr<T> { fn f<T>(); }",
    ] {
        assert!(
            rejects(src).ends_with("generic parameter `T` is already in scope"),
            "{src:?}"
        );
    }
    for src in [
        "struct S<'a>(&'a u8); impl<'a> S<'a> { fn f<'a>() {} }",
        "fn f<'a>() where for<'a> &'a u8: Copy {}",
        "fn f<'a>() { let _x: for<'a> fn(&'a u8); }",
        "fn f(_: for<'a> fn(for<'a> fn(&'a u8))) {}",
    ] {
        assert!(rejects(src).contains("shadows a lifetime"), "{src:?}");
    }
    // Nested items start afresh.
    accepts("fn f<'a, T>() { fn g<'a, T>() {} }");
    accepts("struct S<'a>(&'a u8); impl<'a> S<'a> { fn f() { fn g<'a>() {} } }");
}

#[test]
fn primitive_headed_paths_fall_back_after_any_failure() {
    for src in [
        "mod u8 { pub mod a {} } fn f() { u8::a::b(); }",
        "mod u8 { pub fn g() {} } fn f() { u8::g::h(); }",
        "mod u8 { pub mod a {} } fn f() -> u8::a::T { loop {} }",
        "mod u8 { pub mod m {} } fn f() { let _ = u8::m::X; }",
    ] {
        let out = accepts(src);
        assert!(out.contains(" associated=9\n"), "{src:?}: {out}");
    }
    // Privacy and explicit module qualification keep their errors.
    rejects("mod u8 { fn g() {} } fn f() { u8::g(); }");
    rejects("mod u8 { pub mod a {} } fn f() { crate::u8::a::b(); }");
}

#[test]
fn enum_and_trait_bases_keep_missing_members_associated() {
    // rustc resolves a path into an enum or trait partially: a missing
    // member is an associated item of the base, even for `u8`-named ones.
    for src in [
        "enum E { A } impl E { fn new() -> E { E::A } } fn f() { let _ = E::new(); }",
        "enum E { A } impl E { const C: u8 = 0; } fn f() -> u8 { E::C }",
        "enum u8 { A } fn f() { u8::B; }",
        "trait u8 {} fn f() { u8::B; }",
        "trait Tr { fn a(); } fn f() { Tr::zz(); }",
    ] {
        let out = accepts(src);
        assert!(out.contains(" value associated=19\n"), "{src:?}: {out}");
    }
    // Members still resolve to their definitions.
    let out = accepts("enum E { A } trait Tr { fn a(); } fn f() { E::A; Tr::a(); }");
    assert!(
        out.contains(" value def=21\n") && out.contains(" value def=24\n"),
        "{out}"
    );
}

#[test]
fn function_pointer_parameters_are_types() {
    let out = accepts("struct S; type F = fn(S, a: u8, a: u8) -> S;");
    let refs: Vec<&str> = out.lines().filter(|l| l.starts_with("ref ")).collect();
    assert!(
        refs.len() == 4 && refs.iter().all(|l| l.contains(" type def=")),
        "{out}"
    );
    assert!(out.contains("ref 0:1 scope=2 type def=19\n"), "{out}");
}

#[test]
fn bodyless_parameters_are_plain_names() {
    // rustc resolves only the types of a bodyless function's parameters.
    for src in [
        "trait T { fn f(a: u8, a: u8); }",
        "unsafe extern \"C\" { fn g(x: u8, x: u8); }",
        "struct S(u8); const C: u8 = 0; trait T { fn f(S: u8, C: u8); }",
    ] {
        let out = accepts(src);
        assert!(!out.contains(" value def="), "{src:?}: {out}");
    }
    assert!(
        rejects("trait T { fn f(a: u8, a: u8) {} }")
            .ends_with("duplicate binding in pattern or parameters")
    );
}

#[test]
fn self_values_need_an_impl() {
    // A trait's `Self` value resolves; trait selection's typer rejects it
    // (it has no concrete constructor).
    accepts("trait Tr { fn f() { let _ = Self(1); } }");
    assert!(rejects("fn f() { let _ = Self; }").ends_with("unresolved value name"));
    accepts("struct S(u8); impl S { fn f() -> Self { Self(1) } }");
    // A nested item reaches only a non-generic impl's `Self` (E0401).
    accepts("struct S(u8); impl S { fn f() { fn g() -> S { Self(1) } } }");
    for src in [
        "struct S<T>(T); impl<T> S<T> { fn f() { fn g() { let _ = Self; } } }",
        "trait Tr { fn f() { fn g() { let _ = Self; } } }",
    ] {
        assert!(
            rejects(src)
                .ends_with("Self constructor cannot capture outer implementation parameters"),
            "{src:?}"
        );
    }
    // An ADT's parameter defaults cannot name `Self`; a trait's can.
    assert!(
        rejects("struct S<T = Self>(T);").ends_with("generic parameter defaults cannot use `Self`")
    );
    accepts("trait Add<Rhs = Self> { fn add(r: Rhs); }");
}

#[test]
fn trait_items_cannot_be_imported() {
    assert!(
        rejects("trait Tr { fn f(); } use Tr::f;")
            .ends_with("`use` of trait associated items is unstable")
    );
    rejects("trait Tr { fn f(); } use Tr::*;");
    accepts("mod m { pub trait Tr { fn f(); } } use m::Tr::{self}; fn g<T: Tr>() { T::f(); }");
}

#[test]
fn super_only_continues_a_leading_run() {
    rejects("mod m { pub fn g() {} } fn f() { m::super::f(); }");
    rejects("mod m { pub fn g() {} } use m::super::f; fn f() {}");
    rejects("pub mod a { pub(in crate::a::super) fn f() {} }");
    accepts("mod m { pub mod n { pub fn g() { self::super::super::f(); } } } fn f() {}");
    accepts("mod m { pub mod n { use self::super::g; } pub fn g() {} }");
}

#[test]
fn self_imports_name_module_like_items() {
    let out = accepts("mod m { pub enum E { A } } use m::E::{self, A}; fn f() -> E { A }");
    assert!(
        out.contains("binding scope=0 type name=2 def=20 Import(0)"),
        "{out}"
    );
    accepts("mod m { pub trait T {} } use m::T::{self};");
    rejects("mod m { pub struct S; } use m::S::{self};");
    // `crate`, `self` and `super` import their module under a name; the
    // crate root gets a module definition only then.
    let out = accepts("use crate as c; fn f() { c::f(); }");
    assert!(out.contains("def 20 type module name=0 scope=0 access=public members=0\n"));
    accepts("use crate::{self as c}; mod m { use super as s; use self as t; }");
    for src in [
        "use crate;",
        "use self;",
        "mod m { use super; }",
        "use crate::self;",
    ] {
        assert!(
            rejects(src).ends_with("imports need to be explicitly named"),
            "{src:?}"
        );
    }
}

#[test]
fn empty_groups_check_their_prefix() {
    let out = accepts("mod m { pub enum E { A } } use m::E::{}; use {};");
    assert!(!out.contains("Import("), "{out}");
    rejects("mod m { pub struct S; } use m::S::{};");
    rejects("mod m { pub fn g() {} } use m::g::{};");
    rejects("mod m { mod n {} } use m::n::{};");
    rejects("use nonexistent::{};");
}

#[test]
fn long_else_if_chains_use_no_proportional_stack() {
    let mut src = String::from("fn f(x: u8) { if x == 0 {}");
    for i in 1..20_000 {
        src.push_str(&format!(" else if let {} = x {{}}", i % 200));
    }
    src.push_str(" else {} }");
    let out = std::thread::Builder::new()
        .stack_size(256 << 10)
        .spawn(move || files(&[("lib.rs", &src)]))
        .expect("a thread")
        .join()
        .expect("no stack overflow")
        .expect("accepted");
    assert!(
        out.ends_with("references=20001\n"),
        "{}",
        &out[out.len() - 80..]
    );
}

#[test]
fn braced_tail_macros_may_define_items() {
    // `m!{}` ending a block is a statement macro (rustc's
    // `parse_stmt_mac`), so a missing name there waits for it; `m!()` and
    // `m!{}.g()` there are expressions and define nothing.
    for src in ["fn f() { let _ = X; m!{} }", "fn f() { let _ = X; m!(); }"] {
        let out = accepts(src);
        assert!(
            out.contains(" value pending-expansion=2\n"),
            "{src:?}: {out}"
        );
    }
    for src in [
        "fn f() { let _ = X; m!() }",
        "fn f() { let _ = X; m!{}.g() }",
    ] {
        assert!(rejects(src).ends_with("unresolved value name"), "{src:?}");
    }
}

#[test]
fn block_globs_may_import_their_enclosing_module() {
    accepts("mod m { pub struct S; pub fn f() { use super::m::*; let _: S; } }");
    accepts("mod m { pub struct S; pub fn f() { use self::*; let _: S; } }");
    accepts("pub struct S; pub fn f() { use crate::*; let _: S; }");
    accepts(
        "mod m { pub enum E { A } pub fn f(x: E) { match x { E::A => { use super::m::*; let _ = E::A; } } } }",
    );
    accepts("mod m { struct S; pub fn f() { use super::m::*; let _: S; } }");
    accepts("mod m { pub struct S; pub fn f() { struct S; use super::m::*; let _: S; } }");
    // Module-level self globs remain unresolved.
    for src in [
        "use self::*;",
        "use crate::*;",
        "mod m { use self::*; }",
        "mod m { use super::m::*; }",
        "fn f() { mod inner { use self::*; } }",
    ] {
        assert!(rejects(src).ends_with("unresolved import"), "{src:?}");
    }
}
