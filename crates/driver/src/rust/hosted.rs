//! The hosted libraries: the crates that Cargo plans for `std` and `test`
//! from the pinned Rust sources, for Linux, with the features and the
//! build scripts' output of that plan. The compiler adds two of its own.

use std::path::{Path, PathBuf};

use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::edition::Edition;
use urc_frontend_rust::expand::procedural::{WIRE, root::SERVER};

use super::files::Root;

/// The crate of the default allocator.
pub const ALLOCATOR: &str = "urustc_allocator";

/// The disambiguator of `core`.
pub const CORE: &str = "core_1_98_88d9";

/// The folder of the Rust sources in the paths that a compiled library
/// keeps, as rustc's own release has it. The libraries are the same
/// wherever the sources they were compiled from are.
pub const RELEASED: &str = "/rustc/88d9e12ae178fab0fb5cc050a94da85685d449ea";

/// The file that `path`, a library's, names in the Rust sources `folder`.
pub fn released(folder: &Path, path: &Path) -> Option<PathBuf> {
    Some(folder.join(path.strip_prefix(RELEASED).ok()?))
}

/// Where a library's source is.
#[derive(Clone, Copy, Debug)]
enum Source {
    /// Its root, in the `library` folder of the Rust sources.
    Library(&'static str),
    /// A crate that the compiler has itself.
    Own(fn() -> String),
}

/// One library, compiled after those before it, which it can name.
#[derive(Debug)]
pub struct Library {
    pub name: &'static str,
    pub edition: Edition,
    source: Source,
    features: &'static [&'static str],
    /// Options other than features.
    options: &'static [&'static str],
    /// The variable that its build script sets to the architecture.
    arch: Option<&'static str>,
    /// Whether only the unwinding set has it.
    unwinding: bool,
}

const fn library(name: &'static str, edition: Edition, root: &'static str) -> Library {
    Library {
        name,
        edition,
        source: Source::Library(root),
        features: &[],
        options: &[],
        arch: None,
        unwinding: false,
    }
}

const fn own(name: &'static str, source: fn() -> String) -> Library {
    Library {
        source: Source::Own(source),
        ..library(name, Edition::E2024, "")
    }
}

/// Every library, `core` first.
static LIBRARIES: [Library; 21] = {
    use Edition::{E2015, E2018, E2021, E2024};
    [
        library("core", E2024, "core/src/lib.rs"),
        own("compiler_builtins", || {
            urc_runtime::RUST_COMPILER_BUILTINS.to_owned()
        }),
        library("alloc", E2024, "alloc/src/lib.rs"),
        library(
            "rustc_std_workspace_core",
            E2024,
            "rustc-std-workspace-core/lib.rs",
        ),
        Library {
            features: &["core", "rustc-dep-of-std"],
            ..library("cfg_if", E2018, "vendor/cfg-if-1.0.4/src/lib.rs")
        },
        library(
            "rustc_std_workspace_alloc",
            E2024,
            "rustc-std-workspace-alloc/lib.rs",
        ),
        Library {
            features: &[
                "alloc",
                "core",
                "nightly",
                "rustc-dep-of-std",
                "rustc-internal-api",
            ],
            ..library("hashbrown", E2024, "vendor/hashbrown-0.17.1/src/lib.rs")
        },
        Library {
            features: &["align", "rustc-dep-of-std", "rustc-std-workspace-core"],
            options: &["freebsd12"],
            ..library("libc", E2021, "vendor/libc-0.2.185/src/lib.rs")
        },
        library("unwind", E2024, "unwind/src/lib.rs"),
        Library {
            unwinding: true,
            ..library("panic_unwind", E2024, "panic_unwind/src/lib.rs")
        },
        Library {
            features: &["rustc-dep-of-std"],
            unwinding: true,
            ..library(
                "rustc_literal_escaper",
                E2021,
                "vendor/rustc-literal-escaper-0.0.8/src/lib.rs",
            )
        },
        library("panic_abort", E2024, "panic_abort/src/lib.rs"),
        Library {
            features: &["core", "rustc-dep-of-std"],
            ..library(
                "rustc_demangle",
                E2015,
                "vendor/rustc-demangle-0.1.27/src/lib.rs",
            )
        },
        library("std_detect", E2024, "std_detect/src/lib.rs"),
        Library {
            options: &["backtrace_in_libstd"],
            arch: Some("STD_ENV_ARCH"),
            ..library("std", E2024, "std/src/lib.rs")
        },
        Library {
            features: &["default", "rustc-dep-of-std"],
            unwinding: true,
            ..library("proc_macro", E2024, "proc_macro/src/lib.rs")
        },
        Library {
            unwinding: true,
            ..library(
                "rustc_std_workspace_std",
                E2024,
                "rustc-std-workspace-std/lib.rs",
            )
        },
        Library {
            features: &["core", "rustc-dep-of-std", "std"],
            unwinding: true,
            ..library("getopts", E2021, "vendor/getopts-0.2.24/src/lib.rs")
        },
        Library {
            unwinding: true,
            ..library("test", E2024, "test/src/lib.rs")
        },
        Library {
            unwinding: true,
            ..own(SERVER, server)
        },
        own(ALLOCATOR, || urc_runtime::rust_allocator::SOURCE.to_owned()),
    ]
};

