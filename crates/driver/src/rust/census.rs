//! The option census (PA46): every name rustc 1.98's stable command line
//! knows, with what this compiler does for it. A name with an entry in
//! `pa46/tests/README.md` that is not implemented yet is rejected by
//! name; a name rustc does not know is rustc's own error.

/// What becomes of a known name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Implemented, or accepted because it has no observable effect here.
    Accepted,
    /// Known to rustc, not supported by this compiler.
    Rejected,
    /// Unstable in rustc: an error on the stable channel.
    Unstable,
    /// Removed from rustc.
    Removed,
}

use Class::{Accepted, Rejected, Removed, Unstable};

/// `-C` settings.
pub const CODEGEN: &[(&str, Class)] = &[
    ("ar", Removed),
    ("code-model", Rejected),
    ("codegen-units", Accepted),
    ("collapse-macro-debuginfo", Rejected),
    ("control-flow-guard", Rejected),
    ("debug-assertions", Accepted),
    ("debuginfo", Accepted),
    ("default-linker-libraries", Rejected),
    ("dlltool", Rejected),
    ("dwarf-version", Rejected),
    ("embed-bitcode", Accepted),
    ("extra-filename", Accepted),
    ("force-frame-pointers", Rejected),
    ("force-unwind-tables", Rejected),
    ("help", Rejected),
    ("incremental", Accepted),
    ("inline-threshold", Removed),
    ("instrument-coverage", Rejected),
    ("jump-tables", Rejected),
    ("link-arg", Accepted),
    ("link-args", Accepted),
    ("link-dead-code", Rejected),
    ("link-self-contained", Rejected),
    ("linker", Accepted),
    ("linker-features", Rejected),
    ("linker-flavor", Rejected),
    ("linker-plugin-lto", Accepted),
    ("llvm-args", Rejected),
    ("lto", Accepted),
    ("metadata", Accepted),
    ("no-prepopulate-passes", Rejected),
    ("no-redzone", Rejected),
    ("no-stack-check", Removed),
    ("no-vectorize-loops", Rejected),
    ("no-vectorize-slp", Rejected),
    ("opt-level", Accepted),
    ("overflow-checks", Accepted),
    ("panic", Accepted),
    ("passes", Rejected),
    ("prefer-dynamic", Accepted),
    ("profile-generate", Rejected),
    ("profile-use", Rejected),
    ("relocation-model", Rejected),
    ("relro-level", Rejected),
    ("remark", Rejected),
    ("rpath", Accepted),
    ("save-temps", Rejected),
    ("soft-float", Removed),
    ("split-debuginfo", Accepted),
    ("strip", Accepted),
    ("symbol-mangling-version", Rejected),
    ("target-cpu", Rejected),
    ("target-feature", Rejected),
    ("unsafe-allow-abi-mismatch", Rejected),
];

/// `--print` kinds.
pub const PRINT: &[(&str, Class)] = &[
    ("all-target-specs-json", Unstable),
    ("backend-has-mnemonic", Unstable),
    ("backend-has-zstd", Unstable),
    ("calling-conventions", Rejected),
    ("cfg", Accepted),
    ("check-cfg", Unstable),
    ("code-models", Rejected),
    ("crate-name", Accepted),
    ("crate-root-lint-levels", Unstable),
    ("deployment-target", Rejected),
    ("file-names", Accepted),
    ("host-tuple", Accepted),
    ("link-args", Rejected),
    ("native-static-libs", Rejected),
    ("relocation-models", Rejected),
    ("split-debuginfo", Accepted),
    ("stack-protector-strategies", Rejected),
    ("supported-crate-types", Unstable),
    ("sysroot", Accepted),
    ("target-cpus", Rejected),
    ("target-features", Rejected),
    ("target-libdir", Accepted),
    ("target-list", Rejected),
    ("target-spec-json", Unstable),
    ("target-spec-json-schema", Unstable),
    ("tls-models", Rejected),
];

/// `--emit` kinds.
pub const EMIT: &[(&str, Class)] = &[
    ("asm", Rejected),
    ("dep-info", Accepted),
    ("link", Accepted),
    ("llvm-bc", Rejected),
    ("llvm-ir", Accepted),
    ("metadata", Accepted),
    ("mir", Rejected),
    ("obj", Rejected),
    ("thin-link-bitcode", Rejected),
];

/// `--json` settings.
pub const JSON: &[(&str, Class)] = &[
    ("artifacts", Accepted),
    ("diagnostic-rendered-ansi", Accepted),
    ("diagnostic-short", Accepted),
    ("future-incompat", Accepted),
    ("timings", Rejected),
    ("unused-externs", Rejected),
    ("unused-externs-silent", Rejected),
];

/// The class of `name` in `table`.
pub fn class(table: &[(&str, Class)], name: &str) -> Option<Class> {
    (table.iter())
        .find(|(known, _)| *known == name)
        .map(|&(_, class)| class)
}

/// The names of `table` rustc accepts on its stable channel, quoted, for
/// an error about a name it does not know.
pub fn known(table: &[(&str, Class)]) -> String {
    let names: Vec<String> = (table.iter())
        .filter(|(_, class)| matches!(class, Accepted | Rejected))
        .map(|(name, _)| format!("`{name}`"))
        .collect();
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use super::{CODEGEN, Class, EMIT, JSON, PRINT, class};

    #[test]
    fn the_tables_are_sorted_sets() {
        for table in [CODEGEN, PRINT, EMIT, JSON] {
            assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0));
        }
        assert_eq!(class(CODEGEN, "opt-level"), Some(Class::Accepted));
        assert_eq!(class(CODEGEN, "opt"), None);
    }
}
