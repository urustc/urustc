//! Lane S's later rounds through the whole front end (request S-5,
//! "Builder on Per-region cost"): decl-specifier rounds after a named
//! type's Tentative (C++ parse_named_type_specifier) and after an
//! `alignas(type-id)` operand's, at block scope, inside
//! read_statement's Tentative. The matched C++ parses both files. A
//! form of the innermost mark under which a later round gets no chain
//! stops lane S's `.must()` here, in the default and the trial-flip
//! build. Not a Miri test (it reads a file).
use crate::compat::byte_string::ByteString;
use crate::number_literal_h::NumberDialect;
use crate::parser_bindings::parse_unit;
use crate::preprocessor_h::PreprocessorOptions;
use crate::source_language_h::SourceLanguage;
use crate::syntax_unit_h::{SyntaxUnit, SyntaxUnitFailure};
use std::os::unix::ffi::OsStrExt;

/// Whether the front end parses `source` as `name` without an error.
fn parses(name: &str, language: SourceLanguage, source: &[u8]) -> bool {
    let directory =
        std::env::temp_dir().join(format!("cppgm-s5-rounds-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join(name);
    std::fs::write(&file, source).unwrap();
    let mut options = PreprocessorOptions::new();
    options.language = language;
    options.literals = NumberDialect::Gnu;
    let path = ByteString::from_bytes(file.as_os_str().as_bytes()).unwrap();
    let parsed = SyntaxUnit::with_unit::<_, SyntaxUnitFailure>(&options, &path, |u| {
        let parsed = parse_unit(u)?;
        Ok(parsed && u.error().as_bytes().is_empty())
    });
    std::fs::remove_file(&file).unwrap();
    std::fs::remove_dir(&directory).unwrap();
    parsed.is_ok_and(|parsed| parsed)
}

#[test]
fn later_decl_specifier_rounds_cxx() {
    assert!(parses(
        "rounds.cpp",
        SourceLanguage::Cxx,
        b"typedef int T;\n\
          void f()\n\
          {\n\
          \tconst __attribute__((aligned(8))) T __attribute__((aligned(16))) v = 0;\n\
          \tconst alignas(T) int __attribute__((aligned(8))) w = 0;\n\
          \tconst alignas(T) T alignas(16) x = 0;\n\
          }\n",
    ));
}

#[test]
fn later_decl_specifier_rounds_c() {
    assert!(parses(
        "rounds.c",
        SourceLanguage::C,
        b"typedef int T;\n\
          void f(void)\n\
          {\n\
          \tconst __attribute__((aligned(8))) T __attribute__((aligned(16))) v = 0;\n\
          \tconst _Alignas(T) int __attribute__((aligned(8))) w = 0;\n\
          \tconst _Alignas(T) T _Alignas(16) x = 0;\n\
          }\n",
    ));
}