/// The bridge's server with its modules, one of them the wire format.
fn server() -> String {
    let server = urc_runtime::RUST_MACRO_SERVER;
    let reads = urc_runtime::RUST_MACRO_READS;
    format!("{server}\nmod wire {{\n{WIRE}\n}}\nmod reads {{\n{reads}\n}}\n")
}

/// The libraries of the unwinding set, or of the aborting one.
pub fn set(unwind: bool) -> impl Iterator<Item = &'static Library> {
    LIBRARIES
        .iter()
        .filter(move |library| unwind || !library.unwinding)
}

impl Library {
    /// Its root in the sysroot's Rust sources.
    pub fn root(&self, sources: &Path) -> Result<Root, String> {
        let (path, text) = match self.source {
            Source::Library(root) => {
                let root = Path::new("library").join(root);
                let real = sources.join(&root);
                let text = std::fs::read(&real)
                    .map_err(|error| format!("cannot read {}: {error}", real.display()))?;
                (Path::new(RELEASED).join(root), text)
            }
            Source::Own(text) => (format!("{}.rs", self.name).into(), text().into_bytes()),
        };
        Ok(Root {
            path,
            text: Some(text),
        })
    }

    /// The value its build script gives the variable `name` for `platform`.
    pub fn variable(&self, platform: Platform, name: &str) -> Option<&'static str> {
        (self.arch == Some(name)).then(|| platform.arch())
    }

    /// Its configuration options in the unwinding set, or the aborting one.
    pub fn options(&self, unwind: bool) -> Vec<String> {
        let unwinding = (unwind && self.name == "std").then_some("panic-unwind");
        let features = (self.features.iter().copied().chain(unwinding))
            .map(|feature| format!("feature=\"{feature}\""));
        let options = self.options.iter().map(|option| (*option).to_owned());
        features.chain(options).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{RELEASED, released, set};

    #[test]
    fn a_library_path_names_a_file_of_the_sources() {
        let root = set(false).find_map(|library| library.root(Path::new("/none")).err());
        assert!(root.is_some_and(|why| why.contains("/none/library/")));
        let path = format!("{RELEASED}/library/core/src/lib.rs");
        assert_eq!(
            released(Path::new("/src"), Path::new(&path)).as_deref(),
            Some(Path::new("/src/library/core/src/lib.rs"))
        );
        assert!(released(Path::new("/src"), Path::new("/src/lib.rs")).is_none());
    }

    #[test]
    fn the_unwinding_set_extends_the_aborting_one() {
        let [abort, unwind] =
            [false, true].map(|unwind| set(unwind).map(|l| l.name).collect::<Vec<_>>());
        assert!(abort.iter().all(|name| unwind.contains(name)));
        assert_eq!((abort[0], unwind[0]), ("core", "core"));
        for name in ["panic_unwind", "proc_macro", "test"] {
            assert!(unwind.contains(&name) && !abort.contains(&name));
        }
        let std = set(true).find(|library| library.name == "std");
        let options = std.map(|std| [true, false].map(|unwind| std.options(unwind)));
        let [unwind, abort] = options.expect("std");
        assert_eq!(unwind, ["feature=\"panic-unwind\"", "backtrace_in_libstd"]);
        assert_eq!(abort, ["backtrace_in_libstd"]);
    }
}
